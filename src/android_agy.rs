//! Android-only (`aarch64-linux-android` / `arm64-v8a`) native `AGY` (*agy* = brain) core.
//! Zero-float Rust + ARM64 ASM/NEON graph HUD engine, `kokoro-tiny` male voice presets,
//! `liquid-rust` Opus telemetry + DPO dogfood packer, and `extern "C"` NDK/NativeActivity ABI.

use crate::asm_aarch64::{
    check_parity_interlock, complex_trit_dot64_asm, contract64_trit_i16_neon, fold_b3_seal_asm,
    read_cntvct, trit_dot64_asm,
};
use crate::research_unifier::{
    agy_star_ring_degrees, molloy_reed_kappa, simulate_ultra_humus_cycle, M8AFrame,
    Mem8WaveMandala, M8A_FRAME_BYTES, MEM8_DIM, Q16_ONE,
};
use crate::ternary_model::{encode_text_trits, TritPlane64};
use crate::ultra_wire::{pack_beehive_envelope, LOVE_SEAL};

pub const ANDROID_TARGET_ABI: &str = "aarch64-linux-android";
pub const AGY_ABI_VERSION: u32 = 0x0008_0000;
pub const SAMPLE_RATE_HZ: u32 = 24_000;
pub const OPUS_FRAME_MS: u32 = 20;
pub const OPUS_FRAME_SAMPLES: u32 = 480;
/// Cold-Fusion / M1 Qwen anti-verbosity ceiling for structured reasoning traces.
pub const MAX_THINK_BUDGET_TOKENS: u16 = 1024;

// 12-hour unit circle in millipixels (exact integer lattice, zero floats).
const COS12_MILLI: [i32; 12] = [1000, 866, 500, 0, -500, -866, -1000, -866, -500, 0, 500, 866];
const SIN12_MILLI: [i32; 12] = [0, 500, 866, 1000, 866, 500, 0, -500, -866, -1000, -866, -500];

/// Curated male TTS voices for `8b-is/kokoro-tiny` (`v0.2.0`) on Android `AGY`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MaleVoicePreset {
    #[default]
    AmMichael,
    AmAdam,
    BmGeorge,
    BmLewis,
}

impl MaleVoicePreset {
    pub const ALL: [MaleVoicePreset; 4] = [
        Self::AmMichael,
        Self::AmAdam,
        Self::BmGeorge,
        Self::BmLewis,
    ];

    pub const fn as_id(self) -> &'static str {
        match self {
            Self::AmMichael => "am_michael",
            Self::AmAdam => "am_adam",
            Self::BmGeorge => "bm_george",
            Self::BmLewis => "bm_lewis",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim() {
            "am_michael" => Some(Self::AmMichael),
            "am_adam" => Some(Self::AmAdam),
            "bm_george" => Some(Self::BmGeorge),
            "bm_lewis" => Some(Self::BmLewis),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgyNodeRing {
    CenterAgy,
    OuterFanOut,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgySwarmNode {
    pub id: &'static str,
    pub role: &'static str,
    pub plane: TritPlane64,
    pub ring: AgyNodeRing,
    pub clock_slot: usize,
    pub x_milli: i32,
    pub y_milli: i32,
    pub energy_milli: u16,
    pub trit_state: i8,
}

#[derive(Clone, Debug)]
pub struct AgyStepReport {
    pub step_count: u64,
    pub cntvct_ticks: u64,
    pub center_resonance: i32,
    pub outer_resonance: i32,
    pub mempalace_recalls: u32,
    pub envelope: String,
}

/// Deterministic 12-node live brain graph for Android `NativeActivity` + Vulkan/`wgpu` HUD.
#[derive(Clone, Debug)]
pub struct AgySwarmGraph {
    pub voice: MaleVoicePreset,
    pub step_count: u64,
    pub last_cntvct_ticks: u64,
    pub mempalace_recalls: u32,
    pub nodes: Vec<AgySwarmNode>,
}

impl AgySwarmGraph {
    pub fn new(voice: MaleVoicePreset) -> Self {
        let specs: [(&'static str, &'static str, AgyNodeRing, usize, u16); 12] = [
            ("AGY_TURN", "active android voice turn", AgyNodeRing::CenterAgy, 0, 720),
            ("HERMES_9119", "hermes v0.23.4 daemon", AgyNodeRing::CenterAgy, 3, 680),
            ("RIVA_UNIT_A", "cold reasoner 3/4", AgyNodeRing::CenterAgy, 6, 700),
            ("RIVA_UNIT_B", "hot explorer 1/4", AgyNodeRing::CenterAgy, 9, 690),
            ("MEMPALACE_56708", "1.56M drawers + KG + RFC003", AgyNodeRing::OuterFanOut, 1, 740),
            ("EIGHTB_AGY_FANOUT", "lan dag scheduler", AgyNodeRing::OuterFanOut, 2, 620),
            ("ULTRAWIRE_ASM_9120", "rust+arm64-asm+fasm :9120", AgyNodeRing::OuterFanOut, 4, 710),
            ("KOKORO_TINY_TTS", "male 24khz tts engine", AgyNodeRing::OuterFanOut, 5, 660),
            ("LIQUID_RUST_ASR", "lfm2.5-audio opus mic", AgyNodeRing::OuterFanOut, 7, 650),
            ("NANOKVM_NODE_01", "lan nanokvm arm64 wave", AgyNodeRing::OuterFanOut, 8, 590),
            ("PI_WITNESS_02", "pi3 witness listener", AgyNodeRing::OuterFanOut, 10, 560),
            ("DOGFOOD_SINK", "mlx-quant + dpo jsonl sink", AgyNodeRing::OuterFanOut, 11, 640),
        ];

        let nodes = specs
            .into_iter()
            .map(|(id, role, ring, clock_slot, energy_milli)| {
                let r = match ring {
                    AgyNodeRing::CenterAgy => 350,
                    AgyNodeRing::OuterFanOut => 820,
                };
                let (plane, _, _) = encode_text_trits(id);
                AgySwarmNode {
                    id,
                    role,
                    plane,
                    ring,
                    clock_slot,
                    x_milli: (r * COS12_MILLI[clock_slot]) / 1000,
                    y_milli: (r * SIN12_MILLI[clock_slot]) / 1000,
                    energy_milli,
                    trit_state: 0,
                }
            })
            .collect();

        Self {
            voice,
            step_count: 0,
            last_cntvct_ticks: 0,
            mempalace_recalls: 0,
            nodes,
        }
    }

    pub fn step(&mut self, stimulus: &str) -> AgyStepReport {
        let t0 = read_cntvct();
        let (stim_plane, stim_pod, _) = encode_text_trits(stimulus);
        let mut center_res = 0i32;
        let mut outer_res = 0i32;

        for node in &mut self.nodes {
            let dot = trit_dot64_asm(
                stim_plane.pos,
                stim_plane.neg,
                node.plane.pos,
                node.plane.neg,
            );
            let contract = contract64_trit_i16_neon(node.plane.pos, node.plane.neg, &stim_pod.0);

            node.trit_state = if dot > 1 {
                1
            } else if dot < -1 {
                -1
            } else {
                0
            };

            let base_r = match node.ring {
                AgyNodeRing::CenterAgy => {
                    center_res += dot;
                    350
                }
                AgyNodeRing::OuterFanOut => {
                    outer_res += dot;
                    if node.id == "MEMPALACE_56708" && node.trit_state != 0 {
                        self.mempalace_recalls += 1;
                    }
                    820
                }
            };

            let r = base_r + (dot * 12).clamp(-80, 80);
            node.x_milli = (r * COS12_MILLI[node.clock_slot]) / 1000;
            node.y_milli = (r * SIN12_MILLI[node.clock_slot]) / 1000;
            node.energy_milli = ((contract.unsigned_abs() % 500) + 450).min(1000) as u16;
        }

        let t1 = read_cntvct();
        self.last_cntvct_ticks = t1.saturating_sub(t0);
        self.step_count += 1;

        let payload = format!(
            "target={ANDROID_TARGET_ABI}|step={}|voice={}|center_res={center_res}|outer_res={outer_res}|recalls={}|ticks={}|seal={LOVE_SEAL}",
            self.step_count,
            self.voice.as_id(),
            self.mempalace_recalls,
            self.last_cntvct_ticks
        );
        let envelope = pack_beehive_envelope("agy_graph", &payload);

        AgyStepReport {
            step_count: self.step_count,
            cntvct_ticks: self.last_cntvct_ticks,
            center_resonance: center_res,
            outer_resonance: outer_res,
            mempalace_recalls: self.mempalace_recalls,
            envelope,
        }
    }
}

fn escape_json_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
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

/// Zero-float Android environmental dogfood + DPO correction sample for fine-tuning.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DogfoodTelemetrySample {
    pub session_seq: u64,
    pub voice: MaleVoicePreset,
    pub opus_frames_20ms: u32,
    pub asr_raw: String,
    pub asr_corrected: Option<String>,
    pub wifakerf_hash: u64,
    pub ambient_db: i32,
    pub motion_class: String,
    pub battery_permille: u16,
    pub thermal_mk: u32,
    pub mempalace_recalls: u32,
    pub outcome_trit: i8,
}

impl DogfoodTelemetrySample {
    pub fn is_dpo_pair(&self) -> bool {
        self.asr_corrected
            .as_deref()
            .is_some_and(|c| !c.is_empty() && c != self.asr_raw)
    }

    pub fn to_jsonl_line(&self) -> String {
        let corrected_json = match &self.asr_corrected {
            Some(c) if !c.is_empty() => format!("\"{}\"", escape_json_str(c)),
            _ => "null".to_string(),
        };
        let dpo = self.is_dpo_pair();
        format!(
            "{{\"target\":\"{ANDROID_TARGET_ABI}\",\"seal\":\"{LOVE_SEAL}\",\"seq\":{},\"voice\":\"{}\",\"sample_rate_hz\":{SAMPLE_RATE_HZ},\"opus_frames_20ms\":{},\"asr_raw\":\"{}\",\"asr_corrected\":{corrected_json},\"dpo_pair\":{dpo},\"orpo_pair\":{dpo},\"think_budget_tokens\":{MAX_THINK_BUDGET_TOKENS},\"wifakerf\":\"0x{:016X}\",\"ambient_db\":{},\"motion\":\"{}\",\"battery_permille\":{},\"thermal_mk\":{},\"mempalace_recalls\":{},\"outcome_trit\":{}}}",
            self.session_seq,
            self.voice.as_id(),
            self.opus_frames_20ms,
            escape_json_str(&self.asr_raw),
            self.wifakerf_hash,
            self.ambient_db,
            escape_json_str(&self.motion_class),
            self.battery_permille,
            self.thermal_mk,
            self.mempalace_recalls,
            self.outcome_trit.clamp(-1, 1)
        )
    }

    pub fn to_sealed_envelope(&self) -> String {
        pack_beehive_envelope("dogfood", &self.to_jsonl_line())
    }
}

/// Android `NativeActivity` / NDK C-ABI version export.
#[no_mangle]
pub extern "C" fn agy_android_abi_version() -> u32 {
    AGY_ABI_VERSION
}

/// Android `NativeActivity` / NDK C-ABI balanced-ternary ARM64 dot product with hardware parity interlock.
/// Returns `i32::MIN` if either ternary plane violates `(pos & neg) == 0`.
#[no_mangle]
pub extern "C" fn agy_android_trit_dot64(ap: u64, an: u64, bp: u64, bn: u64) -> i32 {
    if !check_parity_interlock(ap, an) || !check_parity_interlock(bp, bn) {
        return i32::MIN;
    }
    trit_dot64_asm(ap, an, bp, bn)
}

/// Android `NativeActivity` / NDK C-ABI real part of complex `𝒯_ℂ` ternary dot product (`spherepopfold`).
/// Returns `i32::MIN` on any `ParityInterlockViolation`.
#[no_mangle]
pub extern "C" fn agy_android_complex_trit_dot64_re(
    arp: u64,
    arn: u64,
    aip: u64,
    ain: u64,
    brp: u64,
    brn: u64,
    bip: u64,
    bin: u64,
) -> i32 {
    complex_trit_dot64_asm(arp, arn, aip, ain, brp, brn, bip, bin)
        .map(|(re, _)| re)
        .unwrap_or(i32::MIN)
}

/// Android `NativeActivity` / NDK C-ABI `{<3,<3,<3}+1` 64-bit hash + 9-trit seal writer.
///
/// # Safety
/// If `len > 0`, `ptr` must be valid for reads of `len` bytes. If `out9` is non-null, it must be
/// valid for writes of `9` bytes.
#[no_mangle]
pub unsafe extern "C" fn agy_android_b3_seal(ptr: *const u8, len: usize, out9: *mut u8) -> u64 {
    let bytes: &[u8] = if ptr.is_null() || len == 0 {
        &[]
    } else {
        // SAFETY: caller contract guarantees `[ptr, ptr + len)` is readable.
        unsafe { core::slice::from_raw_parts(ptr, len) }
    };
    let (hash, trits) = fold_b3_seal_asm(bytes);
    if !out9.is_null() {
        // SAFETY: caller contract guarantees `out9` has 9 writable bytes when non-null.
        unsafe {
            core::ptr::copy_nonoverlapping(trits.as_ptr(), out9, 9);
        }
    }
    hash
}

/// Android `NativeActivity` / NDK C-ABI builder for a 64-byte `.m8a` binary MEMNET capsule.
///
/// # Safety
/// If `out64` is non-null, it must point to 64 writable bytes.
#[no_mangle]
pub unsafe extern "C" fn agy_android_pack_m8a(epoch: u64, out64: *mut u8) -> u64 {
    let Ok(perc) = molloy_reed_kappa(&agy_star_ring_degrees()) else {
        return 0;
    };
    let mut mandala = Mem8WaveMandala::default();
    mandala.inject_impulse(32, 32, Q16_ONE * 8);
    let _ = mandala.toss_crystal_settle();
    let Ok(humus) = simulate_ultra_humus_cycle(365) else {
        return 0;
    };
    let frame = M8AFrame::from_synthesis(epoch, &perc, &mandala, &humus);
    let raw = frame.encode();
    if !out64.is_null() {
        // SAFETY: caller contract guarantees `out64` has `64` writable bytes when non-null.
        unsafe {
            core::ptr::copy_nonoverlapping(raw.as_ptr(), out64, M8A_FRAME_BYTES);
        }
    }
    frame.seal_hash
}

/// Android `NativeActivity` / NDK C-ABI verifier for a 64-byte `.m8a` binary MEMNET capsule.
/// Returns `1` if sealed & `collapse_allowed`, `0` if sealed & supercritical-refused, `-1` if invalid.
///
/// # Safety
/// `in64` must be null or point to 64 readable bytes.
#[no_mangle]
pub unsafe extern "C" fn agy_android_verify_m8a(in64: *const u8) -> i32 {
    if in64.is_null() {
        return -1;
    }
    let mut raw = [0u8; M8A_FRAME_BYTES];
    // SAFETY: caller contract guarantees `in64` has `64` readable bytes when non-null.
    unsafe {
        core::ptr::copy_nonoverlapping(in64, raw.as_mut_ptr(), M8A_FRAME_BYTES);
    }
    match M8AFrame::decode_and_verify(&raw) {
        Ok(frame) => i32::from(frame.collapse_allowed()),
        Err(_) => -1,
    }
}

/// Pure-Rust zero-float bitmap glyph (`5×7`, 5 bytes/cols LSB=top row) for live `ANativeWindow` HUD.
fn glyph_5x7(ch: char) -> [u8; 5] {
    let norm = match ch {
        'á' | 'Á' => 'A',
        'é' | 'É' => 'E',
        'í' | 'Í' => 'I',
        'ó' | 'Ó' | 'ö' | 'Ö' | 'ő' | 'Ő' => 'O',
        'ú' | 'Ú' | 'ü' | 'Ü' | 'ű' | 'Ű' => 'U',
        other => other.to_ascii_uppercase(),
    };
    match norm {
        'A' => [0x7E, 0x09, 0x09, 0x09, 0x7E],
        'B' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        'C' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        'D' => [0x7F, 0x41, 0x41, 0x22, 0x1C],
        'E' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        'F' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        'G' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        'H' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        'I' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        'J' => [0x20, 0x40, 0x41, 0x3F, 0x01],
        'K' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        'L' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        'N' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        'O' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        'P' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        'Q' => [0x3E, 0x41, 0x51, 0x21, 0x5E],
        'R' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        'S' => [0x46, 0x49, 0x49, 0x49, 0x31],
        'T' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        'U' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        'V' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
        'W' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        'X' => [0x63, 0x14, 0x08, 0x14, 0x63],
        'Y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        'Z' => [0x61, 0x51, 0x49, 0x45, 0x43],
        '0' => [0x3E, 0x51, 0x49, 0x45, 0x3E],
        '1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        '2' => [0x42, 0x61, 0x51, 0x49, 0x46],
        '3' => [0x21, 0x41, 0x45, 0x4B, 0x31],
        '4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        '5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        '6' => [0x3C, 0x4A, 0x49, 0x49, 0x30],
        '7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        '8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        '9' => [0x06, 0x49, 0x49, 0x29, 0x1E],
        '+' => [0x08, 0x08, 0x3E, 0x08, 0x08],
        '-' => [0x08, 0x08, 0x08, 0x08, 0x08],
        '_' => [0x40, 0x40, 0x40, 0x40, 0x40],
        ':' => [0x00, 0x36, 0x36, 0x00, 0x00],
        '/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        '<' => [0x08, 0x14, 0x22, 0x41, 0x00],
        '>' => [0x00, 0x41, 0x22, 0x14, 0x08],
        '=' => [0x14, 0x14, 0x14, 0x14, 0x14],
        '?' => [0x02, 0x01, 0x51, 0x09, 0x06],
        '!' => [0x00, 0x00, 0x5F, 0x00, 0x00],
        '(' => [0x00, 0x1C, 0x22, 0x41, 0x00],
        ')' => [0x00, 0x41, 0x22, 0x1C, 0x00],
        '[' => [0x00, 0x7F, 0x41, 0x41, 0x00],
        ']' => [0x00, 0x41, 0x41, 0x7F, 0x00],
        '{' => [0x08, 0x36, 0x41, 0x00, 0x00],
        '}' => [0x00, 0x00, 0x41, 0x36, 0x08],
        '~' => [0x04, 0x02, 0x04, 0x08, 0x04],
        ',' => [0x00, 0x50, 0x30, 0x00, 0x00],
        '.' => [0x00, 0x60, 0x60, 0x00, 0x00],
        '\'' => [0x00, 0x05, 0x03, 0x00, 0x00],
        '"' => [0x00, 0x07, 0x00, 0x07, 0x00],
        '&' => [0x36, 0x49, 0x55, 0x22, 0x50],
        '*' => [0x14, 0x08, 0x3E, 0x08, 0x14],
        '|' => [0x00, 0x00, 0x7F, 0x00, 0x00],
        _ => [0x00; 5],
    }
}

struct FrameBuf<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
    stride: usize,
}

impl<'a> FrameBuf<'a> {
    #[inline]
    fn put_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 {
            let ux = x as usize;
            let uy = y as usize;
            if ux < self.width && uy < self.height {
                let idx = uy * self.stride + ux;
                if idx < self.pixels.len() {
                    self.pixels[idx] = color;
                }
            }
        }
    }

    fn fill_rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, color: u32) {
        let min_x = x0.max(0).min(self.width as i32) as usize;
        let min_y = y0.max(0).min(self.height as i32) as usize;
        let max_x = (x0 + w).max(0).min(self.width as i32) as usize;
        let max_y = (y0 + h).max(0).min(self.height as i32) as usize;
        if min_x >= max_x || min_y >= max_y {
            return;
        }
        for py in min_y..max_y {
            let row_start = py * self.stride + min_x;
            let row_end = py * self.stride + max_x;
            if row_end <= self.pixels.len() {
                self.pixels[row_start..row_end].fill(color);
            }
        }
    }

    fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: u32) {
        let r2 = r * r;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r2 {
                    self.put_pixel(cx + dx, cy + dy, color);
                }
            }
        }
    }

    fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, thickness: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if thickness <= 1 {
                self.put_pixel(x0, y0, color);
            } else {
                self.fill_rect(x0 - thickness / 2, y0 - thickness / 2, thickness, thickness, color);
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn draw_text_5x7(&mut self, x: i32, y: i32, scale: i32, color: u32, text: &str) {
        let mut cursor_x = x;
        let step = 6 * scale.max(1);
        for ch in text.chars() {
            let cols = glyph_5x7(ch);
            for (col_idx, &col_bits) in cols.iter().enumerate() {
                for row_idx in 0..7i32 {
                    if ((col_bits >> row_idx) & 1) != 0 {
                        self.fill_rect(
                            cursor_x + (col_idx as i32) * scale,
                            y + row_idx * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
            cursor_x += step;
        }
    }
}

/// Live `GAIA-3` HUD metadata overlay displayed alongside the `mem8` mandala on Android.
#[derive(Clone, Debug)]
pub struct HudSessionView<'a> {
    pub mode: &'a str,
    pub wire_tag: &'a str,
    pub session_id: &'a str,
    pub fpq64_hex: &'a str,
    pub line_in: &'a str,
    pub line_out: &'a str,
    pub draft_prompt: &'a str,
    pub audio_seq: u64,
    pub mic_state: &'a str,
}

impl Default for HudSessionView<'static> {
    fn default() -> Self {
        Self {
            mode: "GAIA-3",
            wire_tag: "LOCAL",
            session_id: "session-016",
            fpq64_hex: "0x5555510000030002",
            line_in: "ITT ES MOST AHOGY A DOLGOK VANNAK",
            line_out: "THREE LITTLE BIRDS ONE LOVE {<3,<3,<3}+1",
            draft_prompt: "",
            audio_seq: 0,
            mic_state: "MIC:IDLE",
        }
    }
}

fn truncate_chars(raw: &str, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        raw.to_string()
    } else if max_chars <= 3 {
        raw.chars().take(max_chars).collect()
    } else {
        let mut s: String = raw.chars().take(max_chars - 2).collect();
        s.push_str("..");
        s
    }
}

/// Renders the live `v0.6.0` `GAIA-3` HUD: live session dialogue card, `mem8` `64×64` mandala,
/// 12-node lattice, prompt box, and `[ASK] [MIC] [HEAR] [VOICE]` interactive buttons (zero floats).
#[allow(clippy::too_many_arguments)]
pub fn render_agy_gaia_hud_rgba(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    stride: usize,
    graph: &AgySwarmGraph,
    mandala: &Mem8WaveMandala,
    epoch: u64,
    touch_count: u64,
    uplink_ok: bool,
    view: &HudSessionView<'_>,
) {
    if width == 0 || height == 0 || stride < width {
        return;
    }
    const BG: u32 = 0xFF14_0B07;
    const CARD_BG: u32 = 0xFF21_1610;
    const BTN_BG: u32 = 0xFF2C_1D15;
    const CYAN_EDGE: u32 = 0xFF9C_7220;
    const GREEN_TRIT: u32 = 0xFF5E_E822;
    const GOLD_ZERO: u32 = 0xFF28_C8F5;
    const PAPRIKA_NEG: u32 = 0xFF3A_44F0;
    const TEXT_MAIN: u32 = 0xFFF8_F4F0;
    const TEXT_CYAN: u32 = 0xFFFF_E444;

    let mut fb = FrameBuf {
        pixels,
        width,
        height,
        stride,
    };
    fb.fill_rect(0, 0, width as i32, height as i32, BG);

    let min_dim = width.min(height) as i32;
    let cx = (width as i32) / 2;
    let cy = ((height as i32) * 51) / 100;

    // 1. Centered 64x64 mem8 wave mandala scaled cleanly between top card and bottom deck.
    let mandala_span = ((min_dim * 56) / 100).max(48);
    let cell_px = (mandala_span / (MEM8_DIM as i32)).max(1);
    let grid_px = cell_px * (MEM8_DIM as i32);
    let grid_x0 = cx - grid_px / 2;
    let grid_y0 = cy - grid_px / 2;
    let cells = mandala.cells();
    for gy in 0..MEM8_DIM {
        for gx in 0..MEM8_DIM {
            let v = cells[gy * MEM8_DIM + gx];
            let mag = (v.unsigned_abs() >> 11).min(255);
            if mag > 3 {
                let r = if v >= 0 { (mag / 3).min(255) } else { mag };
                let g = ((mag * 3) / 4).min(255);
                let b = if v >= 0 { mag } else { (mag / 2).min(255) };
                let col = 0xFF00_0000 | (b << 16) | (g << 8) | r;
                fb.fill_rect(
                    grid_x0 + (gx as i32) * cell_px,
                    grid_y0 + (gy as i32) * cell_px,
                    cell_px,
                    cell_px,
                    col,
                );
            }
        }
    }

    // 2. Steiner edges + 12 swarm nodes.
    let graph_radius = ((min_dim * 31) / 100).max(24);
    let mut coords = [(cx, cy); 12];
    for (idx, node) in graph.nodes.iter().take(12).enumerate() {
        let px = cx + (node.x_milli * graph_radius) / 1000;
        let py = cy + (node.y_milli * graph_radius) / 1000;
        coords[idx] = (px, py);
    }

    let edge_thick = (min_dim / 280).max(2);
    for &(u, v) in &[
        (0, 1),
        (0, 2),
        (0, 3),
        (1, 2),
        (2, 3),
        (3, 1),
        (0, 4),
        (0, 5),
        (1, 6),
        (1, 7),
        (2, 8),
        (2, 9),
        (3, 10),
        (3, 11),
    ] {
        fb.draw_line(
            coords[u].0,
            coords[u].1,
            coords[v].0,
            coords[v].1,
            edge_thick,
            CYAN_EDGE,
        );
    }

    let center_r = (min_dim / 38).max(7);
    let outer_r = (min_dim / 52).max(5);
    for (idx, node) in graph.nodes.iter().take(12).enumerate() {
        let color = match node.trit_state {
            1 => GREEN_TRIT,
            -1 => PAPRIKA_NEG,
            _ => GOLD_ZERO,
        };
        let rad = match node.ring {
            AgyNodeRing::CenterAgy => center_r,
            AgyNodeRing::OuterFanOut => outer_r,
        };
        fb.fill_circle(coords[idx].0, coords[idx].1, rad + 2, BG);
        fb.fill_circle(coords[idx].0, coords[idx].1, rad, color);
    }

    // 3. Header + Live Session Card at top.
    let pad_x = ((width as i32) / 18).max(8);
    let inner_w = (width as i32 - 2 * pad_x).max(64);
    let title_scale = (inner_w / (30 * 6)).max(1);
    let body_scale = (inner_w / (38 * 6)).max(1);
    let small_scale = (inner_w / (46 * 6)).max(1);
    let max_chars = ((inner_w - 16) / (6 * small_scale)).max(12) as usize;

    let top_y = ((height as i32) / 28).max(8);
    let hdr_line = format!("AGY V0.8.0 {} W:63 {{<3,<3,<3}}+1", view.mode);
    fb.draw_text_5x7(pad_x, top_y, title_scale, TEXT_CYAN, &hdr_line);

    let wire_line = format!(
        "EP:{epoch} WIRE:{} VOICE:{}",
        if uplink_ok { view.wire_tag } else { "LOCAL" },
        graph.voice.as_id()
    );
    let sub_y = top_y + 9 * title_scale;
    fb.draw_text_5x7(
        pad_x,
        sub_y,
        small_scale,
        if uplink_ok { GREEN_TRIT } else { GOLD_ZERO },
        &truncate_chars(&wire_line, max_chars),
    );

    let card_y0 = sub_y + 9 * small_scale + 6;
    let card_line_h = 9 * small_scale;
    let card_h = card_line_h * 3 + 12;
    fb.fill_rect(pad_x, card_y0, inner_w, card_h, CARD_BG);
    fb.fill_rect(pad_x, card_y0, inner_w, 2, CYAN_EDGE);
    fb.fill_rect(pad_x, card_y0 + card_h - 2, inner_w, 2, CYAN_EDGE);

    let ses_hdr = truncate_chars(&format!("{} FPQ:{}", view.session_id, view.fpq64_hex), max_chars - 2);
    let in_txt = truncate_chars(&format!("IN :{}", view.line_in), max_chars - 2);
    let out_txt = truncate_chars(&format!("OUT:{}", view.line_out), max_chars - 2);
    fb.draw_text_5x7(pad_x + 8, card_y0 + 6, small_scale, TEXT_CYAN, &ses_hdr);
    fb.draw_text_5x7(pad_x + 8, card_y0 + 6 + card_line_h, small_scale, TEXT_MAIN, &in_txt);
    fb.draw_text_5x7(
        pad_x + 8,
        card_y0 + 6 + card_line_h * 2,
        small_scale,
        GREEN_TRIT,
        &out_txt,
    );

    // 4. Bottom Interactive Prompt Draft + 4-Button Deck ([ASK] [MIC] [HEAR] [VOICE]) + Footer.
    let draft_y = ((height as i32) * 74) / 100;
    let draft_h = 9 * small_scale + 10;
    fb.fill_rect(pad_x, draft_y, inner_w, draft_h, CARD_BG);
    fb.fill_rect(pad_x, draft_y, inner_w, 2, CYAN_EDGE);
    let draft_display = if view.draft_prompt.is_empty() {
        "> TAP HERE TYPE OR PRESS ASK_".to_string()
    } else {
        format!("> {}_", view.draft_prompt)
    };
    fb.draw_text_5x7(
        pad_x + 8,
        draft_y + 5,
        small_scale,
        TEXT_MAIN,
        &truncate_chars(&draft_display, max_chars - 2),
    );

    let btn_y = draft_y + draft_h + 8;
    let btn_h = (((height as i32) * 7) / 100).max(9 * small_scale + 10);
    let btn_gap = 6;
    let btn_w = (inner_w - 3 * btn_gap) / 4;
    let labels = ["ASK", "MIC", "HEAR", "VOICE"];
    for (idx, lbl) in labels.iter().enumerate() {
        let bx = pad_x + (idx as i32) * (btn_w + btn_gap);
        let accent = match idx {
            0 => GREEN_TRIT,
            1 => PAPRIKA_NEG,
            2 => TEXT_CYAN,
            _ => GOLD_ZERO,
        };
        fb.fill_rect(bx, btn_y, btn_w, btn_h, BTN_BG);
        fb.fill_rect(bx, btn_y, btn_w, 2, accent);
        fb.fill_rect(bx, btn_y + btn_h - 2, btn_w, 2, accent);
        let lbl_w = (lbl.len() as i32) * 6 * body_scale.min(small_scale + 1);
        let lbl_scale = body_scale.min(small_scale + 1);
        let lx = bx + ((btn_w - lbl_w) / 2).max(2);
        let ly = btn_y + ((btn_h - 7 * lbl_scale) / 2).max(2);
        fb.draw_text_5x7(lx, ly, lbl_scale, TEXT_MAIN, lbl);
    }

    let foot_y = btn_y + btn_h + 8;
    let foot_line = format!(
        "KAPPA:3/2 T:{touch_count} AUD:{} {}",
        view.audio_seq, view.mic_state
    );
    fb.draw_text_5x7(
        pad_x,
        foot_y,
        small_scale,
        TEXT_MAIN,
        &truncate_chars(&foot_line, max_chars),
    );
}

/// Renders the live `mem8` `64×64` wave mandala, 12-node `AGY` swarm lattice, and `{<3,<3,<3}+1`
/// wire banners into an integer RGBA8888 (`0xAABBGGRR`) framebuffer with zero floating point.
#[allow(clippy::too_many_arguments)]
pub fn render_agy_hud_rgba(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    stride: usize,
    graph: &AgySwarmGraph,
    mandala: &Mem8WaveMandala,
    epoch: u64,
    touch_count: u64,
    uplink_ok: bool,
) {
    let view = HudSessionView {
        wire_tag: if uplink_ok { "LIVE" } else { "LOCAL" },
        ..HudSessionView::default()
    };
    render_agy_gaia_hud_rgba(
        pixels,
        width,
        height,
        stride,
        graph,
        mandala,
        epoch,
        touch_count,
        uplink_ok,
        &view,
    );
}

#[cfg(target_os = "android")]
mod android_native {
    use core::ffi::c_void;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use super::{
        render_agy_gaia_hud_rgba, AgySwarmGraph, DogfoodTelemetrySample, HudSessionView,
        MaleVoicePreset, ANDROID_TARGET_ABI,
    };
    use crate::beehive_router::BeehiveDyadRouter;
    use crate::research_unifier::{
        agy_star_ring_degrees, molloy_reed_kappa, simulate_ultra_humus_cycle, M8AFrame,
        Mem8WaveMandala, MEM8_DIM, Q16_ONE,
    };
    use crate::ultra_wire::extract_json_scalar;

    #[repr(C)]
    struct ANativeWindow {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct ALooper {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct AInputQueue {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct AInputEvent {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct AAudioStreamBuilder {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct AAudioStream {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct ANativeWindowBuffer {
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        bits: *mut u32,
        reserved: [u32; 6],
    }

    #[repr(C)]
    struct ANativeActivity {
        callbacks: *mut ANativeActivityCallbacks,
        vm: *mut c_void,
        env: *mut c_void,
        clazz: *mut c_void,
        internal_data_path: *const u8,
        external_data_path: *const u8,
        sdk_version: i32,
        instance: *mut c_void,
        asset_manager: *mut c_void,
        obb_path: *const u8,
    }

    #[repr(C)]
    struct ANativeActivityCallbacks {
        on_start: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
        on_resume: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
        on_save_instance_state:
            Option<unsafe extern "C" fn(*mut ANativeActivity, *mut usize) -> *mut c_void>,
        on_pause: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
        on_stop: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
        on_destroy: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
        on_window_focus_changed: Option<unsafe extern "C" fn(*mut ANativeActivity, i32)>,
        on_native_window_created:
            Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
        on_native_window_resized:
            Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
        on_native_window_redraw_needed:
            Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
        on_native_window_destroyed:
            Option<unsafe extern "C" fn(*mut ANativeActivity, *mut ANativeWindow)>,
        on_input_queue_created: Option<unsafe extern "C" fn(*mut ANativeActivity, *mut AInputQueue)>,
        on_input_queue_destroyed:
            Option<unsafe extern "C" fn(*mut ANativeActivity, *mut AInputQueue)>,
        on_content_rect_changed: Option<unsafe extern "C" fn(*mut ANativeActivity, *const c_void)>,
        on_configuration_changed: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
        on_low_memory: Option<unsafe extern "C" fn(*mut ANativeActivity)>,
    }

    #[link(name = "android")]
    extern "C" {
        fn ANativeWindow_acquire(window: *mut ANativeWindow);
        fn ANativeWindow_release(window: *mut ANativeWindow);
        fn ANativeWindow_setBuffersGeometry(
            window: *mut ANativeWindow,
            width: i32,
            height: i32,
            format: i32,
        ) -> i32;
        fn ANativeWindow_lock(
            window: *mut ANativeWindow,
            out_buffer: *mut ANativeWindowBuffer,
            in_out_dirty_bounds: *mut c_void,
        ) -> i32;
        fn ANativeWindow_unlockAndPost(window: *mut ANativeWindow) -> i32;
        fn ANativeActivity_showSoftInput(activity: *mut ANativeActivity, flags: u32);

        fn ALooper_forThread() -> *mut ALooper;
        fn ALooper_prepare(opts: i32) -> *mut ALooper;
        fn AInputQueue_attachLooper(
            queue: *mut AInputQueue,
            looper: *mut ALooper,
            ident: i32,
            callback: Option<unsafe extern "C" fn(i32, i32, *mut c_void) -> i32>,
            data: *mut c_void,
        );
        fn AInputQueue_detachLooper(queue: *mut AInputQueue);
        fn AInputQueue_getEvent(queue: *mut AInputQueue, out_event: *mut *mut AInputEvent) -> i32;
        fn AInputQueue_preDispatchEvent(queue: *mut AInputQueue, event: *mut AInputEvent) -> i32;
        fn AInputQueue_finishEvent(
            queue: *mut AInputQueue,
            event: *mut AInputEvent,
            handled: i32,
        );
        fn AInputEvent_getType(event: *const AInputEvent) -> i32;
        fn AKeyEvent_getAction(key_event: *const AInputEvent) -> i32;
        fn AKeyEvent_getKeyCode(key_event: *const AInputEvent) -> i32;
        fn AMotionEvent_getAction(motion_event: *const AInputEvent) -> i32;
        fn AMotionEvent_getX(motion_event: *const AInputEvent, pointer_index: usize) -> f32;
        fn AMotionEvent_getY(motion_event: *const AInputEvent, pointer_index: usize) -> f32;
    }

    #[link(name = "aaudio")]
    extern "C" {
        fn AAudio_createStreamBuilder(builder: *mut *mut AAudioStreamBuilder) -> i32;
        fn AAudioStreamBuilder_setDirection(builder: *mut AAudioStreamBuilder, direction: i32);
        fn AAudioStreamBuilder_setSampleRate(builder: *mut AAudioStreamBuilder, sample_rate: i32);
        fn AAudioStreamBuilder_setChannelCount(builder: *mut AAudioStreamBuilder, channel_count: i32);
        fn AAudioStreamBuilder_setFormat(builder: *mut AAudioStreamBuilder, format: i32);
        fn AAudioStreamBuilder_setPerformanceMode(builder: *mut AAudioStreamBuilder, mode: i32);
        fn AAudioStreamBuilder_setUsage(builder: *mut AAudioStreamBuilder, usage: i32);
        fn AAudioStreamBuilder_setContentType(builder: *mut AAudioStreamBuilder, content_type: i32);
        fn AAudioStreamBuilder_setInputPreset(builder: *mut AAudioStreamBuilder, input_preset: i32);
        fn AAudioStreamBuilder_openStream(
            builder: *mut AAudioStreamBuilder,
            stream: *mut *mut AAudioStream,
        ) -> i32;
        fn AAudioStreamBuilder_delete(builder: *mut AAudioStreamBuilder) -> i32;
        fn AAudioStream_getSampleRate(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_getChannelCount(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_getFormat(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_requestStart(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_requestStop(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_close(stream: *mut AAudioStream) -> i32;
        fn AAudioStream_write(
            stream: *mut AAudioStream,
            buffer: *const c_void,
            num_frames: i32,
            timeout_nanoseconds: i64,
        ) -> i32;
        fn AAudioStream_read(
            stream: *mut AAudioStream,
            buffer: *mut c_void,
            num_frames: i32,
            timeout_nanoseconds: i64,
        ) -> i32;
    }

    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(prio: i32, tag: *const u8, text: *const u8) -> i32;
    }

    fn log_info(msg: &str) {
        let tag = b"AGY_NATIVE\0";
        let mut txt = Vec::with_capacity(msg.len() + 1);
        txt.extend_from_slice(msg.as_bytes());
        txt.push(0);
        // SAFETY: `tag` and `txt` are nul-terminated valid byte strings.
        unsafe {
            let _ = __android_log_write(4 /* ANDROID_LOG_INFO */, tag.as_ptr(), txt.as_ptr());
        }
    }

    /// Converts a finite non-negative pixel coordinate `f32` into `i32` using pure IEEE-754 integer bitops.
    #[inline]
    fn f32_coord_to_i32(raw: f32) -> i32 {
        let bits = raw.to_bits();
        if (bits & 0x8000_0000) != 0 {
            return 0;
        }
        let exp_raw = ((bits >> 23) & 0xFF) as i32;
        if exp_raw < 127 {
            return 0;
        }
        let exp = exp_raw - 127;
        if exp > 14 {
            return 16_384;
        }
        let mant = (bits & 0x007F_FFFF) | 0x0080_0000;
        let shift = 23 - exp;
        (mant >> shift) as i32
    }

    fn active_voice() -> MaleVoicePreset {
        let idx = (ACTIVE_VOICE_IDX.load(Ordering::Relaxed) as usize) % MaleVoicePreset::ALL.len();
        MaleVoicePreset::ALL[idx]
    }

    const ENDPOINTS: [([u8; 4], u16, &str); 2] = [
        ([127, 0, 0, 1], 9120, "USB"),
        ([172, 16, 47, 126], 9120, "WIFI"),
    ];

    const CURATED_PROMPTS: [&str; 4] = [
        "ITT ES MOST AHOGY A DOLGOK VANNAK",
        "MI A HELYZET AL-BIRUNI GAIA-3",
        "THREE LITTLE BIRDS ONE LOVE",
        "BLUE ES BELLA KEMPING",
    ];

    struct SharedHudState {
        wire_tag: String,
        session_id: String,
        fpq64_hex: String,
        line_in: String,
        line_out: String,
        draft_prompt: String,
        mic_state: String,
        server_audio_seq: u64,
        pending_play_pcm: Vec<i16>,
        pending_play_rate_hz: i32,
        pending_mic_upload: Vec<u8>,
        pending_prompt: Option<String>,
    }

    impl SharedHudState {
        fn new() -> Self {
            Self {
                wire_tag: "LOCAL".to_string(),
                session_id: "session-016".to_string(),
                fpq64_hex: "0x5555510000030002".to_string(),
                line_in: "ITT ES MOST AHOGY A DOLGOK VANNAK".to_string(),
                line_out: "THREE LITTLE BIRDS ONE LOVE {<3,<3,<3}+1".to_string(),
                draft_prompt: String::new(),
                mic_state: "MIC:IDLE".to_string(),
                server_audio_seq: 0,
                pending_play_pcm: Vec::new(),
                pending_play_rate_hz: 24_000,
                pending_mic_upload: Vec::new(),
                pending_prompt: None,
            }
        }
    }

    struct WindowSession {
        stop: Arc<AtomicBool>,
        render_thread: Option<JoinHandle<()>>,
        _uplink_thread: Option<JoinHandle<()>>,
        _audio_thread: Option<JoinHandle<()>>,
    }

    impl WindowSession {
        fn shutdown(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            // Join ONLY the fast local render thread on the UI thread; never block UI on network/audio I/O.
            if let Some(h) = self.render_thread.take() {
                let _ = h.join();
            }
            self._uplink_thread = None;
            self._audio_thread = None;
        }
    }

    static SESSION: Mutex<Option<WindowSession>> = Mutex::new(None);
    static HUD_STATE: Mutex<Option<SharedHudState>> = Mutex::new(None);
    static EPOCH_COUNTER: AtomicU64 = AtomicU64::new(0);
    static TOUCH_COUNTER: AtomicU64 = AtomicU64::new(0);
    static LAST_TOUCH_XY: AtomicU64 = AtomicU64::new(0);
    static ACTIVE_VOICE_IDX: AtomicU64 = AtomicU64::new(0);
    static LAST_GOOD_EP: AtomicUsize = AtomicUsize::new(0);
    static CURATED_IDX: AtomicU64 = AtomicU64::new(0);
    static ACTIVITY_PTR: AtomicUsize = AtomicUsize::new(0);
    static LAST_WIN_W: AtomicI32 = AtomicI32::new(1440);
    static LAST_WIN_H: AtomicI32 = AtomicI32::new(3120);
    static PENDING_PROMPT_SEND: AtomicBool = AtomicBool::new(false);
    static PENDING_MIC_CAPTURE: AtomicBool = AtomicBool::new(false);
    static PENDING_AUDIO_REPLAY: AtomicBool = AtomicBool::new(false);

    fn with_hud_state<F, R>(f: F) -> Option<R>
    where
        F: FnOnce(&mut SharedHudState) -> R,
    {
        if let Ok(mut guard) = HUD_STATE.lock() {
            let st = guard.get_or_insert_with(SharedHudState::new);
            return Some(f(st));
        }
        None
    }

    fn connect_best_endpoint() -> Option<(TcpStream, &'static str, String)> {
        let first = LAST_GOOD_EP.load(Ordering::Relaxed) % ENDPOINTS.len();
        for offset in 0..ENDPOINTS.len() {
            let idx = (first + offset) % ENDPOINTS.len();
            let (ip, port, tag) = ENDPOINTS[idx];
            let addr = SocketAddr::from((ip, port));
            if let Ok(stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(3_500)));
                let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
                LAST_GOOD_EP.store(idx, Ordering::Relaxed);
                return Some((stream, tag, format!("{}.{}.{}.{}:{port}", ip[0], ip[1], ip[2], ip[3])));
            }
        }
        None
    }

    fn split_http_body(raw: &[u8]) -> Option<(&str, &[u8])> {
        let sep = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
        let hdr = core::str::from_utf8(&raw[..sep]).ok()?;
        Some((hdr, &raw[sep + 4..]))
    }

    fn decode_http_body(hdr: &str, raw_body: &[u8]) -> Vec<u8> {
        if !hdr.to_ascii_lowercase().contains("transfer-encoding: chunked") {
            return raw_body.to_vec();
        }
        let mut out = Vec::with_capacity(raw_body.len());
        let mut pos = 0usize;
        while pos < raw_body.len() {
            let Some(rel_crlf) = raw_body[pos..].windows(2).position(|w| w == b"\r\n") else {
                break;
            };
            let size_str = core::str::from_utf8(&raw_body[pos..pos + rel_crlf])
                .unwrap_or("")
                .split(';')
                .next()
                .unwrap_or("")
                .trim();
            let Ok(chunk_len) = usize::from_str_radix(size_str, 16) else {
                break;
            };
            pos += rel_crlf + 2;
            if chunk_len == 0 {
                break;
            }
            let avail = chunk_len.min(raw_body.len().saturating_sub(pos));
            out.extend_from_slice(&raw_body[pos..pos + avail]);
            pos += avail;
            if raw_body.get(pos..pos + 2) == Some(b"\r\n") {
                pos += 2;
            }
        }
        out
    }

    fn parse_header_i32(hdr: &str, key_lower: &str) -> Option<i32> {
        for line in hdr.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().to_ascii_lowercase() == key_lower {
                    if let Ok(parsed) = v.trim().parse::<i32>() {
                        return Some(parsed);
                    }
                }
            }
        }
        None
    }

    fn http_get_raw(path: &str, max_bytes: usize) -> Option<(&'static str, String, Vec<u8>)> {
        let (mut stream, tag, host) = connect_best_endpoint()?;
        let req = format!("GET {path} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        stream.write_all(req.as_bytes()).ok()?;
        let mut raw = Vec::with_capacity(4096);
        let mut chunk = [0u8; 4096];
        while raw.len() < max_bytes {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let keep = n.min(max_bytes - raw.len());
                    raw.extend_from_slice(&chunk[..keep]);
                }
                Err(_) => break,
            }
        }
        let (hdr, body) = split_http_body(&raw)?;
        let decoded = decode_http_body(hdr, body);
        Some((tag, hdr.to_string(), decoded))
    }

    fn http_post_raw_with_timeout(
        path: &str,
        content_type: &str,
        body: &[u8],
        max_bytes: usize,
        read_timeout_ms: u64,
    ) -> Option<(&'static str, String, Vec<u8>)> {
        let (mut stream, tag, host) = connect_best_endpoint()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(read_timeout_ms)));
        let header = format!(
            "POST {path} HTTP/1.0\r\nHost: {host}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).ok()?;
        stream.write_all(body).ok()?;
        let mut raw = Vec::with_capacity(2048);
        let mut chunk = [0u8; 2048];
        while raw.len() < max_bytes {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let keep = n.min(max_bytes - raw.len());
                    raw.extend_from_slice(&chunk[..keep]);
                }
                Err(_) => break,
            }
        }
        let (hdr, resp_body) = split_http_body(&raw)?;
        let decoded = decode_http_body(hdr, resp_body);
        Some((tag, hdr.to_string(), decoded))
    }

    fn http_post_raw(
        path: &str,
        content_type: &str,
        body: &[u8],
        max_bytes: usize,
    ) -> Option<(&'static str, String, Vec<u8>)> {
        http_post_raw_with_timeout(path, content_type, body, max_bytes, 3_500)
    }

    fn http_get_local_epoch() -> Option<u64> {
        let (_, hdr, body) = http_get_raw("/v1/wire/status", 8192)?;
        if !hdr.contains("200 OK") {
            return None;
        }
        let txt = core::str::from_utf8(&body).ok()?;
        extract_json_scalar(txt, "last_m8a_epoch")?.parse::<u64>().ok()
    }

    fn http_post_local(path: &str, content_type: &str, body: &[u8]) -> Option<&'static str> {
        let (tag, hdr, _) = http_post_raw(path, content_type, body, 2048)?;
        if hdr.contains("200 OK") {
            Some(tag)
        } else {
            None
        }
    }

    fn http_127_0_0_1_get_ok(port: u16, path: &str) -> bool {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(180)) else {
            return false;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
        let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
        if stream.write_all(req.as_bytes()).is_err() {
            return false;
        }
        let mut buf = [0u8; 512];
        let Ok(n) = stream.read(&mut buf) else {
            return false;
        };
        let txt = core::str::from_utf8(&buf[..n]).unwrap_or("");
        txt.contains("200 OK")
    }

    fn http_127_0_0_1_post(
        port: u16,
        path: &str,
        content_type: &str,
        body: &[u8],
        read_timeout_ms: u64,
        max_bytes: usize,
    ) -> Option<(String, Vec<u8>)> {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(250)).ok()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(read_timeout_ms)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
        let header = format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).ok()?;
        stream.write_all(body).ok()?;
        let mut raw = Vec::with_capacity(2048);
        let mut chunk = [0u8; 2048];
        while raw.len() < max_bytes {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let keep = n.min(max_bytes - raw.len());
                    raw.extend_from_slice(&chunk[..keep]);
                }
                Err(_) => break,
            }
        }
        let (hdr, resp_body) = split_http_body(&raw)?;
        Some((hdr.to_string(), resp_body.to_vec()))
    }

    fn ondevice_sota_transcribe(pcm_bytes: &[u8]) -> Option<String> {
        let (hdr, body) = http_127_0_0_1_post(
            9121,
            "/v1/transcribe",
            "application/octet-stream",
            pcm_bytes,
            8_000,
            16_384,
        )?;
        if !hdr.contains("200 OK") {
            return None;
        }
        let txt = core::str::from_utf8(&body).ok()?;
        let text = extract_json_scalar(txt, "text")?;
        let trimmed = text.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    fn ondevice_sota_generate(prompt: &str, witnesses: &str) -> Option<String> {
        let payload = format!(
            "{{\"prompt\":\"{}\",\"witnesses\":[\"{}\"],\"max_tokens\":64}}",
            super::escape_json_str(prompt),
            super::escape_json_str(witnesses)
        );
        let (hdr, body) = http_127_0_0_1_post(
            9121,
            "/v1/generate",
            "application/json",
            payload.as_bytes(),
            12_000,
            32_768,
        )?;
        if !hdr.contains("200 OK") {
            return None;
        }
        let txt = core::str::from_utf8(&body).ok()?;
        let reply = extract_json_scalar(txt, "reply")?;
        let trimmed = reply.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    fn synthesize_local_gaia_pcm16(seed: u64, voice: MaleVoicePreset) -> Vec<i16> {
        const SAMPLE_RATE: i32 = 24_000;
        const TOTAL_SAMPLES: usize = 21_600; // 0.90s Three Little Birds triad at 24 kHz
        const BASE_FREQS: [i32; 4] = [262, 330, 392, 523];
        let mut shift = match voice {
            MaleVoicePreset::AmMichael => 0,
            MaleVoicePreset::AmAdam => -16,
            MaleVoicePreset::BmGeorge => -28,
            MaleVoicePreset::BmLewis => 18,
        };
        if (seed & 1) == 1 {
            shift += 6;
        }
        let mut out = Vec::with_capacity(TOTAL_SAMPLES);
        let mut phase = 0i32;
        let note_len = TOTAL_SAMPLES / 4;
        for i in 0..TOTAL_SAMPLES {
            let note_idx = (i / note_len).min(3);
            let freq = (BASE_FREQS[note_idx] + shift).max(110);
            let local = i % note_len;
            let env = if local < 600 {
                ((local as i32) * 4096) / 600
            } else if note_len - local < 1200 {
                (((note_len - local) as i32) * 4096) / 1200
            } else {
                4096
            };
            let step = (freq * 65_536) / SAMPLE_RATE;
            phase = (phase + step) & 0xFFFF;
            let tri = if phase < 32_768 {
                phase - 16_384
            } else {
                49_152 - phase
            };
            out.push(((tri * env) >> 14) as i16);
        }
        out
    }

    fn f32_bits_to_pcm_i16(bits: u32) -> i16 {
        let sign = (bits >> 31) != 0;
        let exp = ((bits >> 23) & 0xFF) as i32;
        if exp == 0 || exp < 112 {
            return 0;
        }
        if exp >= 142 {
            return if sign { i16::MIN } else { i16::MAX };
        }
        let mant = ((bits & 0x007F_FFFF) | 0x0080_0000) as u64;
        let rshift = (150 - exp) as u32;
        let mag = ((mant * 32_767u64) >> rshift).min(32_767u64) as i32;
        if sign {
            (-mag) as i16
        } else {
            mag as i16
        }
    }

    fn play_pcm16_aaudio(samples: &[i16], sample_rate_hz: i32, stop: &AtomicBool) -> bool {
        if samples.is_empty() {
            return false;
        }
        let rate = sample_rate_hz.clamp(8_000, 48_000);
        let mut builder: *mut AAudioStreamBuilder = core::ptr::null_mut();
        // SAFETY: valid out-pointer to stack local builder handle.
        if unsafe { AAudio_createStreamBuilder(&mut builder) } != 0 || builder.is_null() {
            return false;
        }
        // SAFETY: `builder` was created above; use Shared NONE performance + SPEECH media route for distortion-free playback.
        unsafe {
            AAudioStreamBuilder_setDirection(builder, 0 /* AAUDIO_DIRECTION_OUTPUT */);
            AAudioStreamBuilder_setUsage(builder, 1 /* AAUDIO_USAGE_MEDIA */);
            AAudioStreamBuilder_setContentType(builder, 1 /* AAUDIO_CONTENT_TYPE_SPEECH */);
            AAudioStreamBuilder_setSampleRate(builder, rate);
            AAudioStreamBuilder_setChannelCount(builder, 1);
            AAudioStreamBuilder_setFormat(builder, 1 /* AAUDIO_FORMAT_PCM_I16 */);
            AAudioStreamBuilder_setPerformanceMode(builder, 10 /* AAUDIO_PERFORMANCE_MODE_NONE */);
        }
        let mut stream: *mut AAudioStream = core::ptr::null_mut();
        // SAFETY: opening output stream with initialized builder.
        let open_rc = unsafe { AAudioStreamBuilder_openStream(builder, &mut stream) };
        // SAFETY: builder is always deleted regardless of open outcome.
        unsafe {
            let _ = AAudioStreamBuilder_delete(builder);
        }
        if open_rc != 0 || stream.is_null() {
            return false;
        }
        // SAFETY: query negotiated channel count and rate.
        let (actual_ch, actual_sr, actual_fmt) = unsafe {
            (
                AAudioStream_getChannelCount(stream),
                AAudioStream_getSampleRate(stream),
                AAudioStream_getFormat(stream),
            )
        };
        log_info(&format!(
            "AAudio play open rate={actual_sr} ch={actual_ch} fmt={actual_fmt} samples={}",
            samples.len()
        ));
        let ch_count = actual_ch.max(1) as usize;
        // SAFETY: valid open stream handle.
        let start_rc = unsafe { AAudioStream_requestStart(stream) };
        if start_rc == 0 {
            let chunk_frames = (rate / 20).clamp(400, 2400) as usize; // 50ms bursts
            let mut stereo_scratch = Vec::with_capacity(chunk_frames * ch_count);
            let mut idx = 0usize;
            while idx < samples.len() && !stop.load(Ordering::Relaxed) {
                let n_frames = (samples.len() - idx).min(chunk_frames);
                let written = if ch_count == 1 {
                    // SAFETY: `samples[idx..]` has at least `n_frames` i16 frames.
                    unsafe {
                        AAudioStream_write(
                            stream,
                            samples.as_ptr().add(idx) as *const c_void,
                            n_frames as i32,
                            400_000_000,
                        )
                    }
                } else {
                    stereo_scratch.clear();
                    for &s in &samples[idx..idx + n_frames] {
                        for _ in 0..ch_count {
                            stereo_scratch.push(s);
                        }
                    }
                    // SAFETY: `stereo_scratch` has `n_frames * ch_count` i16 values.
                    unsafe {
                        AAudioStream_write(
                            stream,
                            stereo_scratch.as_ptr() as *const c_void,
                            n_frames as i32,
                            400_000_000,
                        )
                    }
                };
                if written <= 0 {
                    break;
                }
                idx += written as usize;
            }
            if !stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(80));
            }
            // SAFETY: stop active stream cleanly.
            unsafe {
                let _ = AAudioStream_requestStop(stream);
            }
        }
        // SAFETY: close stream handle opened above.
        unsafe {
            let _ = AAudioStream_close(stream);
        }
        true
    }

    fn record_mic_pcm16_aaudio(stop: &AtomicBool) -> Option<Vec<u8>> {
        let mut builder: *mut AAudioStreamBuilder = core::ptr::null_mut();
        // SAFETY: valid out-pointer for AAudio stream builder.
        if unsafe { AAudio_createStreamBuilder(&mut builder) } != 0 || builder.is_null() {
            return None;
        }
        // SAFETY: configure VOICE_RECOGNITION 16 kHz mono input with hardware AGC/AEC path.
        unsafe {
            AAudioStreamBuilder_setDirection(builder, 1 /* AAUDIO_DIRECTION_INPUT */);
            AAudioStreamBuilder_setInputPreset(builder, 6 /* AAUDIO_INPUT_PRESET_VOICE_RECOGNITION */);
            AAudioStreamBuilder_setSampleRate(builder, 16_000);
            AAudioStreamBuilder_setChannelCount(builder, 1);
            AAudioStreamBuilder_setFormat(builder, 1 /* AAUDIO_FORMAT_PCM_I16 */);
            AAudioStreamBuilder_setPerformanceMode(builder, 10 /* AAUDIO_PERFORMANCE_MODE_NONE */);
        }
        let mut stream: *mut AAudioStream = core::ptr::null_mut();
        // SAFETY: open input stream with initialized builder.
        let open_rc = unsafe { AAudioStreamBuilder_openStream(builder, &mut stream) };
        // SAFETY: free builder.
        unsafe {
            let _ = AAudioStreamBuilder_delete(builder);
        }
        if open_rc != 0 || stream.is_null() {
            return None;
        }
        // SAFETY: inspect actual hardware-negotiated input stream parameters.
        let (actual_sr, actual_ch, actual_fmt) = unsafe {
            (
                AAudioStream_getSampleRate(stream),
                AAudioStream_getChannelCount(stream),
                AAudioStream_getFormat(stream),
            )
        };
        log_info(&format!(
            "AAudio mic open rate={actual_sr} ch={actual_ch} fmt={actual_fmt}"
        ));
        let ch = actual_ch.clamp(1, 2) as usize;
        let frames_per_50ms = (actual_sr.clamp(8_000, 48_000) / 20) as usize;
        let mut pcm_bytes = Vec::with_capacity(112_000);
        let mut i16_buf = vec![0i16; frames_per_50ms * ch];
        let mut u32_buf = vec![0u32; frames_per_50ms * ch];
        let mut mono_16k = Vec::with_capacity(frames_per_50ms);

        // SAFETY: valid input stream handle.
        if unsafe { AAudioStream_requestStart(stream) } == 0 {
            let mut active_speech_chunks = 0u32;
            let mut trailing_silence_chunks = 0u32;
            for _chunk_idx in 0..70 {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let n = if actual_fmt == 2 /* AAUDIO_FORMAT_PCM_FLOAT */ {
                    // SAFETY: `u32_buf` holds `frames_per_50ms * ch` writable f32 bit patterns.
                    unsafe {
                        AAudioStream_read(
                            stream,
                            u32_buf.as_mut_ptr() as *mut c_void,
                            frames_per_50ms as i32,
                            200_000_000,
                        )
                    }
                } else {
                    // SAFETY: `i16_buf` holds `frames_per_50ms * ch` writable i16 values.
                    unsafe {
                        AAudioStream_read(
                            stream,
                            i16_buf.as_mut_ptr() as *mut c_void,
                            frames_per_50ms as i32,
                            200_000_000,
                        )
                    }
                };
                if n <= 0 {
                    break;
                }
                let got_frames = (n as usize).min(frames_per_50ms);
                mono_16k.clear();
                let decim = if actual_sr >= 44_000 { 3usize } else { 1usize };
                let mut frame_sum_abs = 0i64;
                for f in (0..got_frames).step_by(decim) {
                    let mut sum_ch = 0i32;
                    for c in 0..ch {
                        let s = if actual_fmt == 2 {
                            f32_bits_to_pcm_i16(u32_buf[f * ch + c])
                        } else {
                            i16_buf[f * ch + c]
                        };
                        sum_ch += s as i32;
                    }
                    let m = (sum_ch / (ch as i32)) as i16;
                    frame_sum_abs += (m as i32).abs() as i64;
                    mono_16k.push(m);
                }
                let chunk_mean_abs = if mono_16k.is_empty() {
                    0
                } else {
                    frame_sum_abs / (mono_16k.len() as i64)
                };
                for &s in &mono_16k {
                    pcm_bytes.extend_from_slice(&s.to_le_bytes());
                }
                if chunk_mean_abs > 160 {
                    active_speech_chunks += 1;
                    trailing_silence_chunks = 0;
                } else if active_speech_chunks >= 6 {
                    trailing_silence_chunks += 1;
                    if trailing_silence_chunks >= 12 {
                        break;
                    }
                }
            }
            // SAFETY: stop open stream.
            unsafe {
                let _ = AAudioStream_requestStop(stream);
            }
        }
        // SAFETY: close open stream.
        unsafe {
            let _ = AAudioStream_close(stream);
        }
        if pcm_bytes.is_empty() {
            None
        } else {
            Some(pcm_bytes)
        }
    }

    fn stop_active_session() {
        if let Ok(mut guard) = SESSION.lock() {
            if let Some(mut sess) = guard.take() {
                sess.shutdown();
            }
        }
    }

    fn keycode_to_char(code: i32) -> Option<char> {
        match code {
            29..=54 => Some((b'A' + (code - 29) as u8) as char),
            7..=16 => Some((b'0' + (code - 7) as u8) as char),
            62 => Some(' '),
            _ => None,
        }
    }

    unsafe extern "C" fn on_input_looper_event(
        _fd: i32,
        _events: i32,
        data: *mut c_void,
    ) -> i32 {
        if data.is_null() {
            return 1;
        }
        let queue = data as *mut AInputQueue;
        let mut event: *mut AInputEvent = core::ptr::null_mut();
        // SAFETY: `queue` is valid while attached to main thread's `ALooper`.
        while unsafe { AInputQueue_getEvent(queue, &mut event) } >= 0 {
            if event.is_null() {
                continue;
            }
            // SAFETY: `event` was returned by `AInputQueue_getEvent`.
            if unsafe { AInputQueue_preDispatchEvent(queue, event) } != 0 {
                continue;
            }
            // SAFETY: `event` is non-null valid `AInputEvent`.
            let ev_type = unsafe { AInputEvent_getType(event) };
            let mut handled = 0i32;
            if ev_type == 1 /* AINPUT_EVENT_TYPE_KEY */ {
                // SAFETY: `ev_type == 1` guarantees KeyEvent accessors are valid.
                let (action, code) =
                    unsafe { (AKeyEvent_getAction(event), AKeyEvent_getKeyCode(event)) };
                if action == 0 /* AKEY_EVENT_ACTION_DOWN */ {
                    if code == 66 /* ENTER */ {
                        let prompt = with_hud_state(|st| {
                            if st.draft_prompt.is_empty() {
                                let idx = (CURATED_IDX.fetch_add(1, Ordering::Relaxed) as usize)
                                    % CURATED_PROMPTS.len();
                                CURATED_PROMPTS[idx].to_string()
                            } else {
                                core::mem::take(&mut st.draft_prompt)
                            }
                        })
                        .unwrap_or_else(|| "ITT ES MOST".to_string());
                        with_hud_state(|st| st.pending_prompt = Some(prompt));
                        PENDING_PROMPT_SEND.store(true, Ordering::SeqCst);
                        handled = 1;
                    } else if code == 67 /* DEL */ {
                        with_hud_state(|st| {
                            st.draft_prompt.pop();
                        });
                        handled = 1;
                    } else if let Some(ch) = keycode_to_char(code) {
                        with_hud_state(|st| {
                            if st.draft_prompt.len() < 42 {
                                st.draft_prompt.push(ch);
                            }
                        });
                        handled = 1;
                    }
                }
            } else if ev_type == 2 /* AINPUT_EVENT_TYPE_MOTION */ {
                // SAFETY: `ev_type == 2` guarantees MotionEvent accessors are valid.
                let (action, tx, ty) = unsafe {
                    (
                        AMotionEvent_getAction(event) & 0xFF,
                        f32_coord_to_i32(AMotionEvent_getX(event, 0)),
                        f32_coord_to_i32(AMotionEvent_getY(event, 0)),
                    )
                };
                if action == 0 /* DOWN */ || action == 2 /* MOVE */ {
                    let packed = ((tx.max(0) as u64) << 32) | (ty.max(0) as u64);
                    LAST_TOUCH_XY.store(packed, Ordering::Relaxed);
                    let cnt = TOUCH_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
                    let win_w = LAST_WIN_W.load(Ordering::Relaxed).max(320);
                    let win_h = LAST_WIN_H.load(Ordering::Relaxed).max(400);

                    if action == 0 && ty >= (win_h * 72) / 100 && ty < (win_h * 78) / 100 {
                        let act_raw = ACTIVITY_PTR.load(Ordering::Relaxed);
                        if act_raw != 0 {
                            // SAFETY: `ACTIVITY_PTR` stores the active `ANativeActivity*`.
                            unsafe {
                                ANativeActivity_showSoftInput(
                                    act_raw as *mut ANativeActivity,
                                    2, /* SHOW_FORCED */
                                );
                            }
                        }
                        log_info(&format!("touch draft keyboard opened (touch={cnt})"));
                    } else if action == 0 && ty >= (win_h * 78) / 100 {
                        let col = ((tx * 4) / win_w).clamp(0, 3);
                        match col {
                            0 => {
                                let prompt = with_hud_state(|st| {
                                    if !st.draft_prompt.is_empty() {
                                        core::mem::take(&mut st.draft_prompt)
                                    } else {
                                        let idx = (CURATED_IDX.fetch_add(1, Ordering::Relaxed)
                                            as usize)
                                            % CURATED_PROMPTS.len();
                                        CURATED_PROMPTS[idx].to_string()
                                    }
                                })
                                .unwrap_or_else(|| "ITT ES MOST".to_string());
                                with_hud_state(|st| st.pending_prompt = Some(prompt.clone()));
                                PENDING_PROMPT_SEND.store(true, Ordering::SeqCst);
                                log_info(&format!("touch button [ASK] -> {prompt}"));
                            }
                            1 => {
                                PENDING_MIC_CAPTURE.store(true, Ordering::SeqCst);
                                with_hud_state(|st| st.mic_state = "MIC:REC".to_string());
                                log_info(&format!("touch button [MIC] armed (touch={cnt})"));
                            }
                            2 => {
                                PENDING_AUDIO_REPLAY.store(true, Ordering::SeqCst);
                                log_info(&format!("touch button [HEAR] armed (touch={cnt})"));
                            }
                            _ => {
                                let next_idx = ACTIVE_VOICE_IDX.fetch_add(1, Ordering::Relaxed) + 1;
                                let v = MaleVoicePreset::ALL
                                    [(next_idx as usize) % MaleVoicePreset::ALL.len()];
                                PENDING_AUDIO_REPLAY.store(true, Ordering::SeqCst);
                                log_info(&format!(
                                    "touch button [VOICE] -> {} (touch={cnt})",
                                    v.as_id()
                                ));
                            }
                        }
                    } else if action == 0 {
                        log_info(&format!("touch mandala ripple x={tx} y={ty} touch={cnt}"));
                    }
                }
                handled = 1;
            }
            // SAFETY: pairs with `AInputQueue_getEvent` when `preDispatchEvent == 0`.
            unsafe {
                AInputQueue_finishEvent(queue, event, handled);
            }
        }
        1
    }

    unsafe extern "C" fn on_input_queue_created(
        _activity: *mut ANativeActivity,
        queue: *mut AInputQueue,
    ) {
        if queue.is_null() {
            return;
        }
        // SAFETY: called on Android main UI thread where `ALooper` runs.
        unsafe {
            let mut looper = ALooper_forThread();
            if looper.is_null() {
                looper = ALooper_prepare(1 /* ALOOPER_PREPARE_ALLOW_NON_CALLBACKS */);
            }
            if !looper.is_null() {
                AInputQueue_attachLooper(
                    queue,
                    looper,
                    1,
                    Some(on_input_looper_event),
                    queue as *mut c_void,
                );
            }
        }
        log_info("AInputQueue attached to main ALooper (v0.8.0 GAIA-3 W:63)");
    }

    unsafe extern "C" fn on_input_queue_destroyed(
        _activity: *mut ANativeActivity,
        queue: *mut AInputQueue,
    ) {
        if !queue.is_null() {
            // SAFETY: detaches previously attached queue before NDK frees it.
            unsafe {
                AInputQueue_detachLooper(queue);
            }
        }
        log_info("AInputQueue detached");
    }

    unsafe extern "C" fn on_native_window_created(
        _activity: *mut ANativeActivity,
        window: *mut ANativeWindow,
    ) {
        if window.is_null() {
            return;
        }
        stop_active_session();

        // SAFETY: `window` is non-null from NDK callback; acquired for render thread lifetime.
        unsafe {
            ANativeWindow_acquire(window);
            let _ = ANativeWindow_setBuffersGeometry(window, 0, 0, 1 /* RGBA_8888 */);
        }

        log_info("ANativeWindowCreated v0.8.0: GAIA-3 W:63 Beehive + AAudio + USB/WIFI {<3,<3,<3}+1");

        let stop = Arc::new(AtomicBool::new(false));
        let uplink_ok = Arc::new(AtomicBool::new(false));
        let win_addr = window as usize;

        let stop_r = Arc::clone(&stop);
        let uplink_r = Arc::clone(&uplink_ok);
        let render_thread = thread::spawn(move || {
            let win = win_addr as *mut ANativeWindow;
            let mut graph = AgySwarmGraph::new(active_voice());
            let mut mandala = Mem8WaveMandala::default();
            mandala.inject_impulse(32, 32, Q16_ONE * 10);
            let mut frame_idx = 0u64;
            let mut seen_touch = 0u64;

            while !stop_r.load(Ordering::Relaxed) {
                graph.voice = active_voice();
                let cur_touch = TOUCH_COUNTER.load(Ordering::Relaxed);
                if cur_touch != seen_touch {
                    seen_touch = cur_touch;
                    let packed = LAST_TOUCH_XY.load(Ordering::Relaxed);
                    let tx = (packed >> 32) as i32;
                    let ty = (packed & 0xFFFF_FFFF) as i32;
                    let w = LAST_WIN_W.load(Ordering::Relaxed).max(64);
                    let h = LAST_WIN_H.load(Ordering::Relaxed).max(64);
                    let min_dim = w.min(h);
                    let span = ((min_dim * 56) / 100).max(48);
                    let gx0 = w / 2 - span / 2;
                    let gy0 = (h * 51) / 100 - span / 2;
                    let gx = (((tx - gx0) * (MEM8_DIM as i32)) / span).clamp(2, 61) as usize;
                    let gy = (((ty - gy0) * (MEM8_DIM as i32)) / span).clamp(2, 61) as usize;
                    mandala.inject_impulse(gx, gy, Q16_ONE * 14);
                } else if frame_idx.is_multiple_of(45) {
                    let gx = 16 + ((frame_idx / 45) % 3) as usize * 16;
                    mandala.inject_impulse(gx, 32, Q16_ONE * 8);
                }

                mandala.step_wave();
                let _ = graph.step("sm_s928u1 galaxy s24 ultra v0.8.0 GAIA-3 W:63 {<3,<3,<3}+1");

                let mut buf = ANativeWindowBuffer {
                    width: 0,
                    height: 0,
                    stride: 0,
                    format: 0,
                    bits: core::ptr::null_mut(),
                    reserved: [0; 6],
                };
                // SAFETY: `win` remains acquired for the lifetime of this thread until release below.
                let rc = unsafe { ANativeWindow_lock(win, &mut buf, core::ptr::null_mut()) };
                if rc == 0 {
                    if !buf.bits.is_null()
                        && buf.width > 0
                        && buf.height > 0
                        && buf.stride >= buf.width
                    {
                        LAST_WIN_W.store(buf.width, Ordering::Relaxed);
                        LAST_WIN_H.store(buf.height, Ordering::Relaxed);
                        let len = (buf.stride as usize) * (buf.height as usize);
                        // SAFETY: Android WindowManager guarantees `stride * height` `u32` RGBA pixels at `buf.bits`.
                        let slice = unsafe { core::slice::from_raw_parts_mut(buf.bits, len) };
                        let snap = with_hud_state(|st| {
                            (
                                st.wire_tag.clone(),
                                st.session_id.clone(),
                                st.fpq64_hex.clone(),
                                st.line_in.clone(),
                                st.line_out.clone(),
                                st.draft_prompt.clone(),
                                st.server_audio_seq,
                                st.mic_state.clone(),
                            )
                        });
                        if let Some((wt, sid, fpq, lin, lout, dr, aseq, mstate)) = snap {
                            let view = HudSessionView {
                                mode: "GAIA-3",
                                wire_tag: &wt,
                                session_id: &sid,
                                fpq64_hex: &fpq,
                                line_in: &lin,
                                line_out: &lout,
                                draft_prompt: &dr,
                                audio_seq: aseq,
                                mic_state: &mstate,
                            };
                            render_agy_gaia_hud_rgba(
                                slice,
                                buf.width as usize,
                                buf.height as usize,
                                buf.stride as usize,
                                &graph,
                                &mandala,
                                EPOCH_COUNTER.load(Ordering::Relaxed),
                                cur_touch,
                                uplink_r.load(Ordering::Relaxed),
                                &view,
                            );
                        }
                    }
                    // SAFETY: pairs with successful `ANativeWindow_lock`.
                    unsafe {
                        let _ = ANativeWindow_unlockAndPost(win);
                    }
                }
                frame_idx += 1;
                for _ in 0..4 {
                    if stop_r.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(4));
                }
            }
            // SAFETY: pairs with `ANativeWindow_acquire` in `on_native_window_created`.
            unsafe {
                ANativeWindow_release(win);
            }
        });

        let stop_a = Arc::clone(&stop);
        let audio_thread = thread::spawn(move || {
            let mut local_seed = 1u64;
            while !stop_a.load(Ordering::Relaxed) {
                if PENDING_MIC_CAPTURE.swap(false, Ordering::SeqCst) {
                    with_hud_state(|st| {
                        st.mic_state = "MIC:SPEAK NOW..".to_string();
                    });
                    if let Some(pcm_bytes) = record_mic_pcm16_aaudio(&stop_a) {
                        let byte_len = pcm_bytes.len();
                        with_hud_state(|st| {
                            st.pending_mic_upload = pcm_bytes;
                            st.mic_state = "MIC:THINKING..".to_string();
                        });
                        log_info(&format!(
                            "AAudio mic captured {byte_len} bytes 16kHz PCM16 -> queuing /v1/voice/mic or :9121 Whisper"
                        ));
                    } else {
                        with_hud_state(|st| {
                            st.mic_state = "MIC:PERM_REQ".to_string();
                            st.pending_prompt = Some("VOICE_MIC LOCAL_FALLBACK GAIA-3".to_string());
                        });
                        PENDING_PROMPT_SEND.store(true, Ordering::SeqCst);
                        log_info("AAudio mic unavailable (RECORD_AUDIO permission needed) -> local fallback prompt");
                    }
                }

                let (mut to_play, mut play_rate) =
                    with_hud_state(|st| (core::mem::take(&mut st.pending_play_pcm), st.pending_play_rate_hz))
                        .unwrap_or_else(|| (Vec::new(), 24_000));
                if to_play.is_empty() && PENDING_AUDIO_REPLAY.swap(false, Ordering::SeqCst) {
                    local_seed += 1;
                    to_play = synthesize_local_gaia_pcm16(local_seed, active_voice());
                    play_rate = 24_000;
                }
                if !to_play.is_empty() {
                    let ok = play_pcm16_aaudio(&to_play, play_rate, &stop_a);
                    log_info(&format!(
                        "AAudio playback samples={} rate={} played={ok} voice={}",
                        to_play.len(),
                        play_rate,
                        active_voice().as_id()
                    ));
                }
                for _ in 0..5 {
                    if stop_a.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(20));
                }
            }
        });

        let stop_u = Arc::clone(&stop);
        let uplink_u = Arc::clone(&uplink_ok);
        let mut last_sent_voice = active_voice();
        let mut seen_audio_seq = 0u64;
        let mut compact_router = BeehiveDyadRouter::embedded_compact();
        let uplink_thread = thread::spawn(move || {
            if let Some(srv_epoch) = http_get_local_epoch() {
                EPOCH_COUNTER.fetch_max(srv_epoch, Ordering::SeqCst);
            }
            while !stop_u.load(Ordering::Relaxed) {
                let voice = active_voice();
                if voice != last_sent_voice {
                    last_sent_voice = voice;
                    let body = format!("{{\"voice\":\"{}\"}}", voice.as_id());
                    let _ = http_post_local("/v1/voice/select", "application/json", body.as_bytes());
                }

                // 1. Handle captured mic upload if present (server :9120 first, on-device Whisper :9121 fallback).
                let mic_pcm = with_hud_state(|st| core::mem::take(&mut st.pending_mic_upload))
                    .unwrap_or_default();
                if !mic_pcm.is_empty() {
                    let mut mic_sent = false;
                    if let Some((tag, hdr, body)) = http_post_raw_with_timeout(
                        "/v1/voice/mic",
                        "application/octet-stream",
                        &mic_pcm,
                        16_384,
                        25_000,
                    ) {
                        if hdr.contains("200 OK") {
                            mic_sent = true;
                            if let Ok(txt) = core::str::from_utf8(&body) {
                                let is_no_speech = txt.contains("\"no_speech\":true");
                                with_hud_state(|st| {
                                    st.wire_tag = tag.to_string();
                                    if let Some(v) = extract_json_scalar(txt, "hud_line_in") {
                                        st.line_in = v;
                                    }
                                    if let Some(v) = extract_json_scalar(txt, "hud_line_out") {
                                        st.line_out = v;
                                    }
                                    if let Some(v) = extract_json_scalar(txt, "fpq64") {
                                        st.fpq64_hex = v;
                                    }
                                    st.mic_state = if is_no_speech {
                                        "MIC:NO_SPEECH".to_string()
                                    } else {
                                        "MIC:SENT".to_string()
                                    };
                                });
                            }
                        }
                    }
                    if !mic_sent {
                        if let Some(transcript) = ondevice_sota_transcribe(&mic_pcm) {
                            with_hud_state(|st| {
                                st.wire_tag = "ONDEV".to_string();
                                st.mic_state = "MIC:WHISPER".to_string();
                                st.pending_prompt = Some(transcript);
                            });
                            PENDING_PROMPT_SEND.store(true, Ordering::SeqCst);
                        } else {
                            with_hud_state(|st| st.mic_state = "MIC:NO_SPEECH".to_string());
                        }
                    }
                }

                // 2. Handle queued text/button prompt against server (:9120), on-device SOTA (:9121), or offline compact Beehive router.
                if PENDING_PROMPT_SEND.swap(false, Ordering::SeqCst) {
                    let prompt = with_hud_state(|st| st.pending_prompt.take())
                        .flatten()
                        .unwrap_or_else(|| "ITT ES MOST".to_string());
                    let body = format!(
                        "{{\"prompt\":\"{}\",\"voice\":\"{}\",\"source\":\"android_hud\"}}",
                        super::escape_json_str(&prompt),
                        voice.as_id()
                    );
                    let mut handled_online = false;
                    if let Some((tag, hdr, resp_body)) = http_post_raw_with_timeout(
                        "/v1/session/prompt",
                        "application/json",
                        body.as_bytes(),
                        16_384,
                        25_000,
                    ) {
                        if hdr.contains("200 OK") {
                            handled_online = true;
                            if let Ok(txt) = core::str::from_utf8(&resp_body) {
                                with_hud_state(|st| {
                                    st.wire_tag = tag.to_string();
                                    if let Some(v) = extract_json_scalar(txt, "hud_line_in") {
                                        st.line_in = v;
                                    }
                                    if let Some(v) = extract_json_scalar(txt, "hud_line_out") {
                                        st.line_out = v;
                                    }
                                    if let Some(v) = extract_json_scalar(txt, "fpq64") {
                                        st.fpq64_hex = v;
                                    }
                                });
                            }
                        }
                    }
                    if !handled_online {
                        let rep = compact_router.route(&prompt, 3);
                        let witness_line = rep
                            .winners
                            .iter()
                            .map(|w| w.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let (wire_tag, out_line) =
                            if let Some(sota_reply) = ondevice_sota_generate(&prompt, &witness_line) {
                                ("ONDEV", sota_reply.to_ascii_uppercase())
                            } else {
                                ("LOCAL", rep.spoken_reply.to_ascii_uppercase())
                            };
                        let local_pcm = synthesize_local_gaia_pcm16(rep.step, voice);
                        with_hud_state(|st| {
                            st.wire_tag = wire_tag.to_string();
                            st.fpq64_hex = rep.fused_fpq64.to_hex();
                            st.line_in = prompt.to_ascii_uppercase();
                            st.line_out = out_line;
                            st.pending_play_pcm = local_pcm;
                            st.pending_play_rate_hz = 24_000;
                        });
                    }
                }

                // 3. Poll live session view & fetch new spoken unchunked 24 kHz PCM when audio_seq advances.
                if let Some((tag, hdr, body)) = http_get_raw("/v1/session/live", 8192) {
                    if hdr.contains("200 OK") {
                        if let Ok(txt) = core::str::from_utf8(&body) {
                            let srv_seq = extract_json_scalar(txt, "audio_seq")
                                .and_then(|s| s.parse::<u64>().ok())
                                .unwrap_or(0);
                            with_hud_state(|st| {
                                st.wire_tag = tag.to_string();
                                if let Some(s) = extract_json_scalar(txt, "session") {
                                    st.session_id = s;
                                }
                                if let Some(s) = extract_json_scalar(txt, "fpq64") {
                                    st.fpq64_hex = s;
                                }
                                if let Some(s) = extract_json_scalar(txt, "hud_line_in") {
                                    st.line_in = s;
                                }
                                if let Some(s) = extract_json_scalar(txt, "hud_line_out") {
                                    st.line_out = s;
                                }
                                st.server_audio_seq = srv_seq;
                            });
                            if srv_seq > seen_audio_seq {
                                let q = format!("/v1/voice/audio.pcm?after={seen_audio_seq}");
                                if let Some((_, a_hdr, a_body)) = http_get_raw(&q, 786_432) {
                                    if a_hdr.contains("200 OK") && a_body.len() >= 2 {
                                        let sr = parse_header_i32(&a_hdr, "x-agy-sample-rate")
                                            .unwrap_or(24_000)
                                            .clamp(8_000, 48_000);
                                        let even_len = a_body.len() & !1;
                                        let (pairs, _) = a_body[..even_len].as_chunks::<2>();
                                        let mut pcm16 = Vec::with_capacity(pairs.len());
                                        for &pair in pairs {
                                            pcm16.push(i16::from_le_bytes(pair));
                                        }
                                        with_hud_state(|st| {
                                            st.pending_play_pcm = pcm16;
                                            st.pending_play_rate_hz = sr;
                                        });
                                        seen_audio_seq = srv_seq;
                                    }
                                }
                            }
                        }
                    }
                }

                // 4. Stream monotonic .m8a capsule + live dogfood telemetry into .ultramesh-mem/agy-telemetry.jsonl.
                let epoch = EPOCH_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;
                if let (Ok(perc), Ok(humus)) = (
                    molloy_reed_kappa(&agy_star_ring_degrees()),
                    simulate_ultra_humus_cycle(365),
                ) {
                    let mut mandala = Mem8WaveMandala::default();
                    mandala.inject_impulse(32, 32, Q16_ONE * 8);
                    let _ = mandala.toss_crystal_settle();
                    let m8a = M8AFrame::from_synthesis(epoch, &perc, &mandala, &humus).encode();
                    let mut m8a_tag = http_post_local("/v1/m8a/ingest", "application/octet-stream", &m8a);
                    if m8a_tag.is_none() {
                        if let Some(srv_epoch) = http_get_local_epoch() {
                            EPOCH_COUNTER.fetch_max(srv_epoch, Ordering::SeqCst);
                            let retry_ep = EPOCH_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;
                            let retry_m8a =
                                M8AFrame::from_synthesis(retry_ep, &perc, &mandala, &humus).encode();
                            m8a_tag = http_post_local(
                                "/v1/m8a/ingest",
                                "application/octet-stream",
                                &retry_m8a,
                            );
                        }
                    }

                    let (cur_in, cur_out) = with_hud_state(|st| (st.line_in.clone(), st.line_out.clone()))
                        .unwrap_or_else(|| {
                            (
                                "sm_s928u1 gaia-3".to_string(),
                                "three little birds one love".to_string(),
                            )
                        });
                    let df = DogfoodTelemetrySample {
                        session_seq: epoch,
                        voice,
                        opus_frames_20ms: 48,
                        asr_raw: cur_in,
                        asr_corrected: Some(cur_out),
                        wifakerf_hash: 0x5F74_5302_BDDB_B7DE,
                        ambient_db: 36,
                        motion_class: ANDROID_TARGET_ABI.to_string(),
                        battery_permille: 880,
                        thermal_mk: 304_150,
                        mempalace_recalls: epoch as u32,
                        outcome_trit: 1,
                    };
                    let env = df.to_sealed_envelope();
                    let df_tag = http_post_local("/v1/dogfood/ingest", "text/plain", env.as_bytes());
                    let mut active_tag = m8a_tag.or(df_tag);
                    if active_tag.is_none() && http_127_0_0_1_get_ok(9121, "/health") {
                        active_tag = Some("ONDEV");
                    }
                    uplink_u.store(active_tag.is_some(), Ordering::Relaxed);
                    if let Some(tag) = active_tag {
                        with_hud_state(|st| st.wire_tag = tag.to_string());
                    }
                    log_info(&format!(
                        "ULTRA-WIRE v0.7.0 GAIA-3 epoch={epoch} voice={} m8a_ok={} dogfood_ok={}",
                        voice.as_id(),
                        m8a_tag.is_some(),
                        df_tag.is_some()
                    ));
                }

                for _ in 0..15 {
                    if stop_u.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
        });

        if let Ok(mut guard) = SESSION.lock() {
            *guard = Some(WindowSession {
                stop,
                render_thread: Some(render_thread),
                _uplink_thread: Some(uplink_thread),
                _audio_thread: Some(audio_thread),
            });
        }
    }

    unsafe extern "C" fn on_native_window_destroyed(
        _activity: *mut ANativeActivity,
        _window: *mut ANativeWindow,
    ) {
        log_info("ANativeWindowDestroyed: stopping render thread");
        stop_active_session();
    }

    unsafe extern "C" fn on_destroy(_activity: *mut ANativeActivity) {
        log_info("ANativeActivity onDestroy");
        ACTIVITY_PTR.store(0, Ordering::SeqCst);
        stop_active_session();
    }

    /// Pure-Rust Android `NativeActivity` entrypoint (`android:hasCode="false"`), zero Java/Kotlin.
    ///
    /// # Safety
    /// Invoked by Android OS `libandroid_runtime` with an initialized `ANativeActivity*`.
    #[no_mangle]
    pub unsafe extern "C" fn ANativeActivity_onCreate(
        activity: *mut c_void,
        _saved_state: *mut c_void,
        _saved_state_size: usize,
    ) {
        if activity.is_null() {
            return;
        }
        ACTIVITY_PTR.store(activity as usize, Ordering::SeqCst);
        let act = activity as *mut ANativeActivity;
        // SAFETY: `act` is initialized by Android `NativeActivity` before `ANativeActivity_onCreate`.
        unsafe {
            let cb = (*act).callbacks;
            if !cb.is_null() {
                (*cb).on_destroy = Some(on_destroy);
                (*cb).on_native_window_created = Some(on_native_window_created);
                (*cb).on_native_window_destroyed = Some(on_native_window_destroyed);
                (*cb).on_input_queue_created = Some(on_input_queue_created);
                (*cb).on_input_queue_destroyed = Some(on_input_queue_destroyed);
            }
        }
        log_info("ANativeActivity_onCreate v0.8.0 GAIA-3 W:63 callbacks {<3,<3,<3}+1");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ultra_wire::verify_beehive_envelope;

    #[test]
    fn male_voice_preset_lookup_and_graph_steps() {
        assert_eq!(MaleVoicePreset::from_id("am_michael"), Some(MaleVoicePreset::AmMichael));
        assert_eq!(MaleVoicePreset::from_id("bm_george"), Some(MaleVoicePreset::BmGeorge));
        assert_eq!(MaleVoicePreset::from_id("closed_female"), None);

        let mut graph = AgySwarmGraph::new(MaleVoicePreset::AmMichael);
        assert_eq!(graph.nodes.len(), 12);
        let rep = graph.step("hermes mempalace 8b-agy android arm64");
        assert_eq!(rep.step_count, 1);
        let (kind, payload) = verify_beehive_envelope(&rep.envelope).unwrap();
        assert_eq!(kind, "agy_graph");
        assert!(payload.contains("voice=am_michael"));
        assert!(payload.contains("{<3,<3,<3}+1"));
    }

    #[test]
    fn dogfood_telemetry_dpo_pair_and_envelope_verify() {
        let sample = DogfoodTelemetrySample {
            session_seq: 11,
            voice: MaleVoicePreset::AmMichael,
            opus_frames_20ms: 42,
            asr_raw: "tavesz bachtalo agy".to_string(),
            asr_corrected: Some("tavesz bachtalo, bachtalo tavesz agy".to_string()),
            wifakerf_hash: 0x5F74_5302_BDDB_B7DE,
            ambient_db: 38,
            motion_class: "walking".to_string(),
            battery_permille: 840,
            thermal_mk: 306_150,
            mempalace_recalls: 3,
            outcome_trit: 1,
        };
        assert!(sample.is_dpo_pair());
        let env = sample.to_sealed_envelope();
        let (kind, jsonl) = verify_beehive_envelope(&env).unwrap();
        assert_eq!(kind, "dogfood");
        assert!(jsonl.contains("\"dpo_pair\":true"));
        assert!(jsonl.contains("\"target\":\"aarch64-linux-android\""));
    }

    #[test]
    fn android_c_abi_exports_match_asm_kernels() {
        assert_eq!(agy_android_abi_version(), AGY_ABI_VERSION);
        assert_eq!(agy_android_trit_dot64(0x55, 0x0A, 0x55, 0x0A), 6);
        assert_eq!(agy_android_trit_dot64(0x03, 0x01, 0x55, 0x0A), i32::MIN);
        assert_eq!(
            agy_android_complex_trit_dot64_re(0x55, 0x0A, 0x01, 0x00, 0x55, 0x0A, 0x01, 0x00),
            5
        );
        assert_eq!(
            agy_android_complex_trit_dot64_re(0, 0, 1, 1, 0, 0, 0, 0),
            i32::MIN
        );

        let msg = b"ANDROID_AGY:{<3,<3,<3}+1|am_michael";
        let mut out9 = [0u8; 9];
        // SAFETY: `msg` and `out9` are valid stack allocations of exact lengths.
        let h = unsafe { agy_android_b3_seal(msg.as_ptr(), msg.len(), out9.as_mut_ptr()) };
        assert_eq!((h, out9), fold_b3_seal_asm(msg));

        let mut buf64 = [0u8; M8A_FRAME_BYTES];
        // SAFETY: `buf64` is a 64-byte stack allocation.
        let seal = unsafe { agy_android_pack_m8a(7, buf64.as_mut_ptr()) };
        assert_ne!(seal, 0);
        // SAFETY: `buf64` contains 64 initialized bytes.
        assert_eq!(unsafe { agy_android_verify_m8a(buf64.as_ptr()) }, 1);
        buf64[12] ^= 0x55;
        // SAFETY: `buf64` contains 64 initialized bytes.
        assert_eq!(unsafe { agy_android_verify_m8a(buf64.as_ptr()) }, -1);
    }

    #[test]
    fn hud_rgba_renderer_draws_mandala_nodes_and_banner() {
        let mut graph = AgySwarmGraph::new(MaleVoicePreset::AmMichael);
        let _ = graph.step("sm_s928u1 galaxy s24 ultra");
        let mut mandala = Mem8WaveMandala::default();
        mandala.inject_impulse(32, 32, Q16_ONE * 10);
        mandala.step_wave();

        let (w, h) = (320usize, 480usize);
        let mut fb = vec![0u32; w * h];
        render_agy_hud_rgba(&mut fb, w, h, w, &graph, &mandala, 3, 2, true);
        let non_bg = fb.iter().filter(|&&p| p != 0xFF14_0B07).count();
        assert!(non_bg > 500, "expected drawn pixels > 500, got {non_bg}");

        let view = HudSessionView {
            mode: "GAIA-3",
            wire_tag: "WIFI",
            session_id: "session-016",
            fpq64_hex: "0x5555510000030002",
            line_in: "THREE LITTLE BIRDS ONE LOVE",
            line_out: "GAIA-3 AL-BIRUNI CSEH TAMAS",
            draft_prompt: "MI A HELYZET",
            audio_seq: 4,
            mic_state: "MIC:IDLE",
        };
        let mut fb_gaia = vec![0u32; w * h];
        render_agy_gaia_hud_rgba(&mut fb_gaia, w, h, w, &graph, &mandala, 9, 5, true, &view);
        let gaia_drawn = fb_gaia.iter().filter(|&&p| p != 0xFF14_0B07).count();
        assert!(gaia_drawn > 500, "expected GAIA-3 drawn pixels > 500, got {gaia_drawn}");
        assert_ne!(fb_gaia, fb, "custom GAIA-3 session view should update rendered HUD pixels");
    }
}
