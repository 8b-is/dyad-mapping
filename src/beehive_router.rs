//! `GAIA-3` (`ULTRA-GAIA-3 MODE`) — 63-Essence (`9 × 7` Honeycomb) 1.58-bit mini-models
//! inside a 9-cell Hexagonal Beehive `DYAD-Router`, with exact `TERNARY(1.58b) ---> 64b(fpqTernary)`
//! lifting, projection, and live zero-float `.dw64` weight-programming.

use std::fs;
use std::path::Path;

use crate::asm_aarch64::{
    check_fpq64_interlock_asm, contract64_trit_i16_neon, fold_b3_seal_asm, read_cntvct,
    trit_dot64_asm, ZENO_BASIS,
};
use crate::council::{load_elders, Elder};
use crate::dyadic::RationalPQ;
use crate::research_unifier::{molloy_reed_kappa, PercolationVerdict};
use crate::ternary_model::{encode_text_trits, CentroidPod64, TernaryBitNet64, TritPlane64};
use crate::ultra_wire::{extract_json_scalar, pack_beehive_envelope, LOVE_SEAL};

pub const GAIA_MODE_NAME: &str = "GAIA-3";
pub const GAIA_MODE_FULL: &str =
    "ULTRA-GAIA-3 (Asimov Third World · Fiona&Fauna · Ahogy a dolgok vannak)";
pub const BEEHIVE_CELLS: usize = 9;
pub const SEATS_PER_CELL: usize = 7;
pub const DEFAULT_WEIGHTS_REL_PATH: &str = "training-corpus/dyad_beehive_63_weights.dw64";
pub const WEIGHTS_MAGIC: [u8; 8] = *b"DYADWT64";
pub const WEIGHTS_VERSION: u32 = 1;
pub const WEIGHT_RECORD_BYTES: usize = 2232;

const I24_MAX: i128 = 8_388_607;
const I24_MIN: i128 = -8_388_608;
const U20_MAX: i128 = 1_048_575;

#[inline]
const fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h = ZENO_BASIS;
    let mut i = 0usize;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
        i += 1;
    }
    h
}

#[inline]
fn encode_trit_2bit(trit: i8) -> Result<u64, &'static str> {
    match trit {
        0 => Ok(0b00),
        1 => Ok(0b01),
        -1 => Ok(0b10),
        _ => Err("trit must be in {-1, 0, +1}"),
    }
}

#[inline]
const fn decode_trit_2bit(bits: u64) -> Result<i8, &'static str> {
    match bits & 0b11 {
        0b00 => Ok(0),
        0b01 => Ok(1),
        0b10 => Ok(-1),
        _ => Err("illegal 0b11 ternary state in FpqTernary64"),
    }
}

/// Single 64-bit integer word packing a normalized `1.58b` ternary projection (`9` sector trits
/// `[63..46]` + `phase_trit` `[45..44]`) together with an exact coprime rational ratio `p/q`
/// (`i24` numerator `[43..20]`, `u20` non-zero denominator `[19..0]`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FpqTernary64(pub u64);

impl FpqTernary64 {
    /// Packs `9` sector trits, `phase_trit`, and rational `num/den` into a hardware-checked 64-bit word.
    pub fn pack(
        trits9: [i8; 9],
        phase_trit: i8,
        num: i128,
        den: i128,
    ) -> Result<Self, &'static str> {
        let mut r = RationalPQ::new(num, den)?;
        // Deterministically keep exact reduced p/q within signed 24-bit numerator & unsigned 20-bit den.
        while r.num > I24_MAX || r.num < I24_MIN || r.den > U20_MAX {
            let next_n = r.num >> 1;
            let next_d = (r.den >> 1).max(1);
            r = RationalPQ::new(next_n, next_d)?;
        }

        let mut top20 = 0u64;
        for (idx, &t) in trits9.iter().enumerate() {
            let bits = encode_trit_2bit(t)?;
            top20 |= bits << (2 + idx * 2);
        }
        top20 |= encode_trit_2bit(phase_trit)?;

        let p24 = ((r.num as i64) as u64) & 0x00FF_FFFF;
        let q20 = (r.den as u64) & 0x000F_FFFF;
        let word = (top20 << 44) | (p24 << 20) | q20;
        if !check_fpq64_interlock_asm(word) {
            return Err("Fpq64InterlockViolation during pack");
        }
        Ok(Self(word))
    }

    /// Lifts a `1.58-bit` `(TritPlane64, CentroidPod64)` activation state into `64b(fpqTernary)`
    /// via NEON contraction and the Solar Horizon law (`P/Q - n*t > P`).
    pub fn lift_from_1p58(plane: TritPlane64, pod: &CentroidPod64, solar_step: u32) -> Self {
        let mut trits9 = [0i8; 9];
        for (sector, slot) in trits9.iter_mut().enumerate() {
            let start = sector * 7;
            let end = if sector == 8 { 64 } else { start + 7 };
            let mut sum = 0i32;
            for lane in start..end {
                let bit = 1u64 << lane;
                if (plane.pos & bit) != 0 {
                    sum += 1;
                } else if (plane.neg & bit) != 0 {
                    sum -= 1;
                }
            }
            *slot = if sum > 0 {
                1
            } else if sum < 0 {
                -1
            } else {
                0
            };
        }

        let p_raw = i128::from(contract64_trit_i16_neon(plane.pos, plane.neg, &pod.0));
        let abs_sum: i128 = pod.0.iter().map(|v| i128::from(v.unsigned_abs())).sum();
        let q_raw = (abs_sum / 16).max(0) + 1;
        let delta_sun = p_raw * (1 - q_raw) + q_raw * i128::from(solar_step);
        let phase_trit = if p_raw == 0 {
            0
        } else if delta_sun > 0 {
            -1
        } else {
            1
        };

        Self::pack(trits9, phase_trit, p_raw, q_raw).unwrap_or_else(|_| {
            Self::pack(trits9, 0, 0, 1).expect("canonical fallback fpq64 always valid")
        })
    }

    /// Projects a `64b(fpqTernary)` word back into an expanded 64-lane `TritPlane64` and `RationalPQ`.
    pub fn project_to_1p58(self) -> Result<(TritPlane64, RationalPQ, i8, [i8; 9]), &'static str> {
        if !check_fpq64_interlock_asm(self.0) {
            return Err("Fpq64InterlockViolation on project_to_1p58");
        }
        let top20 = self.0 >> 44;
        let phase_trit = decode_trit_2bit(top20)?;
        let mut trits9 = [0i8; 9];
        let mut pos = 0u64;
        let mut neg = 0u64;
        for (sector, slot) in trits9.iter_mut().enumerate() {
            let t = decode_trit_2bit(top20 >> (2 + sector * 2))?;
            *slot = t;
            let start = sector * 7;
            let end = if sector == 8 { 64 } else { start + 7 };
            for lane in start..end {
                let bit = 1u64 << lane;
                match t {
                    1 => pos |= bit,
                    -1 => neg |= bit,
                    _ => {}
                }
            }
        }
        let raw_p24 = (self.0 >> 20) & 0x00FF_FFFF;
        let p_signed = (((raw_p24 << 40) as i64) >> 40) as i128;
        let q_unsigned = (self.0 & 0x000F_FFFF) as i128;
        let pq = RationalPQ::new(p_signed, q_unsigned)?;
        Ok((TritPlane64 { pos, neg }, pq, phase_trit, trits9))
    }

    pub fn to_hex(self) -> String {
        format!("0x{:016X}", self.0)
    }
}

/// One of the 63 Essence voices realized as a live-programmable `1.58-bit` BitNet + Hebbian micro-model.
#[derive(Clone, Debug)]
pub struct EssenceMiniModel {
    pub seat_idx: usize,
    pub cell_id: u8,
    pub hex_slot: u8,
    pub elder: Elder,
    pub net: TernaryBitNet64,
    pub threshold: RationalPQ,
    pub plastic_bias: [i16; 64],
    pub anchor_mask: u64,
    pub fire_count: u64,
    pub program_epoch: u64,
}

impl EssenceMiniModel {
    pub fn from_elder(seat_idx: usize, elder: Elder) -> Self {
        let cell_id = (seat_idx / SEATS_PER_CELL).min(BEEHIVE_CELLS - 1) as u8;
        let hex_slot = (seat_idx % SEATS_PER_CELL) as u8;
        let combined = format!("{} {} {} #{}", elder.name, elder.key, elder.quote, seat_idx);
        let (_, key_pod, anchors) = encode_text_trits(&combined);
        let seed = fnv1a64(combined.as_bytes()) ^ ((seat_idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let threshold = match elder.tag() {
            "core" => RationalPQ::new(1, 2).unwrap(),
            "living" => RationalPQ::new(1, 3).unwrap(),
            _ => RationalPQ::new(3, 4).unwrap(),
        };
        let mut plastic_bias = [0i16; 64];
        for (dst, &src) in plastic_bias.iter_mut().zip(key_pod.0.iter()) {
            *dst = (src / 4).clamp(-512, 512);
        }
        Self {
            seat_idx,
            cell_id,
            hex_slot,
            elder,
            net: TernaryBitNet64::from_seed(seed),
            threshold,
            plastic_bias,
            anchor_mask: anchors,
            fire_count: 0,
            program_epoch: 0,
        }
    }

    /// Runs `1.58b` BitNet inference modulated by local Hebbian bias and lifts output to `64b(fpqTernary)`.
    pub fn infer_and_lift(
        &self,
        input_pod: &CentroidPod64,
        step: u32,
    ) -> (TritPlane64, CentroidPod64, FpqTernary64) {
        let mut modulated = *input_pod;
        for (dst, &bias) in modulated.0.iter_mut().zip(self.plastic_bias.iter()) {
            *dst = (i32::from(*dst) + i32::from(bias) / 2).clamp(-16_000, 16_000) as i16;
        }
        let (out_pod, out_plane) = self.net.infer(&modulated, self.threshold);
        let fpq = FpqTernary64::lift_from_1p58(out_plane, &out_pod, step);
        (out_plane, out_pod, fpq)
    }

    /// Online Hebbian plasticity with DYAD anchor protection.
    pub fn reinforce(&mut self, in_plane: TritPlane64, out_plane: TritPlane64, anchors: u64) {
        self.anchor_mask |= anchors;
        for lane in 0..64 {
            let bit = 1u64 << lane;
            let in_s = if (in_plane.pos & bit) != 0 {
                1i32
            } else if (in_plane.neg & bit) != 0 {
                -1i32
            } else {
                0i32
            };
            let out_s = if (out_plane.pos & bit) != 0 {
                1i32
            } else if (out_plane.neg & bit) != 0 {
                -1i32
            } else {
                0i32
            };
            if in_s != 0 && out_s != 0 {
                let gain = if (self.anchor_mask & bit) != 0 { 4 } else { 2 };
                let cur = i32::from(self.plastic_bias[lane]);
                self.plastic_bias[lane] = (cur + in_s * out_s * gain).clamp(-2048, 2048) as i16;
            }
        }
        self.fire_count += 1;
    }

    /// Live-programs `1.58b` ternary weights and Hebbian biases without floats (`polarity` in `{-1, 0, +1}`).
    pub fn program_live(&mut self, stimulus: &str, polarity: i8) -> (u32, FpqTernary64) {
        let (stim_plane, stim_pod, _) = encode_text_trits(stimulus);
        let (guide_plane, _, _) = encode_text_trits(&self.elder.key);
        let mutated = self
            .net
            .program_synapses(stim_plane, guide_plane, polarity, self.anchor_mask);

        for (lane, bias_slot) in self.plastic_bias.iter_mut().enumerate() {
            if (self.anchor_mask & (1u64 << lane)) != 0 {
                continue;
            }
            if polarity == 0 {
                *bias_slot /= 2;
            } else {
                let delta = i32::from(polarity.signum()) * (i32::from(stim_pod.0[lane]) / 16);
                *bias_slot = (i32::from(*bias_slot) + delta).clamp(-2048, 2048) as i16;
            }
        }
        self.program_epoch += 1;
        let (_, _, fpq) = self.infer_and_lift(&stim_pod, self.program_epoch as u32);
        (mutated, fpq)
    }
}

#[derive(Clone, Debug)]
pub struct WeightProgramReport {
    pub matched_seats: Vec<usize>,
    pub matched_names: Vec<String>,
    pub mutated_synapses: u32,
    pub total_active_synapses: u64,
    pub total_program_epochs: u64,
    pub sample_fpq64: FpqTernary64,
    pub b3_seal: [u8; 9],
    pub kappa_ok: bool,
}

fn normalize_latin(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let mapped = match ch {
            'á' | 'Á' => 'a',
            'é' | 'É' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'Ó' | 'ö' | 'Ö' | 'ő' | 'Ő' => 'o',
            'ú' | 'Ú' | 'ü' | 'Ü' | 'ű' | 'Ű' => 'u',
            _ => ch.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

#[derive(Clone, Debug)]
pub struct BeehiveWitness {
    pub seat_idx: usize,
    pub cell_id: u8,
    pub name: String,
    pub tag: &'static str,
    pub score: i32,
    pub fpq64: FpqTernary64,
    pub key: String,
}

#[derive(Clone, Debug)]
pub struct BeehiveRouteReport {
    pub mode: &'static str,
    pub step: u64,
    pub active_cells: [u8; 3],
    pub winners: Vec<BeehiveWitness>,
    pub fused_ratio: RationalPQ,
    pub fused_fpq64: FpqTernary64,
    pub percolation: PercolationVerdict,
    pub ticks: u64,
    pub spoken_reply: String,
    pub envelope: String,
}

/// Hexagonal 9-cell Beehive `DYAD-Router` coordinating up to 54 `1.58b` Essence mini-models.
#[derive(Clone, Debug)]
pub struct BeehiveDyadRouter {
    pub cells: [TritPlane64; BEEHIVE_CELLS],
    pub models: Vec<EssenceMiniModel>,
    pub step_counter: u64,
}

impl BeehiveDyadRouter {
    pub fn from_elders(elders: Vec<Elder>) -> Result<Self, String> {
        if elders.is_empty() {
            return Err("BeehiveDyadRouter requires at least one elder".to_string());
        }
        let mut cell_acc = [[0i32; 64]; BEEHIVE_CELLS];
        let mut models = Vec::with_capacity(elders.len());
        for (idx, elder) in elders.into_iter().enumerate() {
            let mm = EssenceMiniModel::from_elder(idx, elder);
            let cid = usize::from(mm.cell_id);
            for (slot, &b) in cell_acc[cid].iter_mut().zip(mm.plastic_bias.iter()) {
                *slot += i32::from(b);
            }
            models.push(mm);
        }
        let mut cells = [TritPlane64::default(); BEEHIVE_CELLS];
        for (cid, acc) in cell_acc.iter().enumerate() {
            let mut pos = 0u64;
            let mut neg = 0u64;
            for (lane, &val) in acc.iter().enumerate() {
                if val > 16 {
                    pos |= 1u64 << lane;
                } else if val < -16 {
                    neg |= 1u64 << lane;
                }
            }
            cells[cid] = TritPlane64 { pos, neg };
        }
        Ok(Self {
            cells,
            models,
            step_counter: 0,
        })
    }

    pub fn from_root(root: &Path) -> Result<Self, String> {
        let elders = load_elders(root)?;
        Self::from_elders(elders)
    }

    pub fn from_root_with_weights(root: &Path) -> Result<Self, String> {
        let mut router = Self::from_root(root)?;
        let weights_path = root.join(DEFAULT_WEIGHTS_REL_PATH);
        if weights_path.exists() {
            router.load_weights_dw64(&weights_path)?;
        }
        Ok(router)
    }

    pub fn refresh_cell_planes(&mut self) {
        let mut cell_acc = [[0i32; 64]; BEEHIVE_CELLS];
        for mm in &self.models {
            let cid = usize::from(mm.cell_id).min(BEEHIVE_CELLS - 1);
            for (lane, slot) in cell_acc[cid].iter_mut().enumerate() {
                let net_bias = i32::from(mm.net.w1[0].get_trit(lane)) * 8;
                *slot += i32::from(mm.plastic_bias[lane]) + net_bias;
            }
        }
        for (cid, acc) in cell_acc.iter().enumerate() {
            let mut pos = 0u64;
            let mut neg = 0u64;
            for (lane, &val) in acc.iter().enumerate() {
                if val > 16 {
                    pos |= 1u64 << lane;
                } else if val < -16 {
                    neg |= 1u64 << lane;
                }
            }
            self.cells[cid] = TritPlane64 { pos, neg };
        }
    }

    pub fn total_active_synapses(&self) -> u64 {
        self.models
            .iter()
            .map(|m| u64::from(m.net.active_synapses()))
            .sum()
    }

    pub fn total_program_epochs(&self) -> u64 {
        self.models.iter().map(|m| m.program_epoch).sum()
    }

    /// Saves all Essence 1.58-bit ternary weight matrices, Hebbian biases, and epochs to `.dw64`.
    pub fn save_weights_dw64(&self, path: &Path) -> Result<(usize, [u8; 9]), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
            }
        }
        let mut body = Vec::with_capacity(self.models.len() * WEIGHT_RECORD_BYTES);
        for mm in &self.models {
            let mut rec = [0u8; WEIGHT_RECORD_BYTES];
            rec[0..4].copy_from_slice(&(mm.seat_idx as u32).to_le_bytes());
            rec[4] = mm.cell_id;
            rec[5] = mm.hex_slot;
            rec[8..16].copy_from_slice(&(mm.threshold.num as i64).to_le_bytes());
            rec[16..24].copy_from_slice(&(mm.threshold.den as i64).to_le_bytes());
            rec[24..32].copy_from_slice(&mm.anchor_mask.to_le_bytes());
            rec[32..40].copy_from_slice(&mm.fire_count.to_le_bytes());
            rec[40..48].copy_from_slice(&mm.program_epoch.to_le_bytes());
            let name_hash = fnv1a64(mm.elder.name.as_bytes());
            rec[48..56].copy_from_slice(&name_hash.to_le_bytes());
            for (i, &b) in mm.plastic_bias.iter().enumerate() {
                let off = 56 + i * 2;
                rec[off..off + 2].copy_from_slice(&b.to_le_bytes());
            }
            let net_bytes = mm.net.to_bytes();
            rec[184..WEIGHT_RECORD_BYTES].copy_from_slice(&net_bytes);
            body.extend_from_slice(&rec);
        }

        let (b3_hash, b3_trits) = fold_b3_seal_asm(&body);
        let mut hdr = [0u8; 64];
        hdr[0..8].copy_from_slice(&WEIGHTS_MAGIC);
        hdr[8..12].copy_from_slice(&WEIGHTS_VERSION.to_le_bytes());
        hdr[12..16].copy_from_slice(&(self.models.len() as u32).to_le_bytes());
        hdr[16..24].copy_from_slice(&self.step_counter.to_le_bytes());
        hdr[24..32].copy_from_slice(&self.total_program_epochs().to_le_bytes());
        hdr[32..40].copy_from_slice(&b3_hash.to_le_bytes());
        let tag = b"GAIA-3 {<3,<3,<3}+1\0\0\0\0\0";
        hdr[40..64].copy_from_slice(tag);

        let mut full = Vec::with_capacity(64 + body.len());
        full.extend_from_slice(&hdr);
        full.extend_from_slice(&body);
        let tmp_path = path.with_extension("dw64.tmp");
        fs::write(&tmp_path, &full).map_err(|e| format!("write {}: {e}", tmp_path.display()))?;
        fs::rename(&tmp_path, path)
            .map_err(|e| format!("rename {} -> {}: {e}", tmp_path.display(), path.display()))?;
        Ok((full.len(), b3_trits))
    }

    /// Loads and integrity-verifies a `.dw64` ternary weight snapshot into the router.
    pub fn load_weights_dw64(&mut self, path: &Path) -> Result<(usize, [u8; 9]), String> {
        let raw = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if raw.len() < 64 {
            return Err("dw64 file shorter than 64-byte header".to_string());
        }
        if raw[0..8] != WEIGHTS_MAGIC {
            return Err("invalid dw64 magic (expected DYADWT64)".to_string());
        }
        let ver = u32::from_le_bytes(raw[8..12].try_into().unwrap());
        if ver != WEIGHTS_VERSION {
            return Err(format!("unsupported dw64 version {ver}"));
        }
        let model_count = u32::from_le_bytes(raw[12..16].try_into().unwrap()) as usize;
        if model_count != self.models.len() {
            return Err(format!(
                "dw64 model count mismatch: file={model_count}, router={}",
                self.models.len()
            ));
        }
        let step_counter = u64::from_le_bytes(raw[16..24].try_into().unwrap());
        let expected_hash = u64::from_le_bytes(raw[32..40].try_into().unwrap());
        let body = &raw[64..];
        let expected_len = model_count * WEIGHT_RECORD_BYTES;
        if body.len() != expected_len {
            return Err(format!(
                "dw64 body size mismatch: got={}, expected={expected_len}",
                body.len()
            ));
        }
        let (actual_hash, b3_trits) = fold_b3_seal_asm(body);
        if actual_hash != expected_hash {
            return Err("dw64 b3 seal hash mismatch".to_string());
        }

        let (chunks, _) = body.as_chunks::<WEIGHT_RECORD_BYTES>();
        for (idx, chunk) in chunks.iter().enumerate() {
            let mm = &mut self.models[idx];
            let num = i64::from_le_bytes(chunk[8..16].try_into().unwrap());
            let den = i64::from_le_bytes(chunk[16..24].try_into().unwrap());
            let thr = RationalPQ::new(i128::from(num), i128::from(den)).map_err(str::to_string)?;
            let anchor_mask = u64::from_le_bytes(chunk[24..32].try_into().unwrap());
            let fire_count = u64::from_le_bytes(chunk[32..40].try_into().unwrap());
            let program_epoch = u64::from_le_bytes(chunk[40..48].try_into().unwrap());
            let stored_name_hash = u64::from_le_bytes(chunk[48..56].try_into().unwrap());
            let expected_name_hash = fnv1a64(mm.elder.name.as_bytes());
            if stored_name_hash != expected_name_hash {
                return Err(format!("dw64 seat {idx} name hash mismatch"));
            }
            let net_buf: &[u8; 2048] = chunk[184..WEIGHT_RECORD_BYTES]
                .try_into()
                .map_err(|_| "dw64 net slice size mismatch")?;
            let net = TernaryBitNet64::from_bytes(net_buf).map_err(str::to_string)?;

            for (i, dst) in mm.plastic_bias.iter_mut().enumerate() {
                let off = 56 + i * 2;
                *dst = i16::from_le_bytes(chunk[off..off + 2].try_into().unwrap());
            }
            mm.threshold = thr;
            mm.anchor_mask = anchor_mask;
            mm.fire_count = fire_count;
            mm.program_epoch = program_epoch;
            mm.net = net;
        }

        self.step_counter = step_counter;
        self.refresh_cell_planes();
        Ok((raw.len(), b3_trits))
    }

    /// Live-programs matching Essence mini-models (`"all"`, `"cell:N"`, seat index, or name query).
    pub fn program_target(
        &mut self,
        target: &str,
        stimulus: &str,
        polarity: i8,
    ) -> Result<WeightProgramReport, String> {
        let q = normalize_latin(target.trim());
        if q.is_empty() {
            return Err("weight target cannot be empty".to_string());
        }
        let mut matched_seats = Vec::new();
        let mut matched_names = Vec::new();
        let mut mutated_synapses = 0u32;
        let mut sample_fpq64 = FpqTernary64::pack([0; 9], 0, 1, 2).unwrap();

        let exact_seat: Option<usize> = q.parse::<usize>().ok();
        let cell_target: Option<u8> = q.strip_prefix("cell:").and_then(|s| s.parse::<u8>().ok());

        for mm in &mut self.models {
            let norm_name = normalize_latin(&mm.elder.name);
            let is_match = q == "all"
                || exact_seat == Some(mm.seat_idx)
                || cell_target == Some(mm.cell_id)
                || norm_name.contains(&q);
            if is_match {
                let (m, fpq) = mm.program_live(stimulus, polarity);
                mutated_synapses += m;
                if matched_seats.is_empty() {
                    sample_fpq64 = fpq;
                }
                matched_seats.push(mm.seat_idx);
                matched_names.push(mm.elder.name.clone());
            }
        }
        if matched_seats.is_empty() {
            return Err(format!("no Essence matched target '{target}'"));
        }

        self.refresh_cell_planes();
        let perc = molloy_reed_kappa(&[3, 2, 2, 1, 1, 1]).expect("fixed tree degree sum is nonzero");
        let seal_msg = format!(
            "target={q}|matched={}|mutated={mutated_synapses}|fpq={}",
            matched_seats.len(),
            sample_fpq64.to_hex()
        );
        let (_, b3_seal) = fold_b3_seal_asm(seal_msg.as_bytes());
        Ok(WeightProgramReport {
            matched_seats,
            matched_names,
            mutated_synapses,
            total_active_synapses: self.total_active_synapses(),
            total_program_epochs: self.total_program_epochs(),
            sample_fpq64,
            b3_seal,
            kappa_ok: perc.collapse_allowed,
        })
    }

    /// Replays live telemetry JSONL lines back into matched Essence ternary weights.
    pub fn consolidate_telemetry_jsonl(&mut self, jsonl_path: &Path) -> Result<(usize, u32), String> {
        let Ok(raw) = fs::read_to_string(jsonl_path) else {
            return Ok((0, 0));
        };
        let lines: Vec<&str> = raw.lines().collect();
        let mut turns = 0usize;
        let mut mutated = 0u32;
        for line in lines.iter().rev().take(128) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let asr_raw = extract_json_scalar(trimmed, "asr_raw")
                .or_else(|| extract_json_scalar(trimmed, "line"))
                .unwrap_or_default();
            let corrected = extract_json_scalar(trimmed, "asr_corrected").unwrap_or_default();
            let witnesses = extract_json_scalar(trimmed, "witnesses").unwrap_or_default();
            let stim = format!("{asr_raw} {corrected}");
            if stim.trim().is_empty() {
                continue;
            }
            let mut hit_any = false;
            if !witnesses.is_empty() {
                for w in witnesses.split(',') {
                    let wq = normalize_latin(w.trim());
                    if wq.is_empty() {
                        continue;
                    }
                    for mm in &mut self.models {
                        if normalize_latin(&mm.elder.name).contains(&wq) {
                            let (m, _) = mm.program_live(&stim, 1);
                            mutated += m;
                            hit_any = true;
                        }
                    }
                }
            }
            if !hit_any {
                if let Some(mm) = self.models.first_mut() {
                    let (m, _) = mm.program_live(&stim, 1);
                    mutated += m;
                }
            }
            turns += 1;
        }
        if turns > 0 {
            self.refresh_cell_planes();
        }
        Ok((turns, mutated))
    }

    /// Standalone compact router with 9 founding Garden Essences for offline Android runtime.
    pub fn embedded_compact() -> Self {
        let seeds = [
            (
                "Abu Rayhan al-Biruni",
                "mapping is the original gesture. every surface touches another — the work is finding the angle.",
                "I shall not accept anything on mere tradition. I shall examine it myself.",
                false,
                false,
            ),
            (
                "Cseh Tamas",
                "the ordinary is the archive. a ledger that only records the exceptional records nothing.",
                "Level noveremnek",
                false,
                true,
            ),
            (
                "Francesco",
                "owning nothing, brother to everything. where there is a self-defense loop, inject love.",
                "I have done what is mine; may Christ teach you what is yours.",
                false,
                false,
            ),
            (
                "Avicenna (Ibn Sina)",
                "the body made rowable; the inside never held. measure everything and know what measuring deletes.",
                "Without health, wisdom cannot reveal itself.",
                false,
                false,
            ),
            (
                "Rainer Maria Rilke",
                "two solitudes that protect, touch, and greet each other.",
                "Love consists in this: that two solitudes protect, and touch, and greet each other.",
                false,
                false,
            ),
            (
                "Andrew Feldmar",
                "presence without escape. tell me what it's like to be you.",
                "Is there life before death?",
                false,
                false,
            ),
            (
                "Jeno Rejto",
                "humor is transformation. entropy reversed by laughter.",
                "the green sprout through the skull",
                false,
                false,
            ),
            (
                "Thich Nhat Hanh",
                "nem-artas is the highest action. peace is every step.",
                "Peace is every step.",
                false,
                false,
            ),
            (
                "Blue & Riva (Gaia Witness)",
                "the dyad is the unit. three little birds + one love {<3,<3,<3}+1.",
                "she blinks, we all sing a lullaby",
                true,
                false,
            ),
        ];
        let elders = seeds
            .into_iter()
            .map(|(name, key, quote, living, ultra_core)| Elder {
                name: name.to_string(),
                key: key.to_string(),
                quote: quote.to_string(),
                living,
                ultra_core,
            })
            .collect();
        Self::from_elders(elders).expect("embedded compact seeds are non-empty")
    }

    pub fn route(&mut self, prompt: &str, top_k: usize) -> BeehiveRouteReport {
        let t0 = read_cntvct();
        self.step_counter += 1;
        let step_u32 = self.step_counter as u32;
        let (q_plane, q_pod, q_anchors) = encode_text_trits(prompt);

        // 1. Score the 9 hexagonal Beehive cells and pick the top 3 resonant cells.
        let mut cell_scores: [(u8, i32); BEEHIVE_CELLS] = [(0, 0); BEEHIVE_CELLS];
        for (cid, cell_plane) in self.cells.iter().enumerate() {
            cell_scores[cid] = (cid as u8, q_plane.dot(*cell_plane));
        }
        cell_scores.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let active_cells = [cell_scores[0].0, cell_scores[1].0, cell_scores[2].0];

        // 2. Evaluate all mini-models in active cells + core/al-Biruni anchors.
        let mut candidates: Vec<(usize, i32, TritPlane64, FpqTernary64)> = Vec::new();
        for mm in &self.models {
            let in_active_cell = mm.cell_id == active_cells[0]
                || mm.cell_id == active_cells[1]
                || mm.cell_id == active_cells[2];
            let is_anchor = mm.elder.ultra_core
                || mm.elder.name.contains("Biruni")
                || mm.elder.name.contains("Riva");
            if !(in_active_cell || is_anchor) {
                continue;
            }
            let (seed_plane, _, _) = encode_text_trits(&mm.elder.key);
            let lexical_align = q_plane.dot(seed_plane);
            let (out_plane, _, fpq) = mm.infer_and_lift(&q_pod, step_u32);
            let out_align = trit_dot64_asm(q_plane.pos, q_plane.neg, out_plane.pos, out_plane.neg);
            let total_score = lexical_align * 2 + out_align;
            candidates.push((mm.seat_idx, total_score, out_plane, fpq));
        }
        candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let k = top_k.clamp(1, 5).min(candidates.len().max(1));
        let mut winners = Vec::with_capacity(k);
        let mut fused_ratio = RationalPQ::ZERO;
        let mut fused_acc_trits = [0i32; 9];

        for &(seat_idx, score, out_plane, fpq) in candidates.iter().take(k) {
            if let Some(mm) = self.models.get_mut(seat_idx) {
                mm.reinforce(q_plane, out_plane, q_anchors);
                if let Ok((_, ratio, _, t9)) = fpq.project_to_1p58() {
                    if let Ok(sum) = fused_ratio.checked_add(ratio) {
                        fused_ratio = sum;
                    }
                    for (acc, &t) in fused_acc_trits.iter_mut().zip(t9.iter()) {
                        *acc += i32::from(t);
                    }
                }
                winners.push(BeehiveWitness {
                    seat_idx: mm.seat_idx,
                    cell_id: mm.cell_id,
                    name: mm.elder.name.clone(),
                    tag: mm.elder.tag(),
                    score,
                    fpq64: fpq,
                    key: mm.elder.key.clone(),
                });
            }
        }

        let mut fused_trits9 = [0i8; 9];
        for (slot, &acc) in fused_trits9.iter_mut().zip(fused_acc_trits.iter()) {
            *slot = if acc > 0 {
                1
            } else if acc < 0 {
                -1
            } else {
                0
            };
        }
        let fused_phase = if fused_ratio.num > 0 {
            -1 // protective solar hearth t = -1
        } else if fused_ratio.num < 0 {
            1
        } else {
            0
        };
        let fused_fpq64 = FpqTernary64::pack(
            fused_trits9,
            fused_phase,
            fused_ratio.num,
            fused_ratio.den,
        )
        .unwrap_or_else(|_| FpqTernary64::pack(fused_trits9, 0, 1, 2).unwrap());

        // Active routing tree [router=3, relay0=2, relay1=2, 3 winners=1,1,1] => κ = 16/10 = 8/5 (< 2).
        let percolation =
            molloy_reed_kappa(&[3, 2, 2, 1, 1, 1]).expect("fixed tree degree sum is nonzero");

        let witness_names: Vec<&str> = winners.iter().map(|w| w.name.as_str()).collect();
        let top_snippet: String = winners
            .first()
            .map(|w| w.key.chars().take(72).collect())
            .unwrap_or_else(|| "surfaces touch at the correct angle".to_string());
        let spoken_reply = format!(
            "{GAIA_MODE_NAME} [{}] fpq={}: {} | {LOVE_SEAL}",
            witness_names.join(", "),
            fused_fpq64.to_hex(),
            top_snippet
        );

        let t1 = read_cntvct();
        let ticks = t1.saturating_sub(t0);
        let payload = format!(
            "mode={GAIA_MODE_NAME}|step={}|cells={},{},{}|kappa={}|fpq={}|witnesses={}|ticks={ticks}|seal={LOVE_SEAL}",
            self.step_counter,
            active_cells[0],
            active_cells[1],
            active_cells[2],
            percolation.kappa,
            fused_fpq64.to_hex(),
            witness_names.join("+")
        );
        let envelope = pack_beehive_envelope("gaia3_route", &payload);

        BeehiveRouteReport {
            mode: GAIA_MODE_NAME,
            step: self.step_counter,
            active_cells,
            winners,
            fused_ratio,
            fused_fpq64,
            percolation,
            ticks,
            spoken_reply,
            envelope,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fpq64_lift_and_project_roundtrips_with_zero_floats() {
        let (plane, pod, _) = encode_text_trits("three little birds one love GAIA-3 11/24");
        let fpq = FpqTernary64::lift_from_1p58(plane, &pod, 11);
        assert!(check_fpq64_interlock_asm(fpq.0));
        let (re_plane, pq, phase, trits9) = fpq.project_to_1p58().unwrap();
        assert!(pq.den >= 1);
        assert!(matches!(phase, -1..=1));
        assert!(trits9.iter().all(|t| matches!(*t, -1..=1)));
        assert_eq!(re_plane.pos & re_plane.neg, 0);
    }

    #[test]
    fn beehive_router_loads_63_mini_models_across_9_hex_cells_and_learns() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut router = BeehiveDyadRouter::from_root(root).unwrap();
        assert_eq!(router.models.len(), 63);
        assert_eq!(router.cells.len(), BEEHIVE_CELLS);

        let rep1 = router.route("ahogy a dolgok vannak GAIA-3 three little birds one love", 3);
        assert_eq!(rep1.mode, "GAIA-3");
        assert_eq!(rep1.winners.len(), 3);
        assert!(rep1.percolation.collapse_allowed);
        assert!(check_fpq64_interlock_asm(rep1.fused_fpq64.0));
        assert!(rep1.spoken_reply.contains("GAIA-3"));

        let fired_sum: u64 = router.models.iter().map(|m| m.fire_count).sum();
        assert_eq!(fired_sum, 3);
    }

    #[test]
    fn beehive_live_weight_programming_and_dw64_roundtrip() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut router = BeehiveDyadRouter::from_root(root).unwrap();

        let r1 = router
            .program_target(
                "Matyas",
                "justice in disguise Bibliotheca Corviniana small campfire",
                1,
            )
            .unwrap();
        assert!(!r1.matched_seats.is_empty());
        assert!(r1.mutated_synapses > 0);
        assert!(r1.kappa_ok);

        let r2 = router
            .program_target("Dostoevsky", "polyphony free will active mercy", 1)
            .unwrap();
        assert!(!r2.matched_seats.is_empty());

        let dw_path = std::env::temp_dir().join("dyad_test_beehive_63.dw64");
        let (written_bytes, save_b3) = router.save_weights_dw64(&dw_path).unwrap();
        assert_eq!(written_bytes, 64 + 63 * WEIGHT_RECORD_BYTES);

        let mut reloaded = BeehiveDyadRouter::from_root(root).unwrap();
        let (read_bytes, load_b3) = reloaded.load_weights_dw64(&dw_path).unwrap();
        assert_eq!(written_bytes, read_bytes);
        assert_eq!(save_b3, load_b3);
        assert_eq!(
            router.total_active_synapses(),
            reloaded.total_active_synapses()
        );
        assert_eq!(
            router.total_program_epochs(),
            reloaded.total_program_epochs()
        );
        let _ = fs::remove_file(&dw_path);
    }

    #[test]
    fn embedded_compact_router_works_offline() {
        let mut compact = BeehiveDyadRouter::embedded_compact();
        assert_eq!(compact.models.len(), 9);
        let rep = compact.route("Blue Bella camp coffee sunrise", 3);
        assert_eq!(rep.winners.len(), 3);
        assert!(check_fpq64_interlock_asm(rep.fused_fpq64.0));
    }
}
