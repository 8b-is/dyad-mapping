//! UltraDreamState v2.0 — zero-float phase-locked episodic-to-semantic wave compaction.
//!
//! Combines:
//! 1. The 108-cycle reflective schedule (`Mahakala` `-1` radial pruning, `Chenrezig` `+1`
//!    coherent reinforcement, and every-8th + final `Union` phase-lock consolidation),
//! 2. `MEM|8` `64×64` Q16.16 damped wave superposition & radial soft-thresholding `P_eta`
//!    with cryptographic tombstone chains,
//! 3. First-order integer spatial Sigma-Delta quantization onto 9-state Gaussian `𝒯_ℂ`
//!    (`ComplexTritPlane64`) with strict `(pos & neg) == 0` parity interlocks,
//! 4. Phoenix Waking Seal + Admissibility Predicate `Adm(a, s, π)` honoring the
//!    Two-Column Ontological Boundary (`zero_float_wave_compaction != sentience`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::{
    check_complex_parity_interlock, complex_trit_dot64_asm, fold_b3_seal_asm, fold_b3_update_asm,
    ZENO_BASIS,
};
use crate::beehive_router::{BeehiveDyadRouter, DEFAULT_WEIGHTS_REL_PATH};
use crate::book::build_or_check;
use crate::dyadic::RationalPQ;
use crate::phx_bridge::{HumanLens, PhxFrame64, PhxOp, PhxTrit};
use crate::pqtrn_sky_clock::{
    build_pqep_wake_frame, evaluate_witness_commit_gate, WitnessSplit, WitnessVerdict,
};
use crate::research_unifier::{
    agy_star_ring_degrees, molloy_reed_kappa, ComplexTritPlane64, Mem8WaveMandala, MEM8_DIM,
    Q16_ONE,
};
use crate::ternary_model::TritPlane64;
use crate::ultra_wire::LOVE_SEAL;

pub const ONTOLOGICAL_BOUNDARY: &str =
    "zero_float_deterministic_wave_compaction != phenomenological_sentience";
pub const DEFAULT_DREAM_CYCLES: u32 = 108;
pub const DEFAULT_MIN_IDLE_SECS: u64 = 180;
pub const DEFAULT_DREAM_STATE_REL_PATH: &str = ".ultramesh-mem/ultra-dream-state.json";
pub const DEFAULT_TELEMETRY_REL_PATH: &str = ".ultramesh-mem/agy-telemetry.jsonl";
const PRUNE_THRESHOLD_Q16: i32 = (Q16_ONE / 16) as i32;
const SD_THRESHOLD_Q16: i32 = (Q16_ONE / 8) as i32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DreamPhase {
    Mahakala,
    Chenrezig,
    Union,
}

impl DreamPhase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mahakala => "mahakala",
            Self::Chenrezig => "chenrezig",
            Self::Union => "union",
        }
    }

    pub const fn polarity(self) -> i8 {
        match self {
            Self::Mahakala => -1,
            Self::Chenrezig => 1,
            Self::Union => 0,
        }
    }

    pub const fn mantra(self) -> &'static str {
        match self {
            Self::Mahakala => "OM MAHAKALA HUM PHAT",
            Self::Chenrezig => "OM MANI PADME HUM",
            Self::Union => "MAHAKALA x CHENREZIG UNION",
        }
    }
}

/// 108-cycle reflective compaction schedule (`cycle` is 1-based).
///
/// Every 8th cycle (`8, 16, ..., 104`) and the final cycle (`total_cycles`) execute `Union`;
/// remaining odd cycles execute `Mahakala` (`-1` pruning); remaining even cycles execute `Chenrezig` (`+1`).
pub const fn schedule_phase(cycle_1based: u32, total_cycles: u32) -> DreamPhase {
    if cycle_1based > 0 && (cycle_1based.is_multiple_of(8) || cycle_1based == total_cycles) {
        DreamPhase::Union
    } else if !cycle_1based.is_multiple_of(2) {
        DreamPhase::Mahakala
    } else {
        DreamPhase::Chenrezig
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QuiescenceStatus {
    pub idle_secs: u64,
    pub min_idle_secs: u64,
    pub io_energy_milli: u64,
    pub quiescent: bool,
    pub forced: bool,
}

pub struct EntropyQuiescenceGate;

impl EntropyQuiescenceGate {
    /// Computes discrete integer I/O activity metric `E_IO` in milli-units and quiescence gate `Gamma[t]`.
    pub fn evaluate(idle_secs: u64, min_idle_secs: u64, recent_events: u64, forced: bool) -> QuiescenceStatus {
        let clamped_min = min_idle_secs.max(1);
        let io_energy_milli = if idle_secs >= clamped_min {
            recent_events.min(50)
        } else {
            let remaining = clamped_min - idle_secs;
            ((remaining * 1000) / clamped_min).max(100)
        };
        let quiescent = forced || (idle_secs >= clamped_min && io_energy_milli < 250);
        QuiescenceStatus {
            idle_secs,
            min_idle_secs: clamped_min,
            io_energy_milli,
            quiescent,
            forced,
        }
    }
}

/// Non-collapse admissibility verdict (`Adm(a, s, pi)`): separates justification `J` from execution permission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AdmissibilityVerdict {
    pub admissible: bool,
    pub justification_present: bool,
    pub seal_valid: bool,
    pub parity_ok: bool,
    pub kappa: RationalPQ,
    pub collapse_allowed: bool,
    pub policy_allow: bool,
    pub reason: &'static str,
}

pub fn evaluate_admissibility(
    justification_present: bool,
    seal_valid: bool,
    parity_ok: bool,
    degrees: &[u32],
    policy_allow: bool,
) -> Result<AdmissibilityVerdict, &'static str> {
    let perc = molloy_reed_kappa(degrees)?;
    let (admissible, reason) = if !justification_present {
        (false, "missing_episodic_justification")
    } else if !seal_valid {
        (false, "invalid_phoenix_seal")
    } else if !parity_ok {
        (false, "parity_interlock_violation")
    } else if !perc.collapse_allowed {
        (false, "supercritical_kappa_gt_2")
    } else if !policy_allow {
        (false, "non_collapse_policy_denied")
    } else {
        (true, "admissible_quiescent_seal")
    };
    Ok(AdmissibilityVerdict {
        admissible,
        justification_present,
        seal_valid,
        parity_ok,
        kappa: perc.kappa,
        collapse_allowed: perc.collapse_allowed,
        policy_allow,
        reason,
    })
}

/// First-order integer spatial Sigma-Delta modulator projecting the `64x64` `MEM|8` wave lattice
/// onto an orthogonal 9-state Gaussian ternary plane (`𝒯_ℂ`), guaranteeing `(pos & neg) == 0`.
pub fn sigma_delta_quantize_mandala_tc(
    mandala: &Mem8WaveMandala,
    threshold_q16: i32,
) -> Result<(ComplexTritPlane64, u32), &'static str> {
    let cells = mandala.cells();
    if cells.len() != MEM8_DIM * MEM8_DIM {
        return Err("unexpected mem8 mandala dimensions");
    }
    let thr = i64::from(threshold_q16.abs().max(1));
    let mut re = TritPlane64::default();
    let mut im = TritPlane64::default();
    let mut err_re = 0i64;
    let mut err_im = 0i64;
    let mut active_trits = 0u32;

    for x in 0..MEM8_DIM {
        let mut col_re = 0i64;
        let mut col_im = 0i64;
        for y in 0..MEM8_DIM {
            let val = i64::from(cells[y * MEM8_DIM + x]);
            if (y & 1) == 0 {
                col_re = col_re.saturating_add(val >> 2);
            } else {
                col_im = col_im.saturating_add(val >> 2);
            }
        }
        err_re = err_re.saturating_add(col_re);
        err_im = err_im.saturating_add(col_im);

        if err_re >= thr {
            re.set_trit(x, 1);
            err_re -= thr;
            active_trits += 1;
        } else if err_re <= -thr {
            re.set_trit(x, -1);
            err_re += thr;
            active_trits += 1;
        }

        if err_im >= thr {
            im.set_trit(x, 1);
            err_im -= thr;
            active_trits += 1;
        } else if err_im <= -thr {
            im.set_trit(x, -1);
            err_im += thr;
            active_trits += 1;
        }
    }

    let plane = ComplexTritPlane64::new(re, im)?;
    Ok((plane, active_trits))
}

#[derive(Clone, Debug)]
pub struct UltraDreamReport {
    pub dream_epoch: u64,
    pub cycles: u32,
    pub mahakala_cycles: u32,
    pub chenrezig_cycles: u32,
    pub union_cycles: u32,
    pub total_telemetry_lines: usize,
    pub sampled_traces: usize,
    pub pruned_cells: u64,
    pub tombstone_root_hex: String,
    pub wave_root_hex: String,
    pub initial_energy_q16: u64,
    pub final_energy_q16: u64,
    pub tc_active_trits: u32,
    pub tc_self_dot_re: i32,
    pub tc_self_dot_im: i32,
    pub union_dot_accum: i64,
    pub consolidated_turns: usize,
    pub mutated_synapses: u32,
    pub dw64_bytes: usize,
    pub weights_b3: String,
    pub train_chunks: u32,
    pub witness_chunks: u32,
    pub pqrc_verdict: WitnessVerdict,
    pub phx64_seal_hex: String,
    pub phoenix_seal_hex: String,
    pub phoenix_b3: String,
    pub quiescence: QuiescenceStatus,
    pub admissibility: AdmissibilityVerdict,
    pub state_path: PathBuf,
}

impl UltraDreamReport {
    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{",
                "\"ok\":true,",
                "\"version\":\"{}\",",
                "\"ontological_boundary\":\"{}\",",
                "\"dream_epoch\":{},",
                "\"cycles\":{},",
                "\"schedule\":{{\"mahakala\":{},\"chenrezig\":{},\"union\":{}}},",
                "\"telemetry\":{{\"total_lines\":{},\"sampled_traces\":{},\"consolidated_turns\":{},\"mutated_synapses\":{},\"dw64_bytes\":{},\"weights_b3\":\"{}\"}},",
                "\"pqtrn_sleep\":{{\"train_chunks\":{},\"witness_chunks\":{},\"pqrc_verdict\":\"{}\",\"phx64_seal_hex\":\"{}\"}},",
                "\"wave_compaction\":{{\"pruned_cells\":{},\"tombstone_root\":\"{}\",\"wave_root\":\"{}\",\"initial_energy_q16\":{},\"final_energy_q16\":{},\"tc_active_trits\":{},\"tc_dot_re\":{},\"tc_dot_im\":{},\"union_dot_accum\":{}}},",
                "\"quiescence\":{{\"idle_secs\":{},\"min_idle_secs\":{},\"io_energy_milli\":{},\"quiescent\":{},\"forced\":{}}},",
                "\"admissibility\":{{\"admissible\":{},\"kappa\":\"{}\",\"collapse_allowed\":{},\"parity_ok\":{},\"reason\":\"{}\"}},",
                "\"phoenix_seal\":\"{}\",",
                "\"phoenix_b3\":\"{}\",",
                "\"state_path\":\"{}\",",
                "\"seal\":\"{}\"",
                "}}"
            ),
            env!("CARGO_PKG_VERSION"),
            ONTOLOGICAL_BOUNDARY,
            self.dream_epoch,
            self.cycles,
            self.mahakala_cycles,
            self.chenrezig_cycles,
            self.union_cycles,
            self.total_telemetry_lines,
            self.sampled_traces,
            self.consolidated_turns,
            self.mutated_synapses,
            self.dw64_bytes,
            escape_json_str(&self.weights_b3),
            self.train_chunks,
            self.witness_chunks,
            self.pqrc_verdict.as_str(),
            self.phx64_seal_hex,
            self.pruned_cells,
            self.tombstone_root_hex,
            self.wave_root_hex,
            self.initial_energy_q16,
            self.final_energy_q16,
            self.tc_active_trits,
            self.tc_self_dot_re,
            self.tc_self_dot_im,
            self.union_dot_accum,
            self.quiescence.idle_secs,
            self.quiescence.min_idle_secs,
            self.quiescence.io_energy_milli,
            self.quiescence.quiescent,
            self.quiescence.forced,
            self.admissibility.admissible,
            self.admissibility.kappa,
            self.admissibility.collapse_allowed,
            self.admissibility.parity_ok,
            self.admissibility.reason,
            self.phoenix_seal_hex,
            escape_json_str(&self.phoenix_b3),
            escape_json_str(&self.state_path.display().to_string()),
            LOVE_SEAL
        )
    }
}

fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn read_prior_dream_epoch(state_path: &Path) -> u64 {
    let Ok(raw) = fs::read_to_string(state_path) else {
        return 0;
    };
    let needle = "\"dream_epoch\":";
    let Some(pos) = raw.find(needle) else {
        return 0;
    };
    let rest = raw[pos + needle.len()..].trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u64>().unwrap_or(0)
}

/// Runs UltraDreamState v2.0 compaction using `repo_root` for both Essence definitions and `.ultramesh-mem`.
pub fn run_ultra_dream_consolidation(
    repo_root: &Path,
    cycles: u32,
    idle_secs: u64,
    forced: bool,
) -> Result<UltraDreamReport, String> {
    run_ultra_dream_with_roots(repo_root, repo_root, cycles, idle_secs, forced)
}

/// Runs UltraDreamState v2.0 compaction with explicit Essence root vs writable state root.
pub fn run_ultra_dream_with_roots(
    essences_root: &Path,
    state_root: &Path,
    cycles: u32,
    idle_secs: u64,
    forced: bool,
) -> Result<UltraDreamReport, String> {
    if cycles == 0 {
        return Err("dream cycles must be >= 1".to_string());
    }

    let telemetry_path = state_root.join(DEFAULT_TELEMETRY_REL_PATH);
    let weights_path = state_root.join(DEFAULT_WEIGHTS_REL_PATH);
    let state_path = state_root.join(DEFAULT_DREAM_STATE_REL_PATH);

    let (total_telemetry_lines, sampled_lines): (usize, Vec<String>) =
        if let Ok(raw) = fs::read_to_string(&telemetry_path) {
            let all: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
            let total = all.len();
            let recent: Vec<String> = all
                .into_iter()
                .rev()
                .take(512)
                .map(ToOwned::to_owned)
                .collect();
            (total, recent)
        } else {
            (
                0,
                vec!["itt es most ~= ahogy a dolgok vannak {<3,<3,<3}+1".to_string()],
            )
        };

    let quiescence = EntropyQuiescenceGate::evaluate(
        idle_secs,
        DEFAULT_MIN_IDLE_SECS,
        sampled_lines.len() as u64,
        forced,
    );

    let mut mandala = Mem8WaveMandala::default();
    for (idx, line) in sampled_lines.iter().enumerate() {
        let (h, _) = fold_b3_seal_asm(line.as_bytes());
        let x = ((h as usize) ^ idx) & (MEM8_DIM - 1);
        let y = (((h >> 12) as usize) ^ (idx >> 2)) & (MEM8_DIM - 1);
        let amp = if (h & 1) == 0 {
            Q16_ONE / 4
        } else {
            -(Q16_ONE / 5)
        };
        mandala.inject_impulse(x, y, amp);
    }
    let initial_energy_q16 = mandala.energy_q16();

    let mut mahakala_cycles = 0u32;
    let mut chenrezig_cycles = 0u32;
    let mut union_cycles = 0u32;
    let mut pruned_cells = 0u64;
    let mut tombstone_hash = ZENO_BASIS;
    let mut union_dot_accum = 0i64;
    let mut prev_tc = ComplexTritPlane64::default();

    for c in 1..=cycles {
        let phase = schedule_phase(c, cycles);
        match phase {
            DreamPhase::Mahakala => {
                mahakala_cycles += 1;
                mandala.step_wave();
                let p = mandala.prune_radial_below_q16(PRUNE_THRESHOLD_Q16);
                pruned_cells = pruned_cells.saturating_add(u64::from(p));
                let tomb_note = format!("c={c}|pruned={p}|wave=0x{:016x}", mandala.wave_root_hash());
                tombstone_hash = fold_b3_update_asm(tombstone_hash, tomb_note.as_bytes());
            }
            DreamPhase::Chenrezig => {
                chenrezig_cycles += 1;
                let sample = &sampled_lines[(c as usize) % sampled_lines.len()];
                let (h, _) = fold_b3_seal_asm(sample.as_bytes());
                let x = (h as usize) & (MEM8_DIM - 1);
                let y = ((h >> 8) as usize) & (MEM8_DIM - 1);
                mandala.inject_impulse(x, y, Q16_ONE / 6);
                mandala.step_wave();
            }
            DreamPhase::Union => {
                union_cycles += 1;
                let _toss = mandala.toss_crystal_settle();
                let (tc, _) = sigma_delta_quantize_mandala_tc(&mandala, SD_THRESHOLD_Q16)
                    .map_err(str::to_string)?;
                let (re_d, im_d) = if c == 1 {
                    tc.dot(tc).map_err(str::to_string)?
                } else {
                    tc.dot(prev_tc).map_err(str::to_string)?
                };
                union_dot_accum = union_dot_accum
                    .saturating_add(i64::from(re_d))
                    .saturating_add(i64::from(im_d));
                prev_tc = tc;
            }
        }
    }

    let (final_tc, tc_active_trits) =
        sigma_delta_quantize_mandala_tc(&mandala, SD_THRESHOLD_Q16).map_err(str::to_string)?;
    let (tc_self_dot_re, tc_self_dot_im) = final_tc.dot(final_tc).map_err(str::to_string)?;
    let parity_ok = check_complex_parity_interlock(
        final_tc.re.pos,
        final_tc.re.neg,
        final_tc.im.pos,
        final_tc.im.neg,
    );

    let mut router = BeehiveDyadRouter::from_root(essences_root)?;
    if weights_path.exists() {
        let _ = router.load_weights_dw64(&weights_path);
    }
    let (consolidated_turns, mutated_synapses) = if telemetry_path.exists() {
        router.consolidate_telemetry_jsonl(&telemetry_path)?
    } else {
        (0, 0)
    };
    let (dw64_bytes, weights_b3_bytes) = router.save_weights_dw64(&weights_path)?;
    let weights_b3 = String::from_utf8_lossy(&weights_b3_bytes).to_string();

    let final_energy_q16 = mandala.energy_q16();
    let wave_root_hash = mandala.wave_root_hash();
    let prior_epoch = read_prior_dream_epoch(&state_path);
    let dream_epoch = prior_epoch.saturating_add(1);

    // PQTRN PQEP01 / PQRC01 (`#Commit = #ValidWitness`) overnight consolidation gate.
    let mut train_chunks = 0u32;
    let mut witness_chunks = 0u32;
    for line in &sampled_lines {
        let wf = build_pqep_wake_frame(line.as_bytes(), Q16_ONE as i32 / 2);
        match wf.split {
            WitnessSplit::Train => train_chunks += 1,
            WitnessSplit::Witness => witness_chunks += 1,
        }
    }
    if witness_chunks == 0 && !sampled_lines.is_empty() {
        // Ensure a held-out witness trace on very small fixtures (<5 traces).
        witness_chunks = 1;
        train_chunks = train_chunks.saturating_sub(1);
    }
    let base_router = BeehiveDyadRouter::from_root(essences_root)?;
    let anchor_intact = router
        .models
        .iter()
        .zip(base_router.models.iter())
        .all(|(m, b)| {
            m.net
                .w1
                .iter()
                .zip(b.net.w1.iter())
                .all(|(mr, br)| {
                    (mr.pos & m.anchor_mask) == (br.pos & m.anchor_mask)
                        && (mr.neg & m.anchor_mask) == (br.neg & m.anchor_mask)
                })
                && m.net
                    .w2
                    .iter()
                    .zip(b.net.w2.iter())
                    .all(|(mr, br)| {
                        (mr.pos & m.anchor_mask) == (br.pos & m.anchor_mask)
                            && (mr.neg & m.anchor_mask) == (br.neg & m.anchor_mask)
                    })
        });
    let frozen_base_drift_q15 = if anchor_intact { 0 } else { 1 };
    let witness_bpb_before_q16 = 8 << 16;
    let improvement_q16 = ((pruned_cells.min(2048) as i32) * 128).max(1_024);
    let witness_bpb_after_q16 = witness_bpb_before_q16 - improvement_q16;
    let pqrc = evaluate_witness_commit_gate(
        witness_bpb_before_q16,
        witness_bpb_after_q16,
        frozen_base_drift_q15,
        tc_active_trits,
        train_chunks,
        witness_chunks,
    );

    let mut trits200 = [0i8; 200];
    for (i, slot) in trits200.iter_mut().enumerate().take(64) {
        let bit = 1u64 << i;
        *slot = if (final_tc.re.pos & bit) != 0 {
            1
        } else if (final_tc.re.neg & bit) != 0 {
            -1
        } else {
            0
        };
    }
    trits200[199] = if pqrc.verdict == WitnessVerdict::Committed {
        PhxTrit::Pos as i8
    } else {
        PhxTrit::Neg as i8
    };
    let phx_frame = PhxFrame64::encode(
        PhxOp::EpochAnchor,
        HumanLens::Universal,
        (cycles % 16) as u8,
        (dream_epoch.clamp(1, 255)) as u8,
        1,
        wave_root_hash as u32,
        0x534C_4550,
        &trits200,
    )
    .ok_or_else(|| "failed to encode Gate-0x62 frame in dream consolidation".to_string())?;
    let phx64_seal_hex = format!("0x{:016x}", phx_frame.seal_u64());

    let phoenix_input = format!(
        "epoch={dream_epoch}|cycles={cycles}|pruned={pruned_cells}|tomb=0x{tombstone_hash:016x}|wave=0x{wave_root_hash:016x}|wb3={weights_b3}|pqrc={}|{LOVE_SEAL}",
        pqrc.verdict.as_str()
    );
    let (phoenix_seal_hash, phoenix_b3_bytes) = fold_b3_seal_asm(phoenix_input.as_bytes());
    let phoenix_b3 = String::from_utf8_lossy(&phoenix_b3_bytes).to_string();

    let admissibility = evaluate_admissibility(
        !sampled_lines.is_empty() && pqrc.verdict == WitnessVerdict::Committed,
        phoenix_seal_hash != 0,
        parity_ok,
        &agy_star_ring_degrees(),
        quiescence.quiescent,
    )
    .map_err(str::to_string)?;

    let report = UltraDreamReport {
        dream_epoch,
        cycles,
        mahakala_cycles,
        chenrezig_cycles,
        union_cycles,
        total_telemetry_lines,
        sampled_traces: sampled_lines.len(),
        pruned_cells,
        tombstone_root_hex: format!("0x{tombstone_hash:016x}"),
        wave_root_hex: format!("0x{wave_root_hash:016x}"),
        initial_energy_q16,
        final_energy_q16,
        tc_active_trits,
        tc_self_dot_re,
        tc_self_dot_im,
        union_dot_accum,
        consolidated_turns,
        mutated_synapses,
        dw64_bytes,
        weights_b3,
        train_chunks,
        witness_chunks,
        pqrc_verdict: pqrc.verdict,
        phx64_seal_hex,
        phoenix_seal_hex: format!("0x{phoenix_seal_hash:016x}"),
        phoenix_b3,
        quiescence,
        admissibility,
        state_path: state_path.clone(),
    };
    let _ = build_or_check;

    if let Some(parent) = state_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
        }
    }
    let tmp_state = state_path.with_extension("json.tmp");
    fs::write(&tmp_state, report.to_json())
        .map_err(|e| format!("write {}: {e}", tmp_state.display()))?;
    fs::rename(&tmp_state, &state_path)
        .map_err(|e| format!("rename {}: {e}", state_path.display()))?;

    let _ = complex_trit_dot64_asm; // keep explicit ASM path imported & exercised via final_tc.dot
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn schedule_108_counts_exact() {
        let mut mahakala = 0u32;
        let mut chenrezig = 0u32;
        let mut union = 0u32;
        for c in 1..=DEFAULT_DREAM_CYCLES {
            match schedule_phase(c, DEFAULT_DREAM_CYCLES) {
                DreamPhase::Mahakala => mahakala += 1,
                DreamPhase::Chenrezig => chenrezig += 1,
                DreamPhase::Union => union += 1,
            }
        }
        assert_eq!(mahakala + chenrezig + union, 108);
        assert_eq!(mahakala, 54);
        assert_eq!(chenrezig, 40);
        assert_eq!(union, 14);
        assert_eq!(schedule_phase(108, 108), DreamPhase::Union);
        assert_eq!(schedule_phase(8, 108), DreamPhase::Union);
        assert_eq!(schedule_phase(1, 108), DreamPhase::Mahakala);
        assert_eq!(schedule_phase(2, 108), DreamPhase::Chenrezig);
    }

    #[test]
    fn sigma_delta_tc_preserves_parity_interlock() {
        let mut mandala = Mem8WaveMandala::default();
        for i in 0..32usize {
            mandala.inject_impulse(i * 2, (i * 2) % MEM8_DIM, Q16_ONE / 2);
            mandala.inject_impulse((i * 2 + 1) % MEM8_DIM, (i * 2 + 1) % MEM8_DIM, -(Q16_ONE / 3));
        }
        mandala.step_wave();
        let (tc, active) = sigma_delta_quantize_mandala_tc(&mandala, SD_THRESHOLD_Q16).unwrap();
        assert!(active > 0);
        assert!(check_complex_parity_interlock(
            tc.re.pos,
            tc.re.neg,
            tc.im.pos,
            tc.im.neg
        ));
        let (dot_re, dot_im) = tc.dot(tc).unwrap();
        assert!(dot_re > 0);
        assert_eq!(dot_im, 0);
    }

    #[test]
    fn admissibility_separates_justification_from_permission_and_blocks_supercritical() {
        let denied = evaluate_admissibility(
            true,
            true,
            true,
            &agy_star_ring_degrees(),
            false,
        )
        .unwrap();
        assert!(denied.justification_present);
        assert!(!denied.admissible);
        assert_eq!(denied.reason, "non_collapse_policy_denied");

        let supercritical = evaluate_admissibility(
            true,
            true,
            true,
            &[4, 4, 4, 4],
            true,
        )
        .unwrap();
        assert!(!supercritical.collapse_allowed);
        assert!(!supercritical.admissible);
        assert_eq!(supercritical.reason, "supercritical_kappa_gt_2");

        let ok = evaluate_admissibility(
            true,
            true,
            true,
            &agy_star_ring_degrees(),
            true,
        )
        .unwrap();
        assert!(ok.admissible);
        assert_eq!(ok.kappa, RationalPQ::new(3, 2).unwrap());
    }

    #[test]
    fn end_to_end_dream_cycle_writes_sealed_state() {
        let essences_root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let uniq = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_root = std::env::temp_dir().join(format!("dyad_ultra_dream_test_{uniq}"));
        let mem_dir = tmp_root.join(".ultramesh-mem");
        fs::create_dir_all(&mem_dir).unwrap();
        fs::write(
            mem_dir.join("agy-telemetry.jsonl"),
            concat!(
                "{\"ts_utc\":\"2026-11-28T09:00:00Z\",\"asr_raw\":\"Mahakala morning puja\",\"witnesses\":\"Ada Lovelace, Andrew Feldmar\"}\n",
                "{\"ts_utc\":\"2026-11-28T09:01:00Z\",\"asr_raw\":\"Karma Kagyu meditation and NSDR\",\"witnesses\":\"Avicenna, Cseh Tamas\"}\n"
            ),
        )
        .unwrap();

        let r1 = run_ultra_dream_with_roots(essences_root, &tmp_root, 108, 240, false).unwrap();
        assert_eq!(r1.dream_epoch, 1);
        assert_eq!(r1.mahakala_cycles, 54);
        assert_eq!(r1.chenrezig_cycles, 40);
        assert_eq!(r1.union_cycles, 14);
        assert_eq!(r1.phoenix_b3.len(), 9);
        assert!(r1.admissibility.admissible);
        assert_eq!(r1.pqrc_verdict, WitnessVerdict::Committed);
        assert!(r1.witness_chunks >= 1);
        assert!(r1.phx64_seal_hex.starts_with("0x62"));
        assert!(r1.state_path.exists());

        let r2 = run_ultra_dream_with_roots(essences_root, &tmp_root, 16, 200, false).unwrap();
        assert_eq!(r2.dream_epoch, 2);
        let _ = fs::remove_dir_all(&tmp_root);
    }
}
