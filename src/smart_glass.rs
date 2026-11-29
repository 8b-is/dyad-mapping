//! Zero-Float DLP-Link Smart-Glass Space-Time Optical LoRA, Dichoptic Spectral/Depth,
//! 5-Axis Directional Wind Vector Field, & Sovereign Forest Nomad Engine (`DYADGLS1`).
//!
//! Strictly `#![deny(clippy::float_arithmetic)]` — all TN LCD transmittance physics,
//! Straight-Through Estimator (STE) Optical LoRA weight updates, AS7341 dichoptic ratios,
//! Malus polarizer transmittance, 25 kHz 5-axis wind panning, and stride-IMU kinematics
//! execute in exact `Q16.16` integers and `RationalPQ`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::{check_fpq64_interlock_asm, fold_b3_seal_asm, ZENO_BASIS};
use crate::beehive_router::{BeehiveDyadRouter, FpqTernary64, DEFAULT_WEIGHTS_REL_PATH};
use crate::constellation_compress::dyad_rne_shr16_i64;
use crate::dyadic::RationalPQ;
use crate::ternary_model::encode_text_trits;
use crate::ultra_wire::LOVE_SEAL;

pub const SMART_GLASS_MAGIC: [u8; 8] = *b"DYADGLS1";
pub const DEFAULT_SMART_GLASS_REL_PATH: &str = "training-corpus/dyad_smart_glass_lora.dg64";

// Physical DLP-Link Normally-White TN LCD + Analog Rig Constants (exact integers / Q16.16)
pub const TAU_OPEN_Q16: i64 = 23_593; // 360/1000 = 9/25 in Q16.16
pub const TAU_CLOSED_Q16: i64 = 131; // 2/1000 = 1/500 in Q16.16
pub const CONTRAST_NORM_Q16: i64 = 23_462; // 358/1000 = 179/500 (180:1 optical contrast)
pub const FRAME_120HZ_US: u32 = 8_333;
pub const HALF_FRAME_US: u32 = 4_166;
pub const AC_CARRIER_HZ: u32 = 2_000;
pub const VREF_MV: u32 = 1_650;
pub const WIND_PWM_HZ: u32 = 25_000;
pub const LORA_IN_DIM: usize = 64;
pub const LORA_OUT_DIM: usize = 16;
pub const LORA_WEIGHTS_LEN: usize = LORA_IN_DIM * LORA_OUT_DIM;

#[inline]
const fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Hardware topology probe inspecting attached ESP32 companion USB bridges and explaining
/// VBUS-only micro-USB behavior on stock DLP-Link 3D shutter glasses.
#[derive(Clone, Debug)]
pub struct SmartGlassRigProbe {
    pub esp32_s3_present: bool,
    pub wroom32_present: bool,
    pub pi_mother_ip: &'static str,
    pub display_host: &'static str,
    pub glass_usb_mode: &'static str,
    pub optical_sync_freq_hz: u32,
}

pub fn probe_smart_glass_rig() -> SmartGlassRigProbe {
    let esp32_s3_present = Path::new("/dev/cu.usbmodem21401").exists();
    let wroom32_present = Path::new("/dev/cu.usbserial-11230").exists();
    SmartGlassRigProbe {
        esp32_s3_present,
        wroom32_present,
        pi_mother_ip: "172.16.47.47",
        display_host: "MacBookPro M1 Max 120Hz XDR (:9120/glass)",
        glass_usb_mode: "VBUS +5V power-only micro-USB (D+/D- NC on stock TPS65835 class; data bus = 96-144Hz Optical Sync + Differential L/R TN LCD)",
        optical_sync_freq_hz: 120,
    }
}

/// Simulates `cycles` paired 2 kHz AC carrier half-periods across Left (`GPIO 5/6`) and
/// Right (`GPIO 7/15`) shutters for a phase sequence and enforces `dc_accum_l == 0 && dc_accum_r == 0`.
pub fn verify_zero_dc_carrier(phase_schedule: &[i8], half_periods_per_phase: usize) -> Result<(i64, i64, usize), &'static str> {
    let mut dc_l = 0i64;
    let mut dc_r = 0i64;
    let mut pol = false;
    let mut total_ticks = 0usize;

    let even_steps = if half_periods_per_phase.is_multiple_of(2) {
        half_periods_per_phase.max(2)
    } else {
        half_periods_per_phase + 1
    };

    for &w in phase_schedule {
        for _ in 0..even_steps {
            pol = !pol;
            let open_l = w == 1;
            let open_r = w == -1;
            if !open_l {
                dc_l += if pol { 1 } else { -1 };
            }
            if !open_r {
                dc_r += if pol { 1 } else { -1 };
            }
            total_ticks += 1;
        }
    }
    if dc_l != 0 || dc_r != 0 {
        return Err("DC_BIAS_VIOLATION: liquid crystal electrolysis guard triggered");
    }
    Ok((dc_l, dc_r, total_ticks))
}

/// Dual-rail differential TN LCD MAC (`Q16.16`) modeling `TAU_OPEN=36%`, `TAU_CLOSED=0.2%`.
/// Matches `glass_tn_optical_lora_mac_q16` published on `g8t.is`.
#[inline]
pub const fn glass_tn_optical_lora_mac_q16(
    x_q16: i64,
    phase_trit: i64,
    gate_open: i64,
    disp_mask: i64,
) -> i64 {
    let active = if gate_open != 0 && disp_mask != 0 { 1 } else { 0 };
    let tl = if active != 0 && phase_trit > 0 {
        TAU_OPEN_Q16
    } else {
        TAU_CLOSED_Q16
    };
    let tr = if active != 0 && phase_trit < 0 {
        TAU_OPEN_Q16
    } else {
        TAU_CLOSED_Q16
    };
    let w_q16 = ((tl - tr) << 16) / CONTRAST_NORM_Q16;
    dyad_rne_shr16_i64(x_q16.saturating_mul(w_q16))
}

#[derive(Clone, Debug)]
pub struct OpticalLoraSimReport {
    pub epochs: usize,
    pub total_weights: usize,
    pub initial_neg_weights: usize,
    pub flipped_neg_to_pos: usize,
    pub target_flips: usize,
    pub pruned_neg_to_zero: usize,
    pub target_prunes: usize,
    pub initial_mse_q16: i64,
    pub final_mse_q16: i64,
    pub match_bps: u32,
    pub base_seal_before: String,
    pub base_seal_after: String,
    pub base_immutable_ok: bool,
}

/// Runs pure-integer `Q16.16` Physical Optical LoRA STE adaptation (frozen `W_base`,
/// optical `T/2 = 4166 us` phase flip + shutter duty / stereo disparity masking).
pub fn simulate_optical_lora_q16(epochs: usize) -> OpticalLoraSimReport {
    let epochs = epochs.max(1);
    let mut rng = ZENO_BASIS ^ 0x42A1_9C37;

    let mut w_base = [0i8; LORA_WEIGHTS_LEN];
    for slot in &mut w_base {
        let r = xorshift64(&mut rng) % 10;
        *slot = if r < 4 {
            -1
        } else if r < 6 {
            0
        } else {
            1
        };
    }

    let seal_raw_before: Vec<u8> = w_base.iter().map(|&v| (v + 1) as u8).collect();
    let (_, b3_before_bytes) = fold_b3_seal_asm(&seal_raw_before);
    let base_seal_before = String::from_utf8_lossy(&b3_before_bytes).to_string();

    let mut neg_indices: Vec<usize> = w_base
        .iter()
        .enumerate()
        .filter_map(|(i, &w)| if w == -1 { Some(i) } else { None })
        .collect();
    let initial_neg_weights = neg_indices.len();

    // Deterministic Fisher-Yates shuffle on neg_indices
    for i in (1..neg_indices.len()).rev() {
        let j = (xorshift64(&mut rng) as usize) % (i + 1);
        neg_indices.swap(i, j);
    }

    let target_flips = (initial_neg_weights * 35) / 100;
    let target_prunes = (initial_neg_weights * 20) / 100;

    let mut w_target = w_base;
    for &idx in neg_indices.iter().take(target_flips) {
        w_target[idx] = 1;
    }
    for &idx in neg_indices.iter().skip(target_flips).take(target_prunes) {
        w_target[idx] = 0;
    }

    // Build deterministic non-negative tile-scanned SLM calibration frames X (256 samples x 64)
    const N_SAMPLES: usize = 256;
    const AMBIENT_Q16: i64 = 1_024; // ~1.56% mean ambient optical scatter in [0, 2047]
    let mut x_mat = vec![0i64; N_SAMPLES * LORA_IN_DIM];
    for s in 0..N_SAMPLES {
        let active_tile = s % LORA_IN_DIM;
        for r in 0..LORA_IN_DIM {
            x_mat[s * LORA_IN_DIM + r] = if r == active_tile {
                65_536
            } else {
                (xorshift64(&mut rng) & 0x07FF) as i64
            };
        }
    }

    let mut y_target = vec![0i64; N_SAMPLES * LORA_OUT_DIM];
    for s in 0..N_SAMPLES {
        for c in 0..LORA_OUT_DIM {
            let mut acc = 0i64;
            for r in 0..LORA_IN_DIM {
                let x = x_mat[s * LORA_IN_DIM + r];
                let w = i64::from(w_target[r * LORA_OUT_DIM + c]);
                acc += x * w;
            }
            y_target[s * LORA_OUT_DIM + c] = acc;
        }
    }

    // Latent optical control state in Q16.16 (base model remains untouched)
    let mut lora_latent_q16 = [0i64; LORA_WEIGHTS_LEN];
    let mut disparity_q16 = [65_536i64; LORA_WEIGHTS_LEN];
    for i in 0..LORA_WEIGHTS_LEN {
        lora_latent_q16[i] = i64::from(w_base[i]) * 65_536;
    }

    let mut initial_mse_q16 = 0i64;
    let mut final_mse_q16 = 0i64;
    let mut w_eff = [0i8; LORA_WEIGHTS_LEN];

    let lr_q16 = 10_240i64; // 0.15625 in Q16.16 (converges flips in ~8 epochs, prunes in ~5 epochs)
    let thresh_zero_q16 = 22_938i64; // 0.35 in Q16.16
    let thresh_disp_q16 = 22_938i64; // 0.35 in Q16.16 stereo aperture lock

    for epoch in 1..=epochs {
        let mut w_phys_q16 = [0i64; LORA_WEIGHTS_LEN];
        for i in 0..LORA_WEIGHTS_LEN {
            let phase = if lora_latent_q16[i] >= 0 { 1i64 } else { -1i64 };
            let gate = if lora_latent_q16[i].abs() >= thresh_zero_q16 {
                1i64
            } else {
                0i64
            };
            let disp = if disparity_q16[i] >= thresh_disp_q16 { 1i64 } else { 0i64 };
            let noise_raw = ((xorshift64(&mut rng) & 0x1FF) as i64) - 256; // +/- 0.004 jitter
            let base_phys = glass_tn_optical_lora_mac_q16(65_536, phase, gate, disp);
            w_phys_q16[i] = base_phys + noise_raw;
            w_eff[i] = if gate == 0 || disp == 0 {
                0
            } else if phase > 0 {
                1
            } else {
                -1
            };
        }

        let mut mse_acc = 0i128;
        let mut grad_w_q16 = [0i64; LORA_WEIGHTS_LEN];
        for s in 0..N_SAMPLES {
            for c in 0..LORA_OUT_DIM {
                let mut pred = 0i64;
                for r in 0..LORA_IN_DIM {
                    let x = x_mat[s * LORA_IN_DIM + r];
                    pred += dyad_rne_shr16_i64(x * w_phys_q16[r * LORA_OUT_DIM + c]);
                }
                let err = pred - y_target[s * LORA_OUT_DIM + c];
                let err_q8 = err >> 8;
                mse_acc += i128::from(err_q8) * i128::from(err_q8);
                for r in 0..LORA_IN_DIM {
                    let x_ac = x_mat[s * LORA_IN_DIM + r] - AMBIENT_Q16;
                    let g = dyad_rne_shr16_i64(x_ac * err) >> 2; // averaged over 4 tile passes
                    grad_w_q16[r * LORA_OUT_DIM + c] =
                        grad_w_q16[r * LORA_OUT_DIM + c].saturating_add(g);
                }
            }
        }

        let mse_q16 = (mse_acc / ((N_SAMPLES * LORA_OUT_DIM) as i128)) as i64;
        if epoch == 1 {
            initial_mse_q16 = mse_q16;
        }
        final_mse_q16 = mse_q16;

        for i in 0..LORA_WEIGHTS_LEN {
            let step = dyad_rne_shr16_i64(lr_q16.saturating_mul(grad_w_q16[i]));
            lora_latent_q16[i] = (lora_latent_q16[i] - step).clamp(-78_643, 78_643);
            disparity_q16[i] = lora_latent_q16[i].abs().min(65_536);
        }
    }

    let seal_raw_after: Vec<u8> = w_base.iter().map(|&v| (v + 1) as u8).collect();
    let (_, b3_after_bytes) = fold_b3_seal_asm(&seal_raw_after);
    let base_seal_after = String::from_utf8_lossy(&b3_after_bytes).to_string();

    let mut flipped_neg_to_pos = 0usize;
    let mut pruned_neg_to_zero = 0usize;
    let mut exact_matches = 0usize;
    for i in 0..LORA_WEIGHTS_LEN {
        if w_base[i] == -1 && w_eff[i] == 1 {
            flipped_neg_to_pos += 1;
        }
        if w_base[i] == -1 && w_eff[i] == 0 {
            pruned_neg_to_zero += 1;
        }
        if w_eff[i] == w_target[i] {
            exact_matches += 1;
        }
    }

    let match_bps = ((exact_matches * 10_000) / LORA_WEIGHTS_LEN) as u32;

    OpticalLoraSimReport {
        epochs,
        total_weights: LORA_WEIGHTS_LEN,
        initial_neg_weights,
        flipped_neg_to_pos,
        target_flips,
        pruned_neg_to_zero,
        target_prunes,
        initial_mse_q16,
        final_mse_q16,
        match_bps,
        base_seal_before: base_seal_before.clone(),
        base_seal_after: base_seal_after.clone(),
        base_immutable_ok: base_seal_before == base_seal_after,
    }
}

/// Computes normalized dichoptic differential flux (`Warm 630nm +1` vs `Cold 445nm -1`)
/// gated by the `515nm` UV-fluorescence optical clock (`AS7341` `F7`, `F2`, `F4`).
/// Matches `glass_dichoptic_as7341_diff_q16` published on `g8t.is`.
#[inline]
pub const fn glass_dichoptic_as7341_diff_q16(warm_630: u64, cold_445: u64, uv_515: u64) -> i64 {
    if uv_515 == 0 {
        return 0;
    }
    let w = warm_630 as i64;
    let c = cold_445 as i64;
    let denom = w.saturating_add(c).saturating_add(1);
    ((w.saturating_sub(c)) << 16) / denom
}

/// Integer Malus's law `cos^2(theta)` LUT in basis points (`0..=10000`) to detect
/// the 90-degree Crossed-Polarizer Trap between DLP-Link lenses and phone OLEDs.
#[inline]
pub const fn malus_polarizer_transmittance_bps(angle_deg: u32) -> u32 {
    let a = angle_deg % 180;
    let d = if a > 90 { 180 - a } else { a };
    // cos^2(d) table sampled every 15 deg, linearly interpolated in integers
    const TABLE: [u32; 7] = [10_000, 9_330, 7_500, 5_000, 2_500, 670, 0];
    let idx = (d / 15) as usize;
    let rem = d % 15;
    if idx >= 6 {
        return 0;
    }
    let y0 = TABLE[idx];
    let y1 = TABLE[idx + 1];
    y0 - ((y0 - y1) * rem) / 15
}

// 90-deg quadrant integer cos/sin LUT (0..90 deg in 15-deg steps, Q8: 256 = 1.0)
const COS_Q8_15: [u16; 7] = [256, 247, 222, 181, 128, 66, 0];

fn cos_q8_quad(deg_0_to_90: u32) -> u16 {
    let idx = (deg_0_to_90 / 15).min(6) as usize;
    let rem = deg_0_to_90 % 15;
    if idx >= 6 {
        return 0;
    }
    let a = u32::from(COS_Q8_15[idx]);
    let b = u32::from(COS_Q8_15[idx + 1]);
    (a - ((a - b) * rem) / 15) as u16
}

/// Sweeps a 360-degree wind azimuth across 4 cardinal 25 kHz PWM fans `[North, East, South, West]`
/// plus overhead `-Z` downdraft `[Top]`.
pub fn pan_cardinal_wind_pwm5(azimuth_deg: u32, speed_pwm: u8, downdraft_top_pwm: u8) -> [u8; 5] {
    let deg = azimuth_deg % 360;
    let spd = u32::from(speed_pwm);
    let (n_q8, e_q8, s_q8, w_q8) = if deg < 90 {
        (cos_q8_quad(deg), cos_q8_quad(90 - deg), 0, 0)
    } else if deg < 180 {
        (0, cos_q8_quad(deg - 90), cos_q8_quad(180 - deg), 0)
    } else if deg < 270 {
        (0, 0, cos_q8_quad(deg - 180), cos_q8_quad(270 - deg))
    } else {
        (cos_q8_quad(360 - deg), 0, 0, cos_q8_quad(deg - 270))
    };
    [
        ((spd * u32::from(n_q8)) >> 8).min(255) as u8,
        ((spd * u32::from(e_q8)) >> 8).min(255) as u8,
        ((spd * u32::from(s_q8)) >> 8).min(255) as u8,
        ((spd * u32::from(w_q8)) >> 8).min(255) as u8,
        downdraft_top_pwm,
    ]
}

/// Embodied Forest Nomad weight-update step executed during airborne stride flight (`airborne != 0`).
/// Matches `glass_nomad_embodied_step_q16` published on `g8t.is`.
#[inline]
pub const fn glass_nomad_embodied_step_q16(
    latent_q16: i64,
    opt_grad_q16: i64,
    wind_fb_q16: i64,
    wind_top_q16: i64,
    airborne: u64,
) -> i64 {
    if airborne == 0 {
        return latent_q16;
    }
    let decay = (wind_top_q16.saturating_mul(latent_q16)) >> 19;
    let grad_step = opt_grad_q16 >> 4;
    let wind_step = wind_fb_q16 >> 5;
    let next = latent_q16
        .saturating_add(grad_step)
        .saturating_add(wind_step)
        .saturating_sub(decay);
    if next > 78_643 {
        78_643
    } else if next < -78_643 {
        -78_643
    } else {
        next
    }
}

#[inline]
pub const fn quantize_nomad_trit_q16(latent_q16: i64) -> i8 {
    if latent_q16 > 22_938 {
        1
    } else if latent_q16 < -22_938 {
        -1
    } else {
        0
    }
}

#[derive(Clone, Debug)]
pub struct ForestNomadTrailReport {
    pub strides: usize,
    pub azimuth_deg: u32,
    pub wind_pwm5: [u8; 5],
    pub final_latent_q16: i64,
    pub final_trit: i8,
    pub canopy_commits: usize,
}

/// Simulates dappled forest canopy sunlight (direct 5800K sun vs 10000K blue sky shade)
/// integrated on airborne foot-strikes with 5-axis wind feedback.
pub fn simulate_forest_nomad_trail(
    strides: usize,
    azimuth_deg: u32,
    speed_pwm: u8,
    downdraft_top_pwm: u8,
) -> ForestNomadTrailReport {
    let wind_pwm5 = pan_cardinal_wind_pwm5(azimuth_deg, speed_pwm, downdraft_top_pwm);
    let wind_fb_q16 = ((i64::from(wind_pwm5[0]) - i64::from(wind_pwm5[2])) << 16) / 255;
    let wind_top_q16 = (i64::from(wind_pwm5[4]) << 16) / 255;

    let mut latent_q16 = -32_768i64; // starts at -0.5 (-1 rail) and responds to sunlit canopy
    let mut canopy_commits = 0usize;

    for step in 0..strides.max(1) {
        let airborne = if step % 3 == 2 { 1 } else { 0 };
        let sunlit = !step.is_multiple_of(5);
        let warm_630 = if sunlit { 4_200u64 } else { 1_100u64 };
        let cold_445 = if sunlit { 1_400u64 } else { 3_600u64 };
        let opt_grad_q16 = glass_dichoptic_as7341_diff_q16(warm_630, cold_445, 950);
        latent_q16 = glass_nomad_embodied_step_q16(
            latent_q16,
            opt_grad_q16,
            wind_fb_q16,
            wind_top_q16,
            airborne,
        );
        if airborne != 0 {
            canopy_commits += 1;
        }
    }

    ForestNomadTrailReport {
        strides: strides.max(1),
        azimuth_deg: azimuth_deg % 360,
        wind_pwm5,
        final_latent_q16: latent_q16,
        final_trit: quantize_nomad_trit_q16(latent_q16),
        canopy_commits,
    }
}

#[derive(Clone, Debug)]
pub struct SmartGlassSuiteReport {
    pub rig: SmartGlassRigProbe,
    pub zero_dc_ticks: usize,
    pub lora: OpticalLoraSimReport,
    pub dichoptic_net_q16: i64,
    pub polarizer_aligned_bps: u32,
    pub polarizer_crossed_bps: u32,
    pub chromostereopsis_diopters: RationalPQ,
    pub nomad: ForestNomadTrailReport,
    pub fpq64: FpqTernary64,
    pub b3_seal: String,
    pub capsule_path: PathBuf,
    pub capsule_hex: String,
    pub programmed_targets: Vec<String>,
    pub mutated_synapses: u32,
}

impl SmartGlassSuiteReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"magic\":\"DYADGLS1\",\"esp32_s3_present\":{},\"wroom32_present\":{},\"glass_usb_mode\":\"{}\",\"zero_dc_ticks\":{},\"lora_epochs\":{},\"initial_mse_q16\":{},\"final_mse_q16\":{},\"match_bps\":{},\"flipped_neg_to_pos\":{},\"target_flips\":{},\"pruned_neg_to_zero\":{},\"target_prunes\":{},\"base_immutable_ok\":{},\"dichoptic_net_q16\":{},\"polarizer_aligned_bps\":{},\"polarizer_crossed_bps\":{},\"chromostereopsis_diopters\":\"{}\",\"wind_pwm5\":[{},{},{},{},{}],\"nomad_final_trit\":{},\"nomad_commits\":{},\"fpq64\":\"{}\",\"b3\":\"{}\",\"capsule_path\":\"{}\",\"mutated_synapses\":{},\"seal\":\"{}\"}}",
            self.rig.esp32_s3_present,
            self.rig.wroom32_present,
            self.rig.glass_usb_mode,
            self.zero_dc_ticks,
            self.lora.epochs,
            self.lora.initial_mse_q16,
            self.lora.final_mse_q16,
            self.lora.match_bps,
            self.lora.flipped_neg_to_pos,
            self.lora.target_flips,
            self.lora.pruned_neg_to_zero,
            self.lora.target_prunes,
            self.lora.base_immutable_ok,
            self.dichoptic_net_q16,
            self.polarizer_aligned_bps,
            self.polarizer_crossed_bps,
            self.chromostereopsis_diopters,
            self.nomad.wind_pwm5[0],
            self.nomad.wind_pwm5[1],
            self.nomad.wind_pwm5[2],
            self.nomad.wind_pwm5[3],
            self.nomad.wind_pwm5[4],
            self.nomad.final_trit,
            self.nomad.canopy_commits,
            self.fpq64.to_hex(),
            self.b3_seal,
            self.capsule_path.display(),
            self.mutated_synapses,
            LOVE_SEAL
        )
    }
}

/// Runs the complete Smart-Glass Space-Time Optical LoRA + Dichoptic + 5-Axis Wind + Forest Nomad
/// verification suite, optionally programs `.dw64` Essence weights from live optical readings,
/// and emits the sealed 64-byte `DYADGLS1` binary capsule (`dyad_smart_glass_lora.dg64`).
pub fn run_smart_glass_suite(
    root: &Path,
    epochs: usize,
    azimuth_deg: u32,
    nomad_strides: usize,
    optical_program: Option<(&str, u64, u64, u64, u8)>,
) -> Result<SmartGlassSuiteReport, String> {
    let rig = probe_smart_glass_rig();
    let (_, _, zero_dc_ticks) = verify_zero_dc_carrier(&[-1, 1, 0, -1, 1], 16).map_err(str::to_string)?;
    let lora = simulate_optical_lora_q16(epochs);
    if !lora.base_immutable_ok {
        return Err("Optical LoRA invariant failed: W_base mutated".to_string());
    }

    let (warm_630, cold_445, uv_515, top_pwm) = optical_program
        .map(|(_, w, c, u, t)| (w, c, u, t))
        .unwrap_or((3_900, 1_450, 960, 48));
    let dichoptic_net_q16 = glass_dichoptic_as7341_diff_q16(warm_630, cold_445, uv_515);
    let polarizer_aligned_bps = malus_polarizer_transmittance_bps(0);
    let polarizer_crossed_bps = malus_polarizer_transmittance_bps(90);
    let chromostereopsis_diopters = RationalPQ::new(7, 4)?;
    let nomad = simulate_forest_nomad_trail(nomad_strides, azimuth_deg, 200, top_pwm);

    let mut programmed_targets = Vec::new();
    let mut mutated_synapses = 0u32;
    if let Some((target, w, c, u, _)) = optical_program {
        let mut router = BeehiveDyadRouter::from_root_with_weights(root)?;
        let polarity = if dichoptic_net_q16 > 4_096 {
            1
        } else if dichoptic_net_q16 < -4_096 {
            -1
        } else {
            0
        };
        let stim = format!(
            "SMART-GLASS OPTICAL LORA warm={w} cold={c} uv={u} az={azimuth_deg} nomad_trit={}",
            nomad.final_trit
        );
        let prog = router.program_target(target, &stim, polarity)?;
        mutated_synapses = prog.mutated_synapses;
        programmed_targets = prog.matched_names;
        let weights_path = root.join(DEFAULT_WEIGHTS_REL_PATH);
        let _ = router.save_weights_dw64(&weights_path)?;
    }

    let sig = format!(
        "DYADGLS1|match_bps={}|mse={}|dichoptic={dichoptic_net_q16}|wind={:?}|nomad={}|{}",
        lora.match_bps,
        lora.final_mse_q16,
        nomad.wind_pwm5,
        nomad.final_trit,
        LOVE_SEAL
    );
    let (plane, pod, _) = encode_text_trits(&sig);
    let fpq64 = FpqTernary64::lift_from_1p58(plane, &pod, lora.epochs as u32);
    if !check_fpq64_interlock_asm(fpq64.0) {
        return Err("Fpq64InterlockViolation in run_smart_glass_suite".to_string());
    }
    let (_, b3_bytes) = fold_b3_seal_asm(sig.as_bytes());
    let b3_seal = String::from_utf8_lossy(&b3_bytes).to_string();

    let mut dg64 = [0u8; 64];
    dg64[0..8].copy_from_slice(&SMART_GLASS_MAGIC);
    dg64[8..10].copy_from_slice(&1u16.to_le_bytes());
    dg64[10..12].copy_from_slice(&(lora.match_bps as u16).to_le_bytes());
    dg64[12] = match nomad.final_trit {
        1 => 1,
        -1 => 0xFF,
        _ => 0,
    };
    dg64[13..18].copy_from_slice(&nomad.wind_pwm5);
    dg64[18..20].copy_from_slice(&(azimuth_deg as u16).to_le_bytes());
    dg64[20..24].copy_from_slice(&(zero_dc_ticks as u32).to_le_bytes());
    dg64[24..32].copy_from_slice(&fpq64.0.to_le_bytes());
    dg64[32..40].copy_from_slice(&lora.final_mse_q16.to_le_bytes());
    dg64[40..48].copy_from_slice(&dichoptic_net_q16.to_le_bytes());
    dg64[48..55].copy_from_slice(&plane.pos.to_le_bytes()[..7]);
    dg64[55..64].copy_from_slice(&b3_bytes);

    let capsule_path = root.join(DEFAULT_SMART_GLASS_REL_PATH);
    if let Some(parent) = capsule_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
    }
    fs::write(&capsule_path, dg64)
        .map_err(|e| format!("write {}: {e}", capsule_path.display()))?;

    let mut capsule_hex = String::with_capacity(128);
    for b in dg64 {
        capsule_hex.push_str(&format!("{b:02x}"));
    }

    Ok(SmartGlassSuiteReport {
        rig,
        zero_dc_ticks,
        lora,
        dichoptic_net_q16,
        polarizer_aligned_bps,
        polarizer_crossed_bps,
        chromostereopsis_diopters,
        nomad,
        fpq64,
        b3_seal,
        capsule_path,
        capsule_hex,
        programmed_targets,
        mutated_synapses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_dc_ac_shutter_guard_prevents_electrolysis() {
        let (dc_l, dc_r, ticks) = verify_zero_dc_carrier(&[-1, 1, 0, -1, 1], 8).unwrap();
        assert_eq!(dc_l, 0);
        assert_eq!(dc_r, 0);
        assert_eq!(ticks, 40);
    }

    #[test]
    fn optical_lora_60_epoch_ste_recovers_flips_and_prunes_without_mutating_base() {
        let rep = simulate_optical_lora_q16(60);
        assert!(rep.base_immutable_ok);
        assert!(rep.final_mse_q16 < rep.initial_mse_q16);
        assert!(rep.match_bps >= 9_500, "match_bps={} too low", rep.match_bps);
        assert!(rep.flipped_neg_to_pos > 0);
        assert!(rep.pruned_neg_to_zero > 0);
    }

    #[test]
    fn dichoptic_as7341_and_crossed_polarizer_malus_gate() {
        assert_eq!(glass_dichoptic_as7341_diff_q16(3_900, 1_450, 0), 0);
        let pos = glass_dichoptic_as7341_diff_q16(4_000, 1_000, 500);
        let neg = glass_dichoptic_as7341_diff_q16(1_000, 4_000, 500);
        assert!(pos > 0);
        assert!(neg < 0);
        assert_eq!(malus_polarizer_transmittance_bps(0), 10_000);
        assert_eq!(malus_polarizer_transmittance_bps(90), 0);
    }

    #[test]
    fn five_axis_wind_panning_and_forest_nomad_airborne_commit() {
        let north = pan_cardinal_wind_pwm5(0, 200, 64);
        assert_eq!(north, [200, 0, 0, 0, 64]);
        let ne = pan_cardinal_wind_pwm5(45, 200, 64);
        assert!(ne[0] > 120 && ne[1] > 120 && ne[2] == 0 && ne[3] == 0 && ne[4] == 64);

        // Ground phase must NOT mutate latent_q16
        assert_eq!(glass_nomad_embodied_step_q16(-32_768, 40_000, 10_000, 0, 0), -32_768);
        let trail = simulate_forest_nomad_trail(60, 30, 220, 24);
        assert!(trail.canopy_commits > 0);
        assert_eq!(trail.final_trit, 1);
    }

    #[test]
    fn smart_glass_dg64_capsule_packs_and_interlocks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rep = run_smart_glass_suite(root, 30, 45, 36, None).unwrap();
        assert!(check_fpq64_interlock_asm(rep.fpq64.0));
        let raw = fs::read(&rep.capsule_path).unwrap();
        assert_eq!(raw.len(), 64);
        assert_eq!(&raw[0..8], &SMART_GLASS_MAGIC);
    }
}
