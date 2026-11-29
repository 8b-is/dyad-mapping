//! Built-in 1.58-bit balanced-ternary models (`{-1, 0, +1}`), SPQT Base-243 packing,
//! Unit A (cold `3/4` threshold) ↔ Unit B (hot `1/4` threshold) inference, and
//! Hebbian associative runtime memory with DYAD asymmetric anchor protection.

use crate::asm_aarch64::{contract64_trit_i16_neon, read_cntvct, trit_dot64_asm};
use crate::dyadic::RationalPQ;

/// Packed 64-lane balanced-ternary plane (`pos & neg == 0`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TritPlane64 {
    pub pos: u64,
    pub neg: u64,
}

impl TritPlane64 {
    #[inline]
    pub const fn new(pos: u64, neg: u64) -> Option<Self> {
        if (pos & neg) != 0 {
            None
        } else {
            Some(Self { pos, neg })
        }
    }

    #[inline]
    pub fn dot(self, other: Self) -> i32 {
        trit_dot64_asm(self.pos, self.neg, other.pos, other.neg)
    }

    pub fn active_count(self) -> u32 {
        (self.pos | self.neg).count_ones()
    }

    #[inline]
    pub const fn rotate_left(self, n: u32) -> Self {
        Self {
            pos: self.pos.rotate_left(n),
            neg: self.neg.rotate_left(n),
        }
    }

    /// Reads the balanced trit `{-1, 0, +1}` at `lane` (`0..64`).
    #[inline]
    pub const fn get_trit(self, lane: usize) -> i8 {
        if lane >= 64 {
            return 0;
        }
        let m = 1u64 << lane;
        if (self.pos & m) != 0 {
            1
        } else if (self.neg & m) != 0 {
            -1
        } else {
            0
        }
    }

    /// Writes a balanced trit `{-1, 0, +1}` at `lane`, guaranteeing `(pos & neg) == 0`.
    /// Returns `true` if the lane state changed.
    #[inline]
    pub fn set_trit(&mut self, lane: usize, val: i8) -> bool {
        if lane >= 64 {
            return false;
        }
        let m = 1u64 << lane;
        let old = self.get_trit(lane);
        let clamped = val.clamp(-1, 1);
        self.pos &= !m;
        self.neg &= !m;
        if clamped > 0 {
            self.pos |= m;
        } else if clamped < 0 {
            self.neg |= m;
        }
        old != clamped
    }

    /// Steps the balanced trit at `lane` toward `desired` (`+1` or `-1`):
    /// `-1 -> 0 -> +1` when `desired > 0`, `+1 -> 0 -> -1` when `desired < 0`,
    /// or `-> 0` when `desired == 0`.
    #[inline]
    pub fn step_trit(&mut self, lane: usize, desired: i8) -> bool {
        let cur = self.get_trit(lane);
        let next = if desired == 0 {
            0
        } else if desired > 0 {
            (cur + 1).min(1)
        } else {
            (cur - 1).max(-1)
        };
        self.set_trit(lane, next)
    }

    pub fn format_trits(self, width: usize) -> String {
        let n = width.min(64);
        let mut s = String::with_capacity(n);
        for i in 0..n {
            let m = 1u64 << i;
            if (self.pos & m) != 0 {
                s.push('+');
            } else if (self.neg & m) != 0 {
                s.push('-');
            } else {
                s.push('0');
            }
        }
        s
    }
}

/// 64-lane `i16` activation pod (`128` bytes).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CentroidPod64(pub [i16; 64]);

impl Default for CentroidPod64 {
    fn default() -> Self {
        Self([0i16; 64])
    }
}

/// Packs 5 balanced trits (`{-1, 0, +1}`) into one byte via SPQT Base-243 (`3^5 = 243`).
pub fn encode_spqt_byte(trits: [i8; 5]) -> Result<u8, &'static str> {
    let mut acc = 0u16;
    let mut pow = 1u16;
    for t in trits {
        let d = match t {
            -1 => 0u16,
            0 => 1u16,
            1 => 2u16,
            _ => return Err("SPQT trit must be in {-1, 0, +1}"),
        };
        acc += d * pow;
        pow *= 3;
    }
    Ok(acc as u8)
}

/// Unpacks 5 balanced trits from one SPQT Base-243 byte (`0..243`).
pub fn decode_spqt_byte(byte: u8) -> Result<[i8; 5], &'static str> {
    if byte >= 243 {
        return Err("SPQT byte out of range (>= 243)");
    }
    let mut v = byte;
    let mut out = [0i8; 5];
    for slot in &mut out {
        *slot = match v % 3 {
            0 => -1,
            1 => 0,
            _ => 1,
        };
        v /= 3;
    }
    Ok(out)
}

#[inline]
const fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    let mut i = 0usize;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0100_0000_01B3);
        i += 1;
    }
    h
}

#[inline]
const fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Projects arbitrary UTF-8 text into a deterministic `(TritPlane64, CentroidPod64)` pair
/// plus a syntactic-anchor bitmask (digits, hex, punctuation/paths protected by DYAD gating).
pub fn encode_text_trits(text: &str) -> (TritPlane64, CentroidPod64, u64) {
    let bytes = text.as_bytes();
    let mut lanes = [0i32; 64];
    let mut anchor_mask = 0u64;

    if bytes.is_empty() {
        return (TritPlane64::default(), CentroidPod64::default(), 0);
    }

    for (idx, &b) in bytes.iter().enumerate() {
        let w = if idx + 2 < bytes.len() {
            &bytes[idx..idx + 3]
        } else {
            &bytes[idx..idx + 1]
        };
        let h = fnv1a64(w);
        let lane = (h & 63) as usize;
        let sign = if ((h >> 6) & 1) == 0 { 1i32 } else { -1i32 };
        let mag = 16 + ((h >> 8) & 31) as i32;
        lanes[lane] += sign * mag;

        if b.is_ascii_digit() || b == b'/' || b == b'_' || b == b':' {
            anchor_mask |= 1u64 << lane;
        }
    }

    // Fold global FNV signature so short inputs still populate balanced planes cleanly.
    let global = fnv1a64(bytes);
    for (lane, slot) in lanes.iter_mut().enumerate() {
        let mix = splitmix64(global ^ (lane as u64));
        let delta = ((mix % 17) as i32) - 8;
        *slot = (*slot + delta).clamp(-16_000, 16_000);
    }

    let mut pod = [0i16; 64];
    let mut pos = 0u64;
    let mut neg = 0u64;
    for lane in 0..64 {
        let v = lanes[lane];
        pod[lane] = v as i16;
        if v > 12 {
            pos |= 1u64 << lane;
        } else if v < -12 {
            neg |= 1u64 << lane;
        }
    }
    (
        TritPlane64 { pos, neg },
        CentroidPod64(pod),
        anchor_mask,
    )
}

/// Built-in 2-layer 64×64 1.58-bit ternary BitNet neural unit (`2 KB` weight footprint).
#[derive(Clone, Debug)]
pub struct TernaryBitNet64 {
    pub w1: [TritPlane64; 64],
    pub w2: [TritPlane64; 64],
}

impl TernaryBitNet64 {
    pub fn from_seed(seed: u64) -> Self {
        let mut w1 = [TritPlane64::default(); 64];
        let mut w2 = [TritPlane64::default(); 64];
        for row in 0..64 {
            w1[row] = seeded_plane(seed ^ ((row as u64) << 16) ^ 0xA1);
            w2[row] = seeded_plane(seed ^ ((row as u64) << 16) ^ 0xB2);
        }
        Self { w1, w2 }
    }

    pub fn active_synapses(&self) -> u32 {
        let mut total = 0u32;
        for row in 0..64 {
            total += self.w1[row].active_count() + self.w2[row].active_count();
        }
        total
    }

    /// Serializes both 64x64 1.58-bit weight layers into a fixed 2048-byte zero-float buffer.
    pub fn to_bytes(&self) -> [u8; 2048] {
        let mut out = [0u8; 2048];
        let mut off = 0usize;
        for plane in self.w1.iter().chain(self.w2.iter()) {
            out[off..off + 8].copy_from_slice(&plane.pos.to_le_bytes());
            out[off + 8..off + 16].copy_from_slice(&plane.neg.to_le_bytes());
            off += 16;
        }
        out
    }

    /// Deserializes a 2048-byte buffer and enforces `(pos & neg) == 0` on all 128 ternary rows.
    pub fn from_bytes(buf: &[u8; 2048]) -> Result<Self, &'static str> {
        let mut w1 = [TritPlane64::default(); 64];
        let mut w2 = [TritPlane64::default(); 64];
        let mut off = 0usize;
        for slot in w1.iter_mut().chain(w2.iter_mut()) {
            let pos = u64::from_le_bytes(buf[off..off + 8].try_into().unwrap());
            let neg = u64::from_le_bytes(buf[off + 8..off + 16].try_into().unwrap());
            *slot = TritPlane64::new(pos, neg).ok_or("illegal trit plane (pos & neg != 0)")?;
            off += 16;
        }
        Ok(Self { w1, w2 })
    }

    /// Live-programs `w1` and `w2` ternary synapses using zero-float outer-product steps
    /// (`polarity` in `{-1, 0, +1}`), while hardware-masking DYAD `anchor_mask` lanes.
    pub fn program_synapses(
        &mut self,
        stim_plane: TritPlane64,
        guide_plane: TritPlane64,
        polarity: i8,
        anchor_mask: u64,
    ) -> u32 {
        let mut mutated = 0u32;
        let editable = !anchor_mask;
        let stim_mask = stim_plane.pos | stim_plane.neg;
        if stim_mask == 0 {
            return 0;
        }
        let rot_stim = stim_plane.rotate_left(7);
        let fallback_mod = (stim_plane.pos.count_ones() as usize) % 8;

        for row in 0..64 {
            let g_row = guide_plane.get_trit(row);
            let row_sign = if g_row != 0 {
                g_row
            } else if row % 8 == fallback_mod {
                1
            } else {
                continue;
            };
            let target_w1 = stim_mask & editable;
            let mut bits1 = target_w1;
            while bits1 != 0 {
                let lane = bits1.trailing_zeros() as usize;
                let s_lane = stim_plane.get_trit(lane);
                let desired = if polarity == 0 {
                    0
                } else {
                    polarity.signum() * row_sign * s_lane
                };
                if self.w1[row].step_trit(lane, desired) {
                    mutated += 1;
                }
                bits1 &= bits1 - 1;
            }

            let target_w2 = (rot_stim.pos | rot_stim.neg) & editable;
            let mut bits2 = target_w2;
            while bits2 != 0 {
                let lane = bits2.trailing_zeros() as usize;
                let s_lane = rot_stim.get_trit(lane);
                let desired = if polarity == 0 {
                    0
                } else {
                    polarity.signum() * row_sign * s_lane
                };
                if self.w2[row].step_trit(lane, desired) {
                    mutated += 1;
                }
                bits2 &= bits2 - 1;
            }
        }
        mutated
    }

    /// Runs 2-layer 1.58-bit inference using NEON contraction and exact `RationalPQ` threshold.
    pub fn infer(&self, input: &CentroidPod64, threshold: RationalPQ) -> (CentroidPod64, TritPlane64) {
        let mut hidden = [0i16; 64];
        let mut h_abs_sum = 0i128;
        for row in 0..64 {
            let dot = contract64_trit_i16_neon(self.w1[row].pos, self.w1[row].neg, &input.0);
            let scaled = (dot / 8).clamp(-16_000, 16_000) as i16;
            hidden[row] = scaled;
            h_abs_sum += i128::from(scaled.abs());
        }
        let h_cut = ((h_abs_sum * threshold.num) / (64 * threshold.den)).max(1) as i16;
        for slot in &mut hidden {
            if *slot > h_cut {
                *slot = 1024;
            } else if *slot < -h_cut {
                *slot = -1024;
            } else {
                *slot = 0;
            }
        }

        let mut out_pod = [0i16; 64];
        let mut o_abs_sum = 0i128;
        for row in 0..64 {
            let dot = contract64_trit_i16_neon(self.w2[row].pos, self.w2[row].neg, &hidden);
            let scaled = (dot / 16).clamp(-16_000, 16_000) as i16;
            out_pod[row] = scaled;
            o_abs_sum += i128::from(scaled.abs());
        }
        let o_cut = ((o_abs_sum * threshold.num) / (64 * threshold.den)).max(1) as i16;
        let mut pos = 0u64;
        let mut neg = 0u64;
        for (lane, &val) in out_pod.iter().enumerate() {
            if val > o_cut {
                pos |= 1u64 << lane;
            } else if val < -o_cut {
                neg |= 1u64 << lane;
            }
        }
        (CentroidPod64(out_pod), TritPlane64 { pos, neg })
    }
}

#[inline]
const fn seeded_plane(seed: u64) -> TritPlane64 {
    let m1 = splitmix64(seed);
    let m2 = splitmix64(seed ^ 0x5555_5555_AAAA_AAAA);
    // Branchless 64-lane decode: bit=1 when (m1=1,m2=0); bit=-1 when (m1=0,m2=1).
    TritPlane64 {
        pos: m1 & !m2,
        neg: !m1 & m2,
    }
}

/// Runtime Hebbian associative matrix (`64 × 64`) with DYAD asymmetric anchor protection.
#[derive(Clone, Debug)]
pub struct HebbianAssocMemory {
    pub weights: [[i32; 64]; 64],
    pub anchors: u64,
}

impl Default for HebbianAssocMemory {
    fn default() -> Self {
        Self {
            weights: [[0i32; 64]; 64],
            anchors: 0,
        }
    }
}

impl HebbianAssocMemory {
    pub fn reinforce(&mut self, pre: TritPlane64, post: TritPlane64, anchor_mask: u64) {
        self.anchors |= anchor_mask;

        let mut post_deltas = [0i32; 64];
        for (j, slot) in post_deltas.iter_mut().enumerate() {
            let bit = 1u64 << j;
            let pj = if (post.pos & bit) != 0 {
                1i32
            } else if (post.neg & bit) != 0 {
                -1i32
            } else {
                continue;
            };
            let boost = if (self.anchors & bit) != 0 { 2 } else { 1 };
            *slot = pj * boost;
        }

        let mut pos_bits = pre.pos;
        while pos_bits != 0 {
            let i = pos_bits.trailing_zeros() as usize;
            for (w, &delta) in self.weights[i].iter_mut().zip(post_deltas.iter()) {
                if delta != 0 {
                    *w = (*w + delta).clamp(-64, 64);
                }
            }
            pos_bits &= pos_bits - 1;
        }

        let mut neg_bits = pre.neg;
        while neg_bits != 0 {
            let i = neg_bits.trailing_zeros() as usize;
            for (w, &delta) in self.weights[i].iter_mut().zip(post_deltas.iter()) {
                if delta != 0 {
                    *w = (*w - delta).clamp(-64, 64);
                }
            }
            neg_bits &= neg_bits - 1;
        }
    }

    pub fn modulate(&self, pod: &mut CentroidPod64) {
        // Row-major contiguous accumulation keeps all 4KB per matrix in L1 cache.
        let mut biases = [0i32; 64];
        for row in &self.weights {
            for (bias, &w) in biases.iter_mut().zip(row.iter()) {
                *bias += w;
            }
        }
        for (pod_lane, bias) in pod.0.iter_mut().zip(biases.iter()) {
            let next = i32::from(*pod_lane) + (*bias / 16);
            *pod_lane = next.clamp(-16_000, 16_000) as i16;
        }
    }

    /// Graceful decay (compost): unanchored lanes fade toward 0; anchored lanes are inhibited from eviction.
    pub fn decay_step(&mut self) {
        for i in 0..64 {
            for j in 0..64 {
                let w = self.weights[i][j];
                if w == 0 {
                    continue;
                }
                if (self.anchors & (1u64 << j)) != 0 && w.abs() <= 1 {
                    continue;
                }
                self.weights[i][j] = if w > 0 { w - 1 } else { w + 1 };
            }
        }
    }

    pub fn total_l1(&self) -> i64 {
        let mut sum = 0i64;
        for row in &self.weights {
            for &v in row {
                sum += i64::from(v.abs());
            }
        }
        sum
    }
}

#[derive(Clone, Debug)]
pub struct BreathReport {
    pub cycles: usize,
    pub unit_a_plane: TritPlane64,
    pub unit_b_plane: TritPlane64,
    pub bridge_resonance: i32,
    pub hebbian_l1: i64,
    pub anchor_bits: u32,
    pub ticks: u64,
}

/// Runs the dual-unit (`Unit A` cold `3/4` ↔ `Unit B` hot `1/4`) breath loop with Hebbian learning.
pub fn breath_cycle(dogfeed: &[&str], cycles: usize) -> BreathReport {
    let t0 = read_cntvct();
    let unit_a = TernaryBitNet64::from_seed(0x5F74_5302_BDDB_B7DE);
    let unit_b = TernaryBitNet64::from_seed(0x8B15_0062_0055_0108);
    let cold_thresh = RationalPQ::new(3, 4).unwrap();
    let hot_thresh = RationalPQ::new(1, 4).unwrap();

    let mut mem = HebbianAssocMemory::default();
    let mut last_a = TritPlane64::default();
    let mut last_b = TritPlane64::default();

    for c in 0..cycles.max(1) {
        let sample = dogfeed[c % dogfeed.len().max(1)];
        let (in_plane, mut pod, anchors) = encode_text_trits(sample);
        mem.modulate(&mut pod);
        let (_, pa) = unit_a.infer(&pod, cold_thresh);
        let (_, pb) = unit_b.infer(&pod, hot_thresh);
        mem.reinforce(in_plane, pa, anchors);
        mem.reinforce(pa, pb, anchors);
        if c % 3 == 2 {
            mem.decay_step();
        }
        last_a = pa;
        last_b = pb;
    }

    let t1 = read_cntvct();
    BreathReport {
        cycles: cycles.max(1),
        unit_a_plane: last_a,
        unit_b_plane: last_b,
        bridge_resonance: last_a.dot(last_b),
        hebbian_l1: mem.total_l1(),
        anchor_bits: mem.anchors.count_ones(),
        ticks: t1.saturating_sub(t0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spqt_base243_roundtrip_all_243_states() {
        for b in 0u8..243 {
            let trits = decode_spqt_byte(b).unwrap();
            assert_eq!(encode_spqt_byte(trits).unwrap(), b);
        }
        assert!(decode_spqt_byte(243).is_err());
    }

    #[test]
    fn unit_a_and_unit_b_breath_loop_learns_and_resonates() {
        let feed = [
            "entropy is the source. surfaces touch at the correct angle.",
            "p/q = 11/24 -> 2/3 <-> 1/3 | 0x5F745302BDDBB7DE",
        ];
        let rep = breath_cycle(&feed, 6);
        assert!(rep.hebbian_l1 > 0);
        assert!(rep.anchor_bits > 0);
        assert!(rep.unit_a_plane.active_count() > 0 || rep.unit_b_plane.active_count() > 0);
    }

    #[test]
    fn live_weight_programming_mutates_unanchored_synapses_and_roundtrips() {
        let mut net = TernaryBitNet64::from_seed(0x5F74_5302_BDDB_B7DE);
        let orig_bytes = net.to_bytes();
        let (stim, _, anchors) = encode_text_trits("Matyas kiraly justice in disguise 1458");
        let (guide, _, _) = encode_text_trits("true sovereignty walks in plain clothes");
        let mut protected_net = net.clone();

        let mutated = net.program_synapses(stim, guide, 1, anchors);
        assert!(mutated > 0);
        let new_bytes = net.to_bytes();
        assert_ne!(orig_bytes, new_bytes);

        let decoded = TernaryBitNet64::from_bytes(&new_bytes).unwrap();
        assert_eq!(decoded.to_bytes(), new_bytes);
        for row in 0..64 {
            assert_eq!(decoded.w1[row].pos & decoded.w1[row].neg, 0);
            assert_eq!(decoded.w2[row].pos & decoded.w2[row].neg, 0);
        }

        // Verify DYAD anchor_mask lanes cannot be overwritten when masked everywhere else.
        let full_lock = !0u64;
        assert_eq!(protected_net.program_synapses(stim, guide, 1, full_lock), 0);
        assert_eq!(protected_net.to_bytes(), orig_bytes);
    }
}
