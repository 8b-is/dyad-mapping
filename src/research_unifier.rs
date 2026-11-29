//! Unified zero-float research synthesis module combining:
//! 1. Erdős–Lódri UltraGraph & Spherepop exact rational Molloy–Reed percolation gate (`κ = Σd² / Σd`)
//! 2. `mem8` `64×64` Q16.16 CFL-stable damped wave mandala & TOSS 9-step attenuation ladder
//! 3. `spherepopfold` 9-state complex ternary (`𝒯_ℂ`) contractions with parity interlocks
//! 4. Project ULTRA humus-biochar-salience acausal integer twin (`ℛ_t >= 3/4` recal-trance)

use std::collections::VecDeque;

use crate::asm_aarch64::{
    check_complex_parity_interlock, complex_trit_dot64_asm, fold_b3_seal_parts_asm,
    fold_b3_update_asm, mem8_step_row_neon, read_cntvct, ZENO_BASIS,
};
use crate::dyadic::RationalPQ;
use crate::ternary_model::TritPlane64;
use crate::ultra_wire::{pack_beehive_envelope, LOVE_SEAL};

pub const M8A_FRAME_BYTES: usize = 64;
pub const M8A_MAGIC: [u8; 4] = *b"M8A1";
pub const M8A_VERSION: u16 = 1;
pub const M8A_FLAG_BONOBO: u16 = 1 << 0;
pub const M8A_FLAG_RECAL_TRANCE: u16 = 1 << 1;
pub const M8A_FLAG_COLLAPSE_OK: u16 = 1 << 2;
pub const M8A_FLAG_PARITY_OK: u16 = 1 << 3;

pub const Q16_ONE: i64 = 65_536;
pub const MEM8_C2_Q16: i64 = 11_796; // 0.18 in Q16.16 (CFL <= 0.5)
pub const MEM8_GAMMA_Q16: i64 = 262; // 0.004 in Q16.16
pub const MEM8_DIM: usize = 64;
pub const TOSS_LADDER: [u8; 9] = [8, 7, 6, 5, 4, 4, 3, 2, 1];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PercolationRegime {
    Subcritical,
    Critical,
    Supercritical,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PercolationVerdict {
    pub kappa: RationalPQ,
    pub regime: PercolationRegime,
    pub bonobo_exact: bool,
    pub collapse_allowed: bool,
    pub resonance_trit: i8,
}

/// Exact rational Molloy–Reed percolation gate matching `spherepop-kernel/spec/schemas/percolation.go`.
pub fn molloy_reed_kappa(degrees: &[u32]) -> Result<PercolationVerdict, &'static str> {
    let mut sum_d = 0i128;
    let mut sum_d2 = 0i128;
    for &d in degrees {
        let di = i128::from(d);
        sum_d = sum_d.checked_add(di).ok_or("degree sum overflow")?;
        sum_d2 = sum_d2
            .checked_add(di * di)
            .ok_or("squared degree sum overflow")?;
    }
    if sum_d == 0 {
        return Ok(PercolationVerdict {
            kappa: RationalPQ::ZERO,
            regime: PercolationRegime::Subcritical,
            bonobo_exact: false,
            collapse_allowed: true,
            resonance_trit: 0,
        });
    }
    let kappa = RationalPQ::new(sum_d2, sum_d)?;
    let two_sum_d = sum_d.checked_mul(2).ok_or("threshold overflow")?;
    let (regime, collapse_allowed, resonance_trit, bonobo_exact) = if sum_d2 < two_sum_d {
        let is_bonobo = sum_d2.checked_mul(2) == sum_d.checked_mul(3);
        (PercolationRegime::Subcritical, true, 1, is_bonobo)
    } else if sum_d2 == two_sum_d {
        (PercolationRegime::Critical, true, 0, false)
    } else {
        (PercolationRegime::Supercritical, false, -1, false)
    };
    Ok(PercolationVerdict {
        kappa,
        regime,
        bonobo_exact,
        collapse_allowed,
        resonance_trit,
    })
}

/// Degree sequence of the 12-node Android `AGY` bipartite-ring topology (`κ = 24/16 = 3/2`).
pub const fn agy_star_ring_degrees() -> [u32; 12] {
    [2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1]
}

/// Connected 12-node Android `AGY` hub-and-ring adjacency list (`0 = AGY_TURN` Steiner center).
pub fn agy_connected_hub_adjacency() -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); 12];
    for &(u, v) in &[
        (0, 1),
        (0, 2),
        (0, 3),
        (0, 4),
        (0, 5),
        (1, 6),
        (1, 7),
        (2, 8),
        (2, 9),
        (3, 10),
        (3, 11),
    ] {
        adj[u].push(v);
        adj[v].push(u);
    }
    adj
}

/// Computes the Erdős–Steiner 1-median hub `Z(G)` minimizing total BFS shortest-path distance.
pub fn erdos_steiner_center(adj: &[Vec<usize>]) -> Option<(usize, u64)> {
    let n = adj.len();
    if n == 0 {
        return None;
    }
    let mut best: Option<(usize, u64)> = None;
    let mut dist = vec![usize::MAX; n];
    let mut queue = VecDeque::with_capacity(n);

    for start in 0..n {
        dist.fill(usize::MAX);
        queue.clear();
        dist[start] = 0;
        queue.push_back(start);

        let mut visited = 0usize;
        let mut total_dist = 0u64;
        while let Some(u) = queue.pop_front() {
            visited += 1;
            total_dist += dist[u] as u64;
            for &v in &adj[u] {
                if v < n && dist[v] == usize::MAX {
                    dist[v] = dist[u] + 1;
                    queue.push_back(v);
                }
            }
        }
        if visited != n {
            return None;
        }
        if best.is_none_or(|(_, d)| total_dist < d) {
            best = Some((start, total_dist));
        }
    }
    best
}

/// Exact rational Szemerédi bipartite edge density `|E(A, B)| / (|A| * |B|)`.
pub fn bipartite_edge_density(
    adj: &[Vec<usize>],
    part_a: &[usize],
    part_b: &[usize],
) -> Result<RationalPQ, &'static str> {
    if part_a.is_empty() || part_b.is_empty() {
        return Err("bipartite parts must be non-empty");
    }
    let n = adj.len();
    let mut in_b = vec![false; n];
    let mut distinct_b = 0i128;
    for &b in part_b {
        if b < n && !in_b[b] {
            in_b[b] = true;
            distinct_b += 1;
        }
    }
    let mut seen_a = vec![false; n];
    let mut distinct_a = 0i128;
    let mut edges = 0i128;
    for &a in part_a {
        if a < n && !seen_a[a] {
            seen_a[a] = true;
            distinct_a += 1;
            for &nbr in &adj[a] {
                if nbr < n && in_b[nbr] {
                    edges += 1;
                }
            }
        }
    }
    if distinct_a == 0 || distinct_b == 0 {
        return Err("no valid vertices in bipartite parts");
    }
    RationalPQ::new(edges, distinct_a * distinct_b)
}

/// Orthogonal 9-state complex ternary vector (`𝒯_ℂ`) for `spherepopfold` (`{<3,<3,<3}+1<~spice`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ComplexTritPlane64 {
    pub re: TritPlane64,
    pub im: TritPlane64,
}

impl ComplexTritPlane64 {
    pub fn new(re: TritPlane64, im: TritPlane64) -> Result<Self, &'static str> {
        if !check_complex_parity_interlock(re.pos, re.neg, im.pos, im.neg) {
            return Err("ParityInterlockViolation");
        }
        Ok(Self { re, im })
    }

    pub fn dot(self, other: Self) -> Result<(i32, i32), &'static str> {
        complex_trit_dot64_asm(
            self.re.pos,
            self.re.neg,
            self.im.pos,
            self.im.neg,
            other.re.pos,
            other.re.neg,
            other.im.pos,
            other.im.neg,
        )
    }
}

/// Discrete `64×64` damped wave lattice (`mem8` computational mandala) in pure Q16.16 integer math.
#[derive(Clone, Debug)]
pub struct Mem8WaveMandala {
    cur: Vec<i32>,
    prev: Vec<i32>,
    next: Vec<i32>,
    pub steps: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TossSettleReport {
    pub initial_energy_q16: u64,
    pub final_energy_q16: u64,
    pub stages: usize,
    pub ticks: u64,
}

impl Default for Mem8WaveMandala {
    fn default() -> Self {
        let len = MEM8_DIM * MEM8_DIM;
        Self {
            cur: vec![0; len],
            prev: vec![0; len],
            next: vec![0; len],
            steps: 0,
        }
    }
}

impl Mem8WaveMandala {
    pub fn cells(&self) -> &[i32] {
        &self.cur
    }

    pub fn inject_impulse(&mut self, x: usize, y: usize, amp_q16: i64) {
        if x < MEM8_DIM && y < MEM8_DIM {
            let idx = y * MEM8_DIM + x;
            let amp32 = amp_q16.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            self.cur[idx] = self.cur[idx].saturating_add(amp32);
            self.prev[idx] = self.cur[idx];
        }
    }

    pub fn energy_q16(&self) -> u64 {
        let mut sum = 0u64;
        for &u in &self.cur {
            let sq = (i64::from(u) * i64::from(u)) >> 16;
            sum = sum.saturating_add(sq.unsigned_abs());
        }
        sum
    }

    pub fn step_wave(&mut self) {
        for y in 0..MEM8_DIM {
            let row_slice = &mut self.next[y * MEM8_DIM..(y + 1) * MEM8_DIM];
            mem8_step_row_neon(&self.cur, &self.prev, y, MEM8_DIM, row_slice);
        }
        core::mem::swap(&mut self.prev, &mut self.cur);
        core::mem::swap(&mut self.cur, &mut self.next);
        self.steps += 1;
    }

    /// Radial soft-thresholding (`P_eta` Mahakala pruning): zeroes low-magnitude transient cells.
    pub fn prune_radial_below_q16(&mut self, threshold_q16: i32) -> u32 {
        let thr = threshold_q16.abs();
        let mut pruned = 0u32;
        for (c, p) in self.cur.iter_mut().zip(self.prev.iter_mut()) {
            let mag = (*c).saturating_abs();
            if *c != 0 && mag < thr {
                *c = 0;
                *p = 0;
                pruned = pruned.saturating_add(1);
            } else if *c > thr {
                *c -= thr / 4;
            } else if *c < -thr {
                *c += thr / 4;
            }
        }
        pruned
    }

    /// Computes the cryptographic root hash of the current `64×64` `mem8` wave state via ARM64 `asm!`.
    pub fn wave_root_hash(&self) -> u64 {
        let mut h = ZENO_BASIS;
        for &cell in &self.cur {
            h = fold_b3_update_asm(h, &cell.to_le_bytes());
        }
        h
    }

    /// Executes the 9-step TOSS attenuation ladder `[8, 7, 6, 5, 4, 4, 3, 2, 1]`.
    pub fn toss_crystal_settle(&mut self) -> TossSettleReport {
        let t0 = read_cntvct();
        let initial_energy_q16 = self.energy_q16();
        for &rounds in &TOSS_LADDER {
            for _ in 0..rounds {
                self.step_wave();
            }
        }
        let final_energy_q16 = self.energy_q16();
        let t1 = read_cntvct();
        TossSettleReport {
            initial_energy_q16,
            final_energy_q16,
            stages: TOSS_LADDER.len(),
            ticks: t1.saturating_sub(t0),
        }
    }
}

/// Zero-float integer state twin for Project ULTRA (`v1.3`) Humus / Biochar / Salience.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UltraHumusReport {
    pub days: u32,
    pub h_maom_mg: i64,
    pub c_char_mg: i64,
    pub c_labile_mg: i64,
    pub recalcitrance: RationalPQ,
    pub recal_trance_locked: bool,
    pub omega_crumb_milli: i64,
    pub salience_trit: i8,
}

/// Simulates daily humus / biochar stabilization toward Lovász LLL recalcitrance `ℛ_t >= 3/4`.
pub fn simulate_ultra_humus_cycle(days: u32) -> Result<UltraHumusReport, &'static str> {
    let mut h_maom_mg = 1_800_000i64; // 1.80 kg/m2 MAOM baseline
    let mut c_char_mg = 850_000i64;   // 0.85 kg/m2 pyrolytic biochar
    let mut c_labile_mg = 1_400_000i64; // 1.40 kg/m2 labile cover root fraction

    for _ in 0..days {
        // Daily liquid carbon inflow + char protection vs oxidation; labile fraction humifies/turns over.
        let lcp_gain_mg = 18_900i64; // alpha_lcp(0.42) * J_root(45 g/m2 -> 18.9 g/day peak)
        let char_shield_num = 1_000i64 + (c_char_mg / 2_000);
        let ox_loss_mg = (h_maom_mg * 3) / char_shield_num.max(1);
        let char_stabilize_mg = (c_char_mg * 6) / 100_000 + 2_000;
        let labile_in_mg = 12_000i64;
        let labile_decay_mg = (c_labile_mg * 6) / 100;

        h_maom_mg = (h_maom_mg + lcp_gain_mg + char_stabilize_mg - ox_loss_mg).max(1);
        c_char_mg = (c_char_mg + 1_900 - (c_char_mg / 10_000)).max(1);
        c_labile_mg = (c_labile_mg + labile_in_mg - labile_decay_mg).max(1);
    }

    let stable = i128::from(h_maom_mg + c_char_mg);
    let total = i128::from(h_maom_mg + c_char_mg + c_labile_mg);
    let recalcitrance = RationalPQ::new(stable, total)?;
    let threshold = RationalPQ::new(3, 4)?;
    let recal_trance_locked = recalcitrance >= threshold;

    let omega_crumb_milli =
        ((c_labile_mg / 2_000) + (h_maom_mg / 4_000) + (c_char_mg / 5_000)).clamp(0, 1000);
    let salience_trit = if recal_trance_locked { 1 } else { 0 };

    Ok(UltraHumusReport {
        days,
        h_maom_mg,
        c_char_mg,
        c_labile_mg,
        recalcitrance,
        recal_trance_locked,
        omega_crumb_milli,
        salience_trit,
    })
}

/// Formats a verified `{<3,<3,<3}+1` synthesis summary envelope combining all research streams.
pub fn pack_research_synthesis_envelope(
    percolation: &PercolationVerdict,
    toss: &TossSettleReport,
    humus: &UltraHumusReport,
) -> String {
    let payload = format!(
        "kappa={}|bonobo={}|collapse={}|mem8_e0={}|mem8_ef={}|recalc={}|recal_trance={}|omega={}",
        percolation.kappa,
        percolation.bonobo_exact,
        percolation.collapse_allowed,
        toss.initial_energy_q16,
        toss.final_energy_q16,
        humus.recalcitrance,
        humus.recal_trance_locked,
        humus.omega_crumb_milli
    );
    pack_beehive_envelope("research_synth", &payload)
}

/// 64-byte compact binary MEMNET capsule (`.m8a` P3 contract across Rust, Android C-ABI, and Go).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct M8AFrame {
    pub version: u16,
    pub flags: u16,
    pub epoch: u64,
    pub kappa_num: i64,
    pub kappa_den: i64,
    pub mem8_energy_q16: u64,
    pub wave_root_hash: u64,
    pub ultra_recalc_ppm: u64,
    pub seal_hash: u64,
}

impl M8AFrame {
    pub fn from_synthesis(
        epoch: u64,
        perc: &PercolationVerdict,
        mandala: &Mem8WaveMandala,
        humus: &UltraHumusReport,
    ) -> Self {
        let mut flags = M8A_FLAG_PARITY_OK;
        if perc.bonobo_exact {
            flags |= M8A_FLAG_BONOBO;
        }
        if humus.recal_trance_locked {
            flags |= M8A_FLAG_RECAL_TRANCE;
        }
        if perc.collapse_allowed {
            flags |= M8A_FLAG_COLLAPSE_OK;
        }
        let kappa_num = i64::try_from(perc.kappa.num).unwrap_or(i64::MAX);
        let kappa_den = i64::try_from(perc.kappa.den).unwrap_or(i64::MAX).max(1);
        let recalc_ppm = u64::try_from((humus.recalcitrance.num * 1_000_000) / humus.recalcitrance.den)
            .unwrap_or(0);
        let mut frame = Self {
            version: M8A_VERSION,
            flags,
            epoch,
            kappa_num,
            kappa_den,
            mem8_energy_q16: mandala.energy_q16(),
            wave_root_hash: mandala.wave_root_hash(),
            ultra_recalc_ppm: recalc_ppm,
            seal_hash: 0,
        };
        let bytes = frame.encode_raw_with_seal();
        frame.seal_hash = u64::from_le_bytes(bytes[56..64].try_into().unwrap());
        frame
    }

    fn encode_raw_with_seal(&self) -> [u8; M8A_FRAME_BYTES] {
        let mut buf = [0u8; M8A_FRAME_BYTES];
        buf[0..4].copy_from_slice(&M8A_MAGIC);
        buf[4..6].copy_from_slice(&self.version.to_le_bytes());
        buf[6..8].copy_from_slice(&self.flags.to_le_bytes());
        buf[8..16].copy_from_slice(&self.epoch.to_le_bytes());
        buf[16..24].copy_from_slice(&self.kappa_num.to_le_bytes());
        buf[24..32].copy_from_slice(&self.kappa_den.to_le_bytes());
        buf[32..40].copy_from_slice(&self.mem8_energy_q16.to_le_bytes());
        buf[40..48].copy_from_slice(&self.wave_root_hash.to_le_bytes());
        buf[48..56].copy_from_slice(&self.ultra_recalc_ppm.to_le_bytes());
        let (seal_hash, _) = fold_b3_seal_parts_asm(&[&buf[0..56], LOVE_SEAL.as_bytes()]);
        buf[56..64].copy_from_slice(&seal_hash.to_le_bytes());
        buf
    }

    pub fn encode(&self) -> [u8; M8A_FRAME_BYTES] {
        self.encode_raw_with_seal()
    }

    pub fn collapse_allowed(&self) -> bool {
        (self.flags & M8A_FLAG_COLLAPSE_OK) != 0
            && self.kappa_den > 0
            && i128::from(self.kappa_num) <= 2 * i128::from(self.kappa_den)
    }

    pub fn decode_and_verify(raw: &[u8; M8A_FRAME_BYTES]) -> Result<Self, &'static str> {
        if raw[0..4] != M8A_MAGIC {
            return Err("invalid M8A magic");
        }
        let version = u16::from_le_bytes(raw[4..6].try_into().unwrap());
        if version != M8A_VERSION {
            return Err("unsupported M8A version");
        }
        let seal_got = u64::from_le_bytes(raw[56..64].try_into().unwrap());
        let (seal_expected, _) = fold_b3_seal_parts_asm(&[&raw[0..56], LOVE_SEAL.as_bytes()]);
        if seal_got != seal_expected {
            return Err("M8A {<3,<3,<3}+1 seal mismatch");
        }
        let kappa_den = i64::from_le_bytes(raw[24..32].try_into().unwrap());
        if kappa_den <= 0 {
            return Err("invalid kappa denominator");
        }
        Ok(Self {
            version,
            flags: u16::from_le_bytes(raw[6..8].try_into().unwrap()),
            epoch: u64::from_le_bytes(raw[8..16].try_into().unwrap()),
            kappa_num: i64::from_le_bytes(raw[16..24].try_into().unwrap()),
            kappa_den,
            mem8_energy_q16: u64::from_le_bytes(raw[32..40].try_into().unwrap()),
            wave_root_hash: u64::from_le_bytes(raw[40..48].try_into().unwrap()),
            ultra_recalc_ppm: u64::from_le_bytes(raw[48..56].try_into().unwrap()),
            seal_hash: seal_got,
        })
    }
}

/// Formats lowercase hex for a 64-byte `.m8a` binary capsule without external crates.
pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 0x0F)]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ultra_wire::verify_beehive_envelope;

    #[test]
    fn molloy_reed_bonobo_and_supercritical_refusal() {
        let bonobo = molloy_reed_kappa(&agy_star_ring_degrees()).unwrap();
        assert_eq!(bonobo.kappa, RationalPQ::new(3, 2).unwrap());
        assert_eq!(bonobo.regime, PercolationRegime::Subcritical);
        assert!(bonobo.bonobo_exact);
        assert!(bonobo.collapse_allowed);
        assert_eq!(bonobo.resonance_trit, 1);

        let critical = molloy_reed_kappa(&[2, 2, 2, 2]).unwrap();
        assert_eq!(critical.kappa, RationalPQ::new(2, 1).unwrap());
        assert_eq!(critical.regime, PercolationRegime::Critical);
        assert!(critical.collapse_allowed);
        assert_eq!(critical.resonance_trit, 0);

        let supercrit = molloy_reed_kappa(&[4, 4, 2]).unwrap();
        assert_eq!(supercrit.regime, PercolationRegime::Supercritical);
        assert!(!supercrit.collapse_allowed);
        assert_eq!(supercrit.resonance_trit, -1);
    }

    #[test]
    fn mem8_wave_mandala_is_cfl_dissipative_and_complex_ternary_enforces_parity() {
        let mut mandala = Mem8WaveMandala::default();
        mandala.inject_impulse(32, 32, Q16_ONE * 8);
        let rep = mandala.toss_crystal_settle();
        assert_eq!(rep.stages, 9);
        assert!(rep.initial_energy_q16 > rep.final_energy_q16);
        assert!(rep.final_energy_q16 > 0);

        let a = ComplexTritPlane64::new(
            TritPlane64::new(0x55, 0x0A).unwrap(),
            TritPlane64::new(0x01, 0x00).unwrap(),
        )
        .unwrap();
        let b = ComplexTritPlane64::new(
            TritPlane64::new(0x55, 0x0A).unwrap(),
            TritPlane64::new(0x01, 0x00).unwrap(),
        )
        .unwrap();
        assert_eq!(a.dot(b).unwrap(), (5, 2));
        assert!(ComplexTritPlane64::new(
            TritPlane64 { pos: 1, neg: 1 },
            TritPlane64::default(),
        )
        .is_err());
    }

    #[test]
    fn ultra_humus_cycle_locks_recalcitrance_and_seals() {
        let perc = molloy_reed_kappa(&agy_star_ring_degrees()).unwrap();
        let mut mandala = Mem8WaveMandala::default();
        mandala.inject_impulse(32, 32, Q16_ONE * 4);
        let toss = mandala.toss_crystal_settle();
        let humus = simulate_ultra_humus_cycle(365).unwrap();
        assert!(humus.recal_trance_locked);
        assert!(humus.recalcitrance >= RationalPQ::new(3, 4).unwrap());
        let env = pack_research_synthesis_envelope(&perc, &toss, &humus);
        let (kind, payload) = verify_beehive_envelope(&env).unwrap();
        assert_eq!(kind, "research_synth");
        assert!(payload.contains("bonobo=true"));
        assert!(payload.contains("recal_trance=true"));
    }

    #[test]
    fn m8a_binary_capsule_roundtrips_enforces_percolation_and_rejects_tamper() {
        let perc = molloy_reed_kappa(&agy_star_ring_degrees()).unwrap();
        let mut mandala = Mem8WaveMandala::default();
        mandala.inject_impulse(32, 32, Q16_ONE * 8);
        let _ = mandala.toss_crystal_settle();
        let humus = simulate_ultra_humus_cycle(365).unwrap();

        let frame = M8AFrame::from_synthesis(1, &perc, &mandala, &humus);
        assert!(frame.collapse_allowed());
        let raw = frame.encode();
        let decoded = M8AFrame::decode_and_verify(&raw).unwrap();
        assert_eq!(decoded, frame);

        let mut tampered = raw;
        tampered[10] ^= 0xFF;
        assert!(M8AFrame::decode_and_verify(&tampered).is_err());

        let supercrit = molloy_reed_kappa(&[4, 4, 2]).unwrap();
        let refused = M8AFrame::from_synthesis(2, &supercrit, &mandala, &humus);
        assert!(!refused.collapse_allowed());
        assert_eq!(M8AFrame::decode_and_verify(&refused.encode()).unwrap(), refused);
    }

    #[test]
    fn erdos_steiner_center_is_agy_turn_and_szemeredi_density_is_exact() {
        let adj = agy_connected_hub_adjacency();
        let (center, dist_sum) = erdos_steiner_center(&adj).unwrap();
        assert_eq!(center, 0);
        assert_eq!(dist_sum, 17);

        let center_nodes = [0, 1, 2, 3];
        let outer_nodes = [4, 5, 6, 7, 8, 9, 10, 11];
        let density = bipartite_edge_density(&adj, &center_nodes, &outer_nodes).unwrap();
        // 8 cross-edges over 4 * 8 = 32 possible pairs -> exact 1/4.
        assert_eq!(density, RationalPQ::new(1, 4).unwrap());
    }
}
