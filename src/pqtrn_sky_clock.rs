#![deny(clippy::float_arithmetic)]
//! `PQTRN` (`https://pqtrn.com`), Cross-Identity (`XID`) Canary Quarantine Gate,
//! Unified 64-Byte Capsule Auditor, and Three-Clock `Δ²` (Agent + Human `ID1P` +
//! Observable Sky Sidereal Stars & Acoustic Flight Doppler) Engine.
//!
//! Strictly zero floating-point arithmetic (`#![deny(clippy::float_arithmetic)]`).
//! Epistemic contract (`pocoo.8b.is` · `Compression != Ontology`):
//! `C_agent` measures hardware `cntvct_el0` + `PHX mod 108` monologue frame cadence;
//! `C_human` measures operator cadence + `ID1P` presentation signature;
//! `C_sky` measures astronomical sidereal star alignment + overhead flight acoustic Doppler;
//! `Δ² = (C_agent - C_human) - (C_human - C_sky)` is the standard Allan second difference.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::asm_aarch64::{check_fpq64_interlock_asm, fold_b3_seal_asm, read_cntvct};
use crate::beehive_router::FpqTernary64;
use crate::dyadic::RationalPQ;
use crate::phx_bridge::{
    pack5_base243, unpack5_base243, HumanLens, PhxFrame64, PhxOp, PhxTrit, TwoHeats,
    BASE243_DECODE_LUT,
};
use crate::ternary_model::encode_text_trits;
use crate::ultra_wire::LOVE_SEAL;

pub const SPQT_RADIX: u16 = 243;
pub const SPQT_FIRST_SENTINEL: u8 = 0xF3;
pub const SPQT_CORRUPT_SENTINEL: u8 = 0xFF;
pub const SPQT_ALL_NEG_BYTE: u8 = 0x00;
pub const SPQT_ALL_ZERO_BYTE: u8 = 0x79;
pub const SPQT_ALL_POS_BYTE: u8 = 0xF2;
pub const DEFAULT_FRACTURE_COSINE_FLOOR_Q15: i32 = 32_600;

pub const PQEP_MAGIC: [u8; 6] = *b"PQEP01";
pub const PQRC_MAGIC: [u8; 6] = *b"PQRC01";
pub const ID1P_MAGIC: [u8; 4] = *b"ID1P";
pub const ID1P_VERSION: u8 = 1;
pub const ID1P_LEN: usize = 16;

pub const FLAG_STRICT_LANG_ONLY: u8 = 1 << 0;
pub const FLAG_REDUCED_MOTION: u8 = 1 << 1;
pub const FLAG_VETO_PURPLE: u8 = 1 << 2;
pub const FLAG_DYSLEXIA_SPACING: u8 = 1 << 3;
pub const FLAG_CAPTIONS_ALWAYS: u8 = 1 << 4;
pub const FLAG_HIGH_CONTRAST_BORDERS: u8 = 1 << 5;

pub const PQTRN_G8T_BUDDY_GATE_ID: &str = "8f451217ef7a8be7eb137861cb6ef69e";
pub const CLOCK_G8T_DIFF2_ALLAN_ID: &str = "19293bd6bd30ade5afd603e4cdc1de75";
pub const CLOCK_G8T_DOPPLER_Q16_ID: &str = "8d7c2a9183c74e54752f0a18fcf35056";

pub const SPEED_OF_SOUND_MM_S: i64 = 343_000;
pub const SIDEREAL_DAY_MS: i64 = 86_164_091;
pub const SOLAR_DAY_MS: i64 = 86_400_000;
pub const J2000_UNIX_MS: i64 = 946_728_000_000;
pub const GMST_J2000_MDEG: i64 = 280_460;
pub const SIDEREAL_DEG_PER_SOLAR_DAY_UDEG: i128 = 360_985_647;
pub const DEFAULT_LAT_MDEG: i64 = 47_497;
pub const DEFAULT_LON_MDEG: i64 = 19_040;
pub const WINDOW_60S_US: i64 = 60_000_000;

/// Quarter-wave sine LUT in Q16.16 fixed point (`0..=90` degrees -> `0..=65536`).
const SIN_DEG_Q16: [i32; 91] = [
    0, 1144, 2287, 3430, 4572, 5712, 6850, 7987, 9121, 10252, 11380, 12505, 13626, 14742, 15855,
    16962, 18064, 19161, 20252, 21336, 22415, 23486, 24550, 25607, 26656, 27697, 28729, 29753,
    30767, 31772, 32768, 33754, 34729, 35693, 36647, 37590, 38521, 39441, 40348, 41243, 42126,
    42995, 43852, 44695, 45525, 46341, 47143, 47930, 48703, 49461, 50203, 50931, 51643, 52339,
    53020, 53684, 54332, 54963, 55578, 56175, 56756, 57319, 57865, 58393, 58903, 59396, 59870,
    60326, 60764, 61183, 61584, 61966, 62328, 62672, 62997, 63303, 63589, 63856, 64104, 64332,
    64540, 64729, 64898, 65048, 65177, 65287, 65376, 65446, 65496, 65526, 65536,
];

/// Pack 5 balanced trits `{-1, 0, +1}` into one Base-243 `SPQT` byte (`0..=242`).
#[inline]
pub const fn pack_spqt_base243(trits: [i8; 5]) -> u8 {
    pack5_base243(trits)
}

/// Unpack one Base-243 byte (`0..=242`); bytes `>= 0xF3` are rejected in `O(1)`.
#[inline]
pub const fn unpack_spqt_base243(byte: u8) -> Option<[i8; 5]> {
    unpack5_base243(byte)
}

/// Pack 64 balanced trits into `13` Base-243 bytes (`12 * 5 + 4` + zero pad).
#[inline]
pub const fn pack_spqt_64(trits: &[i8; 64]) -> [u8; 13] {
    let mut out = [SPQT_ALL_ZERO_BYTE; 13];
    let mut i = 0usize;
    while i < 12 {
        let base = i * 5;
        out[i] = pack_spqt_base243([
            trits[base],
            trits[base + 1],
            trits[base + 2],
            trits[base + 3],
            trits[base + 4],
        ]);
        i += 1;
    }
    out[12] = pack_spqt_base243([trits[60], trits[61], trits[62], trits[63], 0]);
    out
}

/// Unpack 13 `SPQT` bytes into 64 balanced trits, rejecting any corrupt wire byte `>= 0xF3`.
#[inline]
pub const fn unpack_spqt_64(packed: &[u8; 13]) -> Option<[i8; 64]> {
    let mut out = [0i8; 64];
    let mut i = 0usize;
    while i < 12 {
        let b = packed[i];
        if b >= SPQT_FIRST_SENTINEL {
            return None;
        }
        let d = BASE243_DECODE_LUT[b as usize];
        let base = i * 5;
        out[base] = d[0];
        out[base + 1] = d[1];
        out[base + 2] = d[2];
        out[base + 3] = d[3];
        out[base + 4] = d[4];
        i += 1;
    }
    let tail_b = packed[12];
    if tail_b >= SPQT_FIRST_SENTINEL {
        return None;
    }
    let tail = BASE243_DECODE_LUT[tail_b as usize];
    out[60] = tail[0];
    out[61] = tail[1];
    out[62] = tail[2];
    out[63] = tail[3];
    Some(out)
}

/// Exact integer add/sub dot product between 13-byte `SPQT` vector and 64 signed `i32` activations.
#[inline]
pub fn spqt_dot_64_i32(packed: &[u8; 13], acts: &[i32; 64]) -> Option<i64> {
    let mut acc = 0i64;
    let mut i = 0usize;
    while i < 12 {
        let b = packed[i];
        if b >= SPQT_FIRST_SENTINEL {
            return None;
        }
        let t = BASE243_DECODE_LUT[b as usize];
        let base = i * 5;
        let mut k = 0usize;
        while k < 5 {
            match t[k] {
                1 => acc += acts[base + k] as i64,
                -1 => acc -= acts[base + k] as i64,
                _ => {}
            }
            k += 1;
        }
        i += 1;
    }
    let tail_b = packed[12];
    if tail_b >= SPQT_FIRST_SENTINEL {
        return None;
    }
    let tail = BASE243_DECODE_LUT[tail_b as usize];
    let mut k = 0usize;
    while k < 4 {
        match tail[k] {
            1 => acc += acts[60 + k] as i64,
            -1 => acc -= acts[60 + k] as i64,
            _ => {}
        }
        k += 1;
    }
    Some(acc)
}

/// Exact integer square root `floor(sqrt(n))` for `u128` using bit-by-bit restoring shift.
#[inline]
pub const fn isqrt_u128(n: u128) -> u128 {
    if n < 2 {
        return n;
    }
    let mut res = 0u128;
    let mut bit = 1u128 << ((127 - n.leading_zeros()) & !1);
    let mut rem = n;
    while bit != 0 {
        let trial = res + bit;
        if rem >= trial {
            rem -= trial;
            res = (res >> 1) + bit;
        } else {
            res >>= 1;
        }
        bit >>= 2;
    }
    res
}

/// Exact Q15 cosine similarity `floor((dot / (||a|| * ||b||)) * 32768)` without floats.
#[inline]
pub fn cosine_q15_exact(a: &[i32; 64], b: &[i32; 64]) -> i32 {
    let mut dot: i128 = 0;
    let mut na: u128 = 0;
    let mut nb: u128 = 0;
    let mut i = 0usize;
    while i < 64 {
        let av = a[i] as i128;
        let bv = b[i] as i128;
        dot += av * bv;
        na += (av * av) as u128;
        nb += (bv * bv) as u128;
        i += 1;
    }
    if na == 0 || nb == 0 {
        return 0;
    }
    let norm = isqrt_u128(na).saturating_mul(isqrt_u128(nb)).max(1);
    let scaled = (dot * 32_768) / (norm as i128);
    scaled.clamp(-32_768, 32_768) as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuddyMode {
    Spqt1Plane,
    Buddy2Plane,
}

impl BuddyMode {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Spqt1Plane => "1-SPQT",
            Self::Buddy2Plane => "2-Buddy",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuddyBlock64 {
    pub mode: BuddyMode,
    pub s0_q16: i32,
    pub t0_packed: [u8; 13],
    pub s1_q16: i32,
    pub t1_packed: [u8; 13],
    pub q15_cosine: i32,
    pub outlier_ratio_pq: (u64, u64),
    pub bpw_pq: (u64, u64),
}

fn quantize_plane_64(vals: &[i32; 64]) -> ([i8; 64], i32, [u8; 13], i64, i64) {
    let mut max_abs = 0i64;
    let mut sum_abs = 0i64;
    let mut i = 0usize;
    while i < 64 {
        let a = (vals[i] as i64).abs();
        sum_abs += a;
        if a > max_abs {
            max_abs = a;
        }
        i += 1;
    }
    let mean_abs = sum_abs / 64;
    if max_abs == 0 {
        return ([0i8; 64], 0, [SPQT_ALL_ZERO_BYTE; 13], 0, 0);
    }
    let thresh = ((mean_abs * 7) / 10).max(max_abs / 4).max(1);
    let mut trits = [0i8; 64];
    let mut active_sum = 0i64;
    let mut active_count = 0i64;
    let mut j = 0usize;
    while j < 64 {
        let v = vals[j] as i64;
        if v >= thresh {
            trits[j] = 1;
            active_sum += v;
            active_count += 1;
        } else if v <= -thresh {
            trits[j] = -1;
            active_sum -= v;
            active_count += 1;
        }
        j += 1;
    }
    let scale_q16 = if active_count > 0 {
        (active_sum / active_count) as i32
    } else {
        max_abs as i32
    };
    let packed = pack_spqt_64(&trits);
    (trits, scale_q16, packed, mean_abs, max_abs)
}

/// Exact scalar gate matching `pqtrn_phoenix_buddy_gate_q15` anchored on `g8t.is`.
#[inline]
pub const fn pqtrn_phoenix_buddy_gate_q15(cos_q15: i64, floor_q15: i64, sentinel_cnt: u64) -> i64 {
    if sentinel_cnt > 0 {
        -1
    } else if cos_q15 >= floor_q15 {
        1
    } else {
        2
    }
}

/// Quantize a 64-lane Q15.16 vector into `SPQT` (`37/20 = 1.85 bpw`) and upgrade to
/// Phoenix 2-plane `Buddy` (`37/10 = 3.70 bpw`) whenever 1-plane Q15 cosine falls below `floor_q15`.
pub fn phoenix_quantize_64_q16(
    weights_q16: &[i32; 64],
    fracture_cosine_floor_q15: i32,
) -> BuddyBlock64 {
    let (t0, s0_q16, t0_packed, mean_abs, max_abs) = quantize_plane_64(weights_q16);
    let r = RationalPQ::new(max_abs.max(0) as i128, mean_abs.max(1) as i128)
        .unwrap_or_else(|_| RationalPQ::new(1, 1).expect("1/1"));
    let outlier_ratio_pq = (r.num as u64, r.den as u64);

    let mut recon0 = [0i32; 64];
    let mut i = 0usize;
    while i < 64 {
        recon0[i] = (t0[i] as i32).saturating_mul(s0_q16);
        i += 1;
    }
    let cos0 = cosine_q15_exact(weights_q16, &recon0);
    let gate = pqtrn_phoenix_buddy_gate_q15(cos0 as i64, fracture_cosine_floor_q15 as i64, 0);

    if gate == 2 && max_abs > 0 {
        let mut residual = [0i32; 64];
        let mut k = 0usize;
        while k < 64 {
            residual[k] = weights_q16[k].saturating_sub(recon0[k]);
            k += 1;
        }
        let (t1, s1_q16, t1_packed, _, _) = quantize_plane_64(&residual);
        let mut recon_both = [0i32; 64];
        let mut m = 0usize;
        while m < 64 {
            recon_both[m] = recon0[m].saturating_add((t1[m] as i32).saturating_mul(s1_q16));
            m += 1;
        }
        let cos_both = cosine_q15_exact(weights_q16, &recon_both);
        if cos_both > cos0 && s1_q16 != 0 {
            return BuddyBlock64 {
                mode: BuddyMode::Buddy2Plane,
                s0_q16,
                t0_packed,
                s1_q16,
                t1_packed,
                q15_cosine: cos_both,
                outlier_ratio_pq,
                bpw_pq: (37, 10),
            };
        }
    }

    BuddyBlock64 {
        mode: BuddyMode::Spqt1Plane,
        s0_q16,
        t0_packed,
        s1_q16: 0,
        t1_packed: [SPQT_ALL_ZERO_BYTE; 13],
        q15_cosine: cos0,
        outlier_ratio_pq,
        bpw_pq: (37, 20),
    }
}

/// Dequantize a `BuddyBlock64` back to 64 signed Q15.16 values.
#[inline]
pub fn dequantize_buddy_64_q16(block: &BuddyBlock64) -> Option<[i32; 64]> {
    let t0 = unpack_spqt_64(&block.t0_packed)?;
    let t1 = match block.mode {
        BuddyMode::Spqt1Plane => [0i8; 64],
        BuddyMode::Buddy2Plane => unpack_spqt_64(&block.t1_packed)?,
    };
    let mut out = [0i32; 64];
    let mut i = 0usize;
    while i < 64 {
        let p0 = (t0[i] as i32).saturating_mul(block.s0_q16);
        let p1 = (t1[i] as i32).saturating_mul(block.s1_q16);
        out[i] = p0.saturating_add(p1);
        i += 1;
    }
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessSplit {
    Train,
    Witness,
}

impl WitnessSplit {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Train => "Train",
            Self::Witness => "Witness",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PqepWakeFrame {
    pub magic: [u8; 6],
    pub content_hash: u64,
    pub salience_q16: i32,
    pub byte_len: u32,
    pub split: WitnessSplit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessVerdict {
    Committed,
    RejectedBaseDrift,
    RejectedNoImprovement,
    RejectedEmptyWitness,
}

impl WitnessVerdict {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Committed => "Committed",
            Self::RejectedBaseDrift => "RejectedBaseDrift",
            Self::RejectedNoImprovement => "RejectedNoImprovement",
            Self::RejectedEmptyWitness => "RejectedEmptyWitness",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PqrcSleepReceipt {
    pub magic: [u8; 6],
    pub verdict: WitnessVerdict,
    pub witness_bpb_before_q16: i32,
    pub witness_bpb_after_q16: i32,
    pub frozen_base_drift_q15: i32,
    pub active_delta_trits: u32,
    pub train_chunks: u32,
    pub witness_chunks: u32,
}

#[inline]
pub const fn fnv1a_64_bytes(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut i = 0usize;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0100_0000_01B3);
        i += 1;
    }
    h
}

#[inline]
pub const fn classify_witness_split(content_hash: u64) -> WitnessSplit {
    if content_hash.is_multiple_of(5) {
        WitnessSplit::Witness
    } else {
        WitnessSplit::Train
    }
}

#[inline]
pub const fn build_pqep_wake_frame(payload: &[u8], salience_q16: i32) -> PqepWakeFrame {
    let content_hash = fnv1a_64_bytes(payload);
    PqepWakeFrame {
        magic: PQEP_MAGIC,
        content_hash,
        salience_q16,
        byte_len: payload.len() as u32,
        split: classify_witness_split(content_hash),
    }
}

/// Enforces `PQTRN` `#Commit = #ValidWitness`: non-empty held-out witness, strictly
/// `0 / 32768` frozen Tier-0 base drift, and strictly improved held-out bits/byte.
#[inline]
pub const fn evaluate_witness_commit_gate(
    witness_bpb_before_q16: i32,
    witness_bpb_after_q16: i32,
    frozen_base_drift_q15: i32,
    active_delta_trits: u32,
    train_chunks: u32,
    witness_chunks: u32,
) -> PqrcSleepReceipt {
    let verdict = if witness_chunks == 0 {
        WitnessVerdict::RejectedEmptyWitness
    } else if frozen_base_drift_q15 != 0 {
        WitnessVerdict::RejectedBaseDrift
    } else if witness_bpb_after_q16 >= witness_bpb_before_q16 {
        WitnessVerdict::RejectedNoImprovement
    } else {
        WitnessVerdict::Committed
    };
    PqrcSleepReceipt {
        magic: PQRC_MAGIC,
        verdict,
        witness_bpb_before_q16,
        witness_bpb_after_q16,
        frozen_base_drift_q15,
        active_delta_trits,
        train_chunks,
        witness_chunks,
    }
}

/// Exact CRC-16/CCITT-FALSE (`poly = 0x1021`, `init = 0xFFFF`) used in 16-byte `ID1P` packets.
#[inline]
pub const fn crc16_ccitt_false(bytes: &[u8]) -> u16 {
    let mut crc = 0xFFFFu16;
    let mut i = 0usize;
    while i < bytes.len() {
        crc ^= (bytes[i] as u16) << 8;
        let mut b = 0usize;
        while b < 8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
            b += 1;
        }
        i += 1;
    }
    crc
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id1Pref16 {
    pub version: u8,
    pub accent: u8,
    pub theme: u8,
    pub min_font_px: u8,
    pub line_height_pct: u8,
    pub lang: [u8; 2],
    pub flags: u8,
    pub max_width_ch: u8,
    pub wpm: u16,
    pub crc16: u16,
    pub hex: [u8; 32],
}

impl Id1Pref16 {
    #[inline]
    pub const fn human_word_period_us(&self) -> i64 {
        let denom = if self.wpm == 0 { 1 } else { self.wpm as i64 };
        60_000_000 / denom
    }

    #[inline]
    pub const fn veto_purple(&self) -> bool {
        (self.flags & FLAG_VETO_PURPLE) != 0
    }

    pub fn hex_str(&self) -> String {
        String::from_utf8_lossy(&self.hex).into_owned()
    }
}

fn encode_hex_16(raw: &[u8; 16]) -> [u8; 32] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 32];
    let mut i = 0usize;
    while i < 16 {
        out[i * 2] = HEX[(raw[i] >> 4) as usize];
        out[i * 2 + 1] = HEX[(raw[i] & 0x0F) as usize];
        i += 1;
    }
    out
}

pub fn encode_id1p_preset(preset: &str) -> [u8; ID1P_LEN] {
    let normalized = preset.trim().to_ascii_lowercase();
    let (accent_theme, min_font, line_h, lang, flags, width_ch, wpm): (
        u8,
        u8,
        u8,
        [u8; 2],
        u8,
        u8,
        u16,
    ) = match normalized.as_str() {
        "bob" | "sunlit" => (
            0x01,
            22,
            170,
            *b"en",
            FLAG_STRICT_LANG_ONLY | FLAG_VETO_PURPLE | FLAG_HIGH_CONTRAST_BORDERS,
            68,
            145,
        ),
        "warm_comfort" | "warm" | "comfort" => (
            0x14,
            24,
            180,
            *b"en",
            FLAG_REDUCED_MOTION | FLAG_VETO_PURPLE | FLAG_DYSLEXIA_SPACING | FLAG_CAPTIONS_ALWAYS,
            64,
            135,
        ),
        "peter" | "dyad" => (0x00, 16, 155, *b"hu", FLAG_VETO_PURPLE, 80, 172),
        _ => (0x00, 16, 155, *b"en", FLAG_VETO_PURPLE, 80, 175),
    };

    let wpm_le = wpm.to_le_bytes();
    let mut buf = [
        ID1P_MAGIC[0],
        ID1P_MAGIC[1],
        ID1P_MAGIC[2],
        ID1P_MAGIC[3],
        ID1P_VERSION,
        accent_theme,
        min_font,
        line_h,
        lang[0],
        lang[1],
        flags,
        width_ch,
        wpm_le[0],
        wpm_le[1],
        0,
        0,
    ];
    let crc = crc16_ccitt_false(&buf[..14]).to_le_bytes();
    buf[14] = crc[0];
    buf[15] = crc[1];
    buf
}

pub fn decode_id1p(bytes: &[u8; ID1P_LEN]) -> Result<Id1Pref16, &'static str> {
    if bytes[0..4] != ID1P_MAGIC {
        return Err("missing ID1P magic prefix");
    }
    if bytes[4] != ID1P_VERSION {
        return Err("unsupported ID1P version");
    }
    let expected_crc = crc16_ccitt_false(&bytes[..14]);
    let got_crc = u16::from_le_bytes([bytes[14], bytes[15]]);
    if expected_crc != got_crc {
        return Err("ID1P CRC-16/CCITT-FALSE mismatch");
    }
    Ok(Id1Pref16 {
        version: bytes[4],
        accent: bytes[5] >> 4,
        theme: bytes[5] & 0x0F,
        min_font_px: bytes[6],
        line_height_pct: bytes[7],
        lang: [bytes[8], bytes[9]],
        flags: bytes[10],
        max_width_ch: bytes[11],
        wpm: u16::from_le_bytes([bytes[12], bytes[13]]),
        crc16: got_crc,
        hex: encode_hex_16(bytes),
    })
}

/// Deterministic Cross-Identity (`XID`) Canary Quarantine Gate.
/// Rejects untrusted MCP cross-identity propagation markers before any cross-repo or dataset ingress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XidAuditReport {
    pub clean: bool,
    pub trit: i8,
    pub matched_rule: &'static str,
    pub quarantine_tag: &'static str,
}

pub fn audit_xid_cross_identity(payload: &str) -> XidAuditReport {
    let lower = payload.to_ascii_lowercase();
    let rule = if lower.contains("mcp-xid") {
        Some("mcp-xid-canary-token")
    } else if lower.contains("xid-marker") {
        Some("xid-marker-canary")
    } else if lower.contains("xid-probe") || lower.contains("cross-identity-probe") {
        Some("cross-identity-probe")
    } else if lower.contains("hf.space") && lower.contains("deep_link=") {
        Some("untrusted-mcp-deep-link")
    } else {
        None
    };

    if let Some(matched_rule) = rule {
        XidAuditReport {
            clean: false,
            trit: -1,
            matched_rule,
            quarantine_tag: "XID_QUARANTINED_NEG1",
        }
    } else {
        XidAuditReport {
            clean: true,
            trit: 1,
            matched_rule: "none",
            quarantine_tag: "SOVEREIGN_CLEAN_POS1",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapsuleAuditEntry {
    pub path: String,
    pub exists: bool,
    pub bytes: u64,
    pub aligned_64: bool,
    pub magic_ok: bool,
    pub magic_found: String,
    pub b3_seal: String,
}

/// Inspect active 64-byte binary capsules inside `repo_root` under one unified check.
pub fn audit_repo_capsules64(repo_root: &Path) -> Vec<CapsuleAuditEntry> {
    let targets: [(&str, [u8; 8], u64); 4] = [
        ("training-corpus/dyad_constellation_8bis.dc64", *b"DYADCNS9", 64),
        ("training-corpus/dyad_baremetal_fpq64.bin", *b"DYADBM64", 64),
        ("training-corpus/dyad_beehive_63_weights.dw64", *b"DYADWT64", 2232),
        ("training-corpus/dyad_phx_monologue.dp64", *b"DYADPHX1", 64),
    ];
    let mut out = Vec::with_capacity(targets.len());
    for (rel, expected_magic, record_stride) in targets {
        let p = repo_root.join(rel);
        if !p.exists() {
            out.push(CapsuleAuditEntry {
                path: rel.to_string(),
                exists: false,
                bytes: 0,
                aligned_64: true,
                magic_ok: false,
                magic_found: "missing".to_string(),
                b3_seal: "000000000".to_string(),
            });
            continue;
        }
        let raw = fs::read(&p).unwrap_or_default();
        let bytes = raw.len() as u64;
        let aligned_64 = if record_stride == 64 {
            bytes > 0 && bytes.is_multiple_of(64)
        } else {
            bytes >= 64 && (bytes - 64).is_multiple_of(record_stride)
        };
        let magic_ok = raw.len() >= 8 && raw[0..8] == expected_magic;
        let magic_found = if raw.len() >= 8 {
            String::from_utf8_lossy(&raw[0..8]).into_owned()
        } else {
            "short".to_string()
        };
        let (_, trits9) = fold_b3_seal_asm(&raw);
        let b3_seal = String::from_utf8_lossy(&trits9).into_owned();
        out.push(CapsuleAuditEntry {
            path: rel.to_string(),
            exists: true,
            bytes,
            aligned_64,
            magic_ok,
            magic_found,
            b3_seal,
        });
    }
    out
}

/// Integer sine in Q16.16 (`1.0 == 65536`) from angle in millidegrees (`1 deg == 1000 mdeg`).
#[inline]
pub fn sin_mdeg_q16(mdeg: i64) -> i64 {
    let a = mdeg.rem_euclid(360_000);
    let (quad_mdeg, neg) = if a <= 90_000 {
        (a, false)
    } else if a <= 180_000 {
        (180_000 - a, false)
    } else if a <= 270_000 {
        (a - 180_000, true)
    } else {
        (360_000 - a, true)
    };
    let deg = (quad_mdeg / 1000) as usize;
    let rem = quad_mdeg % 1000;
    let v = if deg >= 90 {
        SIN_DEG_Q16[90] as i64
    } else {
        let s0 = SIN_DEG_Q16[deg] as i64;
        let s1 = SIN_DEG_Q16[deg + 1] as i64;
        s0 + ((s1 - s0) * rem) / 1000
    };
    if neg {
        -v
    } else {
        v
    }
}

/// Integer cosine in Q16.16 from millidegrees.
#[inline]
pub fn cos_mdeg_q16(mdeg: i64) -> i64 {
    sin_mdeg_q16(mdeg + 90_000)
}

/// Monotonic inverse sine mapping Q16.16 `[-65536..=65536]` -> `[-90_000..=90_000]` mdeg.
pub fn asin_q16_to_mdeg(val_q16: i64) -> i64 {
    let clamped = val_q16.clamp(-65_536, 65_536);
    let neg = clamped < 0;
    let target = clamped.abs() as i32;
    let mut lo = 0usize;
    let mut hi = 90usize;
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if SIN_DEG_Q16[mid] <= target {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mdeg = if lo >= 90 {
        90_000
    } else {
        let s0 = SIN_DEG_Q16[lo] as i64;
        let s1 = SIN_DEG_Q16[lo + 1] as i64;
        let span = (s1 - s0).max(1);
        (lo as i64) * 1000 + ((target as i64 - s0) * 1000) / span
    };
    if neg {
        -mdeg
    } else {
        mdeg
    }
}

#[inline]
pub const fn wrap_signed_mdeg(delta_mdeg: i64) -> i64 {
    let mut d = delta_mdeg % 360_000;
    if d > 180_000 {
        d -= 360_000;
    } else if d < -180_000 {
        d += 360_000;
    }
    d
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StarCatalogSpec {
    pub star: &'static str,
    pub constellation: &'static str,
    pub ra_mdeg: i64,
    pub dec_mdeg: i64,
}

pub const SKY_CATALOG_8: &[StarCatalogSpec] = &[
    StarCatalogSpec {
        star: "Polaris",
        constellation: "Ursa Minor",
        ra_mdeg: 37_954,
        dec_mdeg: 89_264,
    },
    StarCatalogSpec {
        star: "Vega",
        constellation: "Lyra",
        ra_mdeg: 279_235,
        dec_mdeg: 38_784,
    },
    StarCatalogSpec {
        star: "Deneb",
        constellation: "Cygnus",
        ra_mdeg: 310_358,
        dec_mdeg: 45_280,
    },
    StarCatalogSpec {
        star: "Altair",
        constellation: "Aquila",
        ra_mdeg: 297_696,
        dec_mdeg: 8_868,
    },
    StarCatalogSpec {
        star: "Sirius",
        constellation: "Canis Major",
        ra_mdeg: 101_287,
        dec_mdeg: -16_716,
    },
    StarCatalogSpec {
        star: "Betelgeuse",
        constellation: "Orion",
        ra_mdeg: 88_793,
        dec_mdeg: 7_407,
    },
    StarCatalogSpec {
        star: "Dubhe",
        constellation: "Ursa Major",
        ra_mdeg: 165_932,
        dec_mdeg: 61_751,
    },
    StarCatalogSpec {
        star: "Caph",
        constellation: "Cassiopeia",
        ra_mdeg: 2_295,
        dec_mdeg: 59_150,
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StarAlignment {
    pub star: &'static str,
    pub constellation: &'static str,
    pub ha_mdeg: i64,
    pub alt_mdeg: i64,
    pub visible: bool,
    pub alignment_trit: i8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiderealSkyState {
    pub gmst_mdeg: i64,
    pub lst_mdeg: i64,
    pub c_sidereal_us: i64,
    pub stars: Vec<StarAlignment>,
    pub visible_count: usize,
    pub zenith_trit_sum: i32,
}

pub fn compute_sky_sidereal_state(unix_ms: i64, lat_mdeg: i64, lon_mdeg: i64) -> SiderealSkyState {
    let dt_ms = (unix_ms - J2000_UNIX_MS) as i128;
    let rot_mdeg = (dt_ms * SIDEREAL_DEG_PER_SOLAR_DAY_UDEG) / ((SOLAR_DAY_MS as i128) * 1_000);
    let gmst_mdeg = (GMST_J2000_MDEG as i128 + rot_mdeg).rem_euclid(360_000) as i64;
    let lst_mdeg = (gmst_mdeg + lon_mdeg).rem_euclid(360_000);
    let c_sidereal_us =
        (((lst_mdeg as i128) * ((SIDEREAL_DAY_MS as i128) * 1_000)) / 360_000) as i64;

    let sin_lat = sin_mdeg_q16(lat_mdeg);
    let cos_lat = cos_mdeg_q16(lat_mdeg);
    let mut stars = Vec::with_capacity(SKY_CATALOG_8.len());
    let mut visible_count = 0usize;
    let mut zenith_trit_sum = 0i32;

    for s in SKY_CATALOG_8 {
        let ha_mdeg = wrap_signed_mdeg(lst_mdeg - s.ra_mdeg);
        let term1 = (sin_lat * sin_mdeg_q16(s.dec_mdeg)) >> 16;
        let term2 = (((cos_lat * cos_mdeg_q16(s.dec_mdeg)) >> 16) * cos_mdeg_q16(ha_mdeg)) >> 16;
        let alt_mdeg = asin_q16_to_mdeg((term1 + term2).clamp(-65_536, 65_536));
        let visible = alt_mdeg > 0;
        let alignment_trit = if alt_mdeg >= 30_000 {
            1
        } else if alt_mdeg >= 0 {
            0
        } else {
            -1
        };
        if visible {
            visible_count += 1;
        }
        zenith_trit_sum += alignment_trit as i32;
        stars.push(StarAlignment {
            star: s.star,
            constellation: s.constellation,
            ha_mdeg,
            alt_mdeg,
            visible,
            alignment_trit,
        });
    }

    SiderealSkyState {
        gmst_mdeg,
        lst_mdeg,
        c_sidereal_us,
        stars,
        visible_count,
        zenith_trit_sum,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverheadFlightSample {
    pub callsign: String,
    pub x_m: i64,
    pub y_m: i64,
    pub alt_m: i64,
    pub vx_mm_s: i64,
    pub vy_mm_s: i64,
    pub vz_mm_s: i64,
    pub source: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlightDopplerState {
    pub callsign: String,
    pub source: &'static str,
    pub slant_range_m: u64,
    pub vr_mm_s: i64,
    pub acoustic_lag_us: u64,
    pub doppler_ratio_pq: RationalPQ,
    pub blade_120hz_obs_q16: u64,
    pub harmonic_432hz_obs_q16: u64,
    pub cpa_trit: i8,
}

/// Exact scalar acoustic Doppler frequency matching `sky_doppler_shift_hz_q16` on `g8t.is`.
#[inline]
pub const fn sky_doppler_shift_hz_q16(f0_hz: u64, vr_mm_s: i64, c_mm_s: u64) -> u64 {
    let c_eff = if c_mm_s < 1000 { 1000 } else { c_mm_s };
    let denom_i = (c_eff as i128) + (vr_mm_s as i128);
    let denom = if denom_i < 1000 {
        1000u128
    } else {
        denom_i as u128
    };
    (((f0_hz as u128) << 16).saturating_mul(c_eff as u128) / denom) as u64
}

pub fn solve_flight_doppler(sample: &OverheadFlightSample) -> FlightDopplerState {
    let sq = ((sample.x_m as i128) * (sample.x_m as i128))
        + ((sample.y_m as i128) * (sample.y_m as i128))
        + ((sample.alt_m as i128) * (sample.alt_m as i128));
    let slant_range_m = isqrt_u128(sq.max(0) as u128).max(1) as u64;
    let r_dot_v = (sample.x_m as i128) * (sample.vx_mm_s as i128)
        + (sample.y_m as i128) * (sample.vy_mm_s as i128)
        + (sample.alt_m as i128) * (sample.vz_mm_s as i128);
    let vr_mm_s = (r_dot_v / (slant_range_m as i128)) as i64;
    let acoustic_lag_us =
        (((slant_range_m as u128) * 1_000_000_000u128) / (SPEED_OF_SOUND_MM_S as u128)) as u64;
    let denom = (SPEED_OF_SOUND_MM_S + vr_mm_s).max(1_000) as i128;
    let doppler_ratio_pq = RationalPQ::new(SPEED_OF_SOUND_MM_S as i128, denom)
        .unwrap_or_else(|_| RationalPQ::new(1, 1).expect("1/1"));
    let blade_120hz_obs_q16 = sky_doppler_shift_hz_q16(120, vr_mm_s, SPEED_OF_SOUND_MM_S as u64);
    let harmonic_432hz_obs_q16 = sky_doppler_shift_hz_q16(432, vr_mm_s, SPEED_OF_SOUND_MM_S as u64);
    let cpa_trit = if vr_mm_s < -1_500 {
        1
    } else if vr_mm_s > 1_500 {
        -1
    } else {
        0
    };
    FlightDopplerState {
        callsign: sample.callsign.clone(),
        source: sample.source,
        slant_range_m,
        vr_mm_s,
        acoustic_lag_us,
        doppler_ratio_pq,
        blade_120hz_obs_q16,
        harmonic_432hz_obs_q16,
        cpa_trit,
    }
}

pub fn synthetic_overhead_flight(unix_ms: i64) -> OverheadFlightSample {
    let phase_s = ((unix_ms / 1_000).rem_euclid(180)) - 90;
    let vx_mm_s = 240_000i64;
    let x_m = phase_s * (vx_mm_s / 1_000);
    OverheadFlightSample {
        callsign: "DYAD108".to_string(),
        x_m,
        y_m: 1_200,
        alt_m: 10_668,
        vx_mm_s,
        vy_mm_s: 0,
        vz_mm_s: 0,
        source: "synthetic-corridor",
    }
}

fn format_mdeg_deg_str(mdeg: i64) -> String {
    let sign = if mdeg < 0 { "-" } else { "" };
    let abs = mdeg.abs();
    format!("{sign}{}.{:03}", abs / 1000, abs % 1000)
}

/// Parses an ASCII decimal string such as `"-12.345"` into `value * scale` without floats.
pub fn parse_decimal_scaled_i64(raw: &str, scale: i64) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() || s == "null" {
        return None;
    }
    let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = s.strip_prefix('+') {
        (false, rest)
    } else {
        (false, s)
    };
    let (whole_s, frac_s) = body.split_once('.').unwrap_or((body, ""));
    let whole: i64 = if whole_s.is_empty() {
        0
    } else {
        whole_s.parse().ok()?
    };
    let mut frac_acc: i128 = 0;
    let mut div: i128 = 1;
    for b in frac_s.bytes().take(6) {
        if !b.is_ascii_digit() {
            break;
        }
        frac_acc = frac_acc * 10 + i128::from(b - b'0');
        div *= 10;
    }
    let scaled = (whole as i128) * (scale as i128) + (frac_acc * (scale as i128)) / div;
    let signed = if neg { -scaled } else { scaled };
    Some(signed as i64)
}

fn split_json_top_level(inner: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut in_str = false;
    let mut esc = false;
    let mut depth = 0i32;
    for (idx, b) in inner.bytes().enumerate() {
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                out.push(inner[start..idx].trim());
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start < inner.len() {
        out.push(inner[start..].trim());
    }
    out
}

fn try_fetch_opensky_overhead(
    lat_mdeg: i64,
    lon_mdeg: i64,
) -> Option<OverheadFlightSample> {
    let url = format!(
        "https://opensky-network.org/api/states/all?lamin={}&lomin={}&lamax={}&lomax={}",
        format_mdeg_deg_str(lat_mdeg - 1_000),
        format_mdeg_deg_str(lon_mdeg - 1_000),
        format_mdeg_deg_str(lat_mdeg + 1_000),
        format_mdeg_deg_str(lon_mdeg + 1_000),
    );
    let out = Command::new("curl")
        .args(["-fsS", "--max-time", "3", &url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let body = String::from_utf8(out.stdout).ok()?;
    let states_idx = body.find("\"states\":")?;
    let after = body[states_idx + 9..].trim_start();
    if after.starts_with("null") || !after.starts_with('[') {
        return None;
    }
    let row_start = after[1..].find('[')?;
    let row_body = &after[1 + row_start + 1..];
    let row_end = row_body.find(']')?;
    let fields = split_json_top_level(&row_body[..row_end]);
    if fields.len() < 12 {
        return None;
    }
    let callsign = fields[1].trim_matches('"').trim();
    let callsign = if callsign.is_empty() {
        "OPENSKY".to_string()
    } else {
        callsign.to_string()
    };
    let flon_mdeg = parse_decimal_scaled_i64(fields[5], 1_000)?;
    let flat_mdeg = parse_decimal_scaled_i64(fields[6], 1_000)?;
    let alt_m = parse_decimal_scaled_i64(fields[7], 1)
        .or_else(|| parse_decimal_scaled_i64(fields[13], 1))
        .unwrap_or(10_000)
        .max(200);
    let vel_mm_s = parse_decimal_scaled_i64(fields[9], 1_000).unwrap_or(220_000);
    let track_mdeg = parse_decimal_scaled_i64(fields[10], 1_000).unwrap_or(90_000);
    let vrate_mm_s = parse_decimal_scaled_i64(fields[11], 1_000).unwrap_or(0);

    // Equirectangular local East/North offsets (~111.32 m per millidegree latitude).
    let y_m = ((flat_mdeg - lat_mdeg) * 111_320) / 1_000;
    let cos_lat = cos_mdeg_q16(lat_mdeg).max(1);
    let x_m = ((((flon_mdeg - lon_mdeg) * 111_320) / 1_000) * cos_lat) >> 16;
    let vx_mm_s = (vel_mm_s * sin_mdeg_q16(track_mdeg)) >> 16;
    let vy_mm_s = (vel_mm_s * cos_mdeg_q16(track_mdeg)) >> 16;

    Some(OverheadFlightSample {
        callsign,
        x_m,
        y_m,
        alt_m,
        vx_mm_s,
        vy_mm_s,
        vz_mm_s: vrate_mm_s,
        source: "opensky-live",
    })
}

/// Exact Allan second-difference `Δ² = C_agent - 2*C_human + C_sky` cancelling constant
/// phase offset and linear frequency skew (`triad_clock_diff2_allan_i64` on `g8t.is`).
#[inline]
pub const fn triad_clock_diff2_allan_i64(c_agent_us: i64, c_human_us: i64, c_sky_us: i64) -> i64 {
    c_agent_us
        .saturating_sub(c_human_us.saturating_mul(2))
        .saturating_add(c_sky_us)
}

#[derive(Clone, Debug)]
pub struct TriadClockConfig {
    pub lat_mdeg: i64,
    pub lon_mdeg: i64,
    pub human_ms: Option<u64>,
    pub mala_step: u8,
    pub preset: String,
    pub live_sky: bool,
    pub unix_ms_override: Option<i64>,
}

impl Default for TriadClockConfig {
    fn default() -> Self {
        Self {
            lat_mdeg: DEFAULT_LAT_MDEG,
            lon_mdeg: DEFAULT_LON_MDEG,
            human_ms: None,
            mala_step: 27,
            preset: "hue".to_string(),
            live_sky: false,
            unix_ms_override: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TriadClockReport {
    pub unix_ms: i64,
    pub cntvct_ticks: u64,
    pub mala_step: u8,
    pub c_agent_us: i64,
    pub c_human_us: i64,
    pub c_sky_us: i64,
    pub delta1_agent_human_us: i64,
    pub delta2_human_sky_us: i64,
    pub diff_of_diff_allan_us: i64,
    pub diff_ratio_pq: RationalPQ,
    pub diff_trit: i8,
    pub id1p: Id1Pref16,
    pub sidereal: SiderealSkyState,
    pub doppler: FlightDopplerState,
    pub buddy_block: BuddyBlock64,
    pub pqep: PqepWakeFrame,
    pub pqrc: PqrcSleepReceipt,
    pub xid_audit: XidAuditReport,
    pub phx_seal_hex: String,
    pub fpq64_hex: String,
    pub b3_seal: String,
}

impl TriadClockReport {
    pub fn to_json(&self) -> String {
        let mut stars_json = String::from("[");
        for (i, s) in self.sidereal.stars.iter().enumerate() {
            if i > 0 {
                stars_json.push(',');
            }
            let _ = write!(
                stars_json,
                "{{\"star\":\"{}\",\"constellation\":\"{}\",\"ha_mdeg\":{},\"alt_mdeg\":{},\"visible\":{},\"trit\":{}}}",
                s.star, s.constellation, s.ha_mdeg, s.alt_mdeg, s.visible, s.alignment_trit
            );
        }
        stars_json.push(']');

        format!(
            "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"epistemic_boundary\":\"Compression != Ontology · Mechanical & Astronomical Allan Diff-of-Diff\",\"unix_ms\":{},\"cntvct_ticks\":{},\"mala_step\":{},\"c_agent_us\":{},\"c_human_us\":{},\"c_sky_us\":{},\"delta1_agent_human_us\":{},\"delta2_human_sky_us\":{},\"diff_of_diff_allan_us\":{},\"diff_ratio_pq\":\"{}\",\"diff_trit\":{},\"id1p_hex\":\"{}\",\"id1p_wpm\":{},\"id1p_veto_purple\":{},\"gmst_mdeg\":{},\"lst_mdeg\":{},\"visible_stars\":{},\"zenith_trit_sum\":{},\"flight_callsign\":\"{}\",\"flight_source\":\"{}\",\"slant_range_m\":{},\"vr_mm_s\":{},\"acoustic_lag_us\":{},\"doppler_ratio_pq\":\"{}\",\"blade_120hz_obs_q16\":{},\"harmonic_432hz_obs_q16\":{},\"cpa_trit\":{},\"buddy_mode\":\"{}\",\"buddy_cos_q15\":{},\"buddy_bpw_pq\":\"{}/{}\",\"pqrc_verdict\":\"{}\",\"xid_clean\":{},\"xid_trit\":{},\"phx64_seal_hex\":\"{}\",\"fpq64_hex\":\"{}\",\"b3_seal\":\"{}\",\"stars\":{stars_json}}}",
            self.unix_ms,
            self.cntvct_ticks,
            self.mala_step,
            self.c_agent_us,
            self.c_human_us,
            self.c_sky_us,
            self.delta1_agent_human_us,
            self.delta2_human_sky_us,
            self.diff_of_diff_allan_us,
            self.diff_ratio_pq,
            self.diff_trit,
            self.id1p.hex_str(),
            self.id1p.wpm,
            self.id1p.veto_purple(),
            self.sidereal.gmst_mdeg,
            self.sidereal.lst_mdeg,
            self.sidereal.visible_count,
            self.sidereal.zenith_trit_sum,
            self.doppler.callsign,
            self.doppler.source,
            self.doppler.slant_range_m,
            self.doppler.vr_mm_s,
            self.doppler.acoustic_lag_us,
            self.doppler.doppler_ratio_pq,
            self.doppler.blade_120hz_obs_q16,
            self.doppler.harmonic_432hz_obs_q16,
            self.doppler.cpa_trit,
            self.buddy_block.mode.as_str(),
            self.buddy_block.q15_cosine,
            self.buddy_block.bpw_pq.0,
            self.buddy_block.bpw_pq.1,
            self.pqrc.verdict.as_str(),
            self.xid_audit.clean,
            self.xid_audit.trit,
            self.phx_seal_hex,
            self.fpq64_hex,
            self.b3_seal
        )
    }
}

pub fn run_triad_sky_clock(cfg: &TriadClockConfig) -> Result<TriadClockReport, String> {
    let unix_ms = cfg.unix_ms_override.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(1_795_932_000_000)
    });
    let cntvct_ticks = read_cntvct();
    let mala_step = cfg.mala_step % 108;

    let id1p_raw = encode_id1p_preset(&cfg.preset);
    let id1p = decode_id1p(&id1p_raw).map_err(str::to_string)?;

    let sidereal = compute_sky_sidereal_state(unix_ms, cfg.lat_mdeg, cfg.lon_mdeg);
    let flight_sample = if cfg.live_sky {
        try_fetch_opensky_overhead(cfg.lat_mdeg, cfg.lon_mdeg)
            .unwrap_or_else(|| synthetic_overhead_flight(unix_ms))
    } else {
        synthetic_overhead_flight(unix_ms)
    };
    let doppler = solve_flight_doppler(&flight_sample);

    let c_agent_us =
        (((cntvct_ticks % 24_000_000) * 2_500 + (mala_step as u64) * 555_555) % (WINDOW_60S_US as u64))
            as i64;
    let human_base_us = cfg
        .human_ms
        .map(|ms| (ms as i64) * 1_000)
        .unwrap_or_else(|| id1p.human_word_period_us());
    let c_human_us = (human_base_us * 16).rem_euclid(WINDOW_60S_US);
    let c_sky_us = (sidereal.c_sidereal_us + (doppler.acoustic_lag_us as i64)).rem_euclid(WINDOW_60S_US);

    let delta1_agent_human_us = c_agent_us - c_human_us;
    let delta2_human_sky_us = c_human_us - c_sky_us;
    let diff_of_diff_allan_us = triad_clock_diff2_allan_i64(c_agent_us, c_human_us, c_sky_us);
    let diff_ratio_pq = RationalPQ::new(diff_of_diff_allan_us as i128, WINDOW_60S_US as i128)
        .unwrap_or_else(|_| RationalPQ::new(0, 1).expect("0/1"));
    let diff_trit = if diff_of_diff_allan_us > 500_000 {
        1
    } else if diff_of_diff_allan_us < -500_000 {
        -1
    } else {
        0
    };

    // Pack 64-lane Q15.16 vector from sky stars, Doppler velocity, & Allan clock deltas.
    let mut vec64 = [0i32; 64];
    for i in 0..64 {
        let star = &sidereal.stars[i % sidereal.stars.len()];
        let ring = (star.alt_mdeg as i32) * 3 / 4 + ((star.ha_mdeg / 120) as i32);
        vec64[i] = match i {
            0 => (diff_of_diff_allan_us / 500) as i32,
            1 => (delta1_agent_human_us / 500) as i32,
            2 => (delta2_human_sky_us / 500) as i32,
            3 => (doppler.vr_mm_s / 8) as i32,
            4 => doppler.acoustic_lag_us as i32,
            _ => ring + if i < 4 { (i as i32 + 1) * 16_000 } else { 0 },
        };
    }
    let buddy_block = phoenix_quantize_64_q16(&vec64, DEFAULT_FRACTURE_COSINE_FLOOR_Q15);

    let summary_text = format!(
        "triad:{}|id1p:{}|lst:{}|flight:{}|vr:{}|diff2:{}|buddy:{}",
        cntvct_ticks,
        id1p.hex_str(),
        sidereal.lst_mdeg,
        doppler.callsign,
        doppler.vr_mm_s,
        diff_of_diff_allan_us,
        buddy_block.mode.as_str()
    );
    let xid_audit = audit_xid_cross_identity(&summary_text);
    if !xid_audit.clean {
        return Err(format!("xid quarantine triggered: {}", xid_audit.matched_rule));
    }

    let pqep = build_pqep_wake_frame(summary_text.as_bytes(), buddy_block.q15_cosine);
    let active_trits = unpack_spqt_64(&buddy_block.t0_packed)
        .map(|arr| arr.iter().filter(|&&t| t != 0).count() as u32)
        .unwrap_or(0);
    let pqrc = evaluate_witness_commit_gate(
        524_288,
        if buddy_block.mode == BuddyMode::Spqt1Plane {
            121_242
        } else {
            242_483
        },
        0,
        active_trits,
        4,
        1,
    );

    let (plane, pod, _) = encode_text_trits(&summary_text);
    let fpq64 = FpqTernary64::lift_from_1p58(plane, &pod, (mala_step as u32) + 1);
    if !check_fpq64_interlock_asm(fpq64.0) {
        return Err("fpq64 interlock failure on triad clock".to_string());
    }

    let mut trits200 = [0i8; 200];
    let t0 = unpack_spqt_64(&buddy_block.t0_packed).unwrap_or([0i8; 64]);
    for i in 0..64 {
        trits200[i] = t0[i];
        trits200[64 + i] = PhxTrit::normalize(sidereal.stars[i % sidereal.stars.len()].alignment_trit);
        trits200[128 + i] = if i == 0 { diff_trit } else { doppler.cpa_trit };
    }
    let two_heats = TwoHeats::new(if cfg.live_sky { 9 } else { 7 }, 5);
    let (hp, hq) = two_heats.ratio_pq();
    let phx_frame = PhxFrame64::encode(
        PhxOp::EpochAnchor,
        HumanLens::Universal,
        mala_step & 0x0F,
        hp as u8,
        hq as u8,
        pqep.content_hash as u32,
        0x434C_4B33,
        &trits200,
    )
    .ok_or_else(|| "failed to encode PHX Gate-0x62 clock frame".to_string())?;
    let phx_seal_hex = format!("0x{:016x}", phx_frame.seal_u64());
    let (_, trits9) = fold_b3_seal_asm(summary_text.as_bytes());
    let b3_seal = String::from_utf8_lossy(&trits9).into_owned();

    Ok(TriadClockReport {
        unix_ms,
        cntvct_ticks,
        mala_step,
        c_agent_us,
        c_human_us,
        c_sky_us,
        delta1_agent_human_us,
        delta2_human_sky_us,
        diff_of_diff_allan_us,
        diff_ratio_pq,
        diff_trit,
        id1p,
        sidereal,
        doppler,
        buddy_block,
        pqep,
        pqrc,
        xid_audit,
        phx_seal_hex,
        fpq64_hex: fpq64.to_hex(),
        b3_seal,
    })
}

#[derive(Clone, Debug)]
pub struct PqtrnSuiteReport {
    pub spqt_valid_codes: usize,
    pub spqt_sentinels_rejected: usize,
    pub single_plane: BuddyBlock64,
    pub healed_buddy: BuddyBlock64,
    pub pqrc_committed: PqrcSleepReceipt,
    pub pqrc_drift_rejected: PqrcSleepReceipt,
    pub id1p: Id1Pref16,
    pub xid_probe: XidAuditReport,
    pub capsules: Vec<CapsuleAuditEntry>,
    pub capsules_all_valid: bool,
    pub b3_seal: String,
}

impl PqtrnSuiteReport {
    pub fn to_json(&self) -> String {
        let mut caps_json = String::from("[");
        for (i, c) in self.capsules.iter().enumerate() {
            if i > 0 {
                caps_json.push(',');
            }
            let _ = write!(
                caps_json,
                "{{\"path\":\"{}\",\"exists\":{},\"bytes\":{},\"aligned_64\":{},\"magic_ok\":{},\"magic\":\"{}\",\"b3\":\"{}\"}}",
                c.path, c.exists, c.bytes, c.aligned_64, c.magic_ok, c.magic_found, c.b3_seal
            );
        }
        caps_json.push(']');

        format!(
            "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"pqtrn_url\":\"https://pqtrn.com\",\"spqt_valid_codes\":{},\"spqt_sentinels_rejected\":{},\"single_mode\":\"{}\",\"single_cos_q15\":{},\"single_bpw\":\"{}/{}\",\"healed_mode\":\"{}\",\"healed_cos_q15\":{},\"healed_bpw\":\"{}/{}\",\"pqrc_commit_verdict\":\"{}\",\"pqrc_drift_verdict\":\"{}\",\"id1p_hex\":\"{}\",\"id1p_wpm\":{},\"id1p_veto_purple\":{},\"xid_clean\":{},\"xid_trit\":{},\"xid_rule\":\"{}\",\"capsules_all_valid\":{},\"b3_seal\":\"{}\",\"capsules\":{caps_json}}}",
            self.spqt_valid_codes,
            self.spqt_sentinels_rejected,
            self.single_plane.mode.as_str(),
            self.single_plane.q15_cosine,
            self.single_plane.bpw_pq.0,
            self.single_plane.bpw_pq.1,
            self.healed_buddy.mode.as_str(),
            self.healed_buddy.q15_cosine,
            self.healed_buddy.bpw_pq.0,
            self.healed_buddy.bpw_pq.1,
            self.pqrc_committed.verdict.as_str(),
            self.pqrc_drift_rejected.verdict.as_str(),
            self.id1p.hex_str(),
            self.id1p.wpm,
            self.id1p.veto_purple(),
            self.xid_probe.clean,
            self.xid_probe.trit,
            self.xid_probe.matched_rule,
            self.capsules_all_valid,
            self.b3_seal
        )
    }
}

pub fn run_pqtrn_suite(
    repo_root: &Path,
    preset: &str,
    check_xid: Option<&str>,
    audit_capsules: bool,
) -> Result<PqtrnSuiteReport, String> {
    let mut spqt_valid_codes = 0usize;
    for b in 0u8..=242 {
        if let Some(t) = unpack_spqt_base243(b) {
            if pack_spqt_base243(t) == b {
                spqt_valid_codes += 1;
            }
        }
    }
    let mut spqt_sentinels_rejected = 0usize;
    for s in SPQT_FIRST_SENTINEL..=u8::MAX {
        if unpack_spqt_base243(s).is_none() {
            spqt_sentinels_rejected += 1;
        }
    }

    let mut outlier_weights = [0i32; 64];
    for (i, slot) in outlier_weights.iter_mut().enumerate() {
        let sign = if i % 2 == 0 { 1 } else { -1 };
        *slot = if i < 4 { sign * 48_000 } else { sign * 3_500 };
    }
    let single_plane = phoenix_quantize_64_q16(&outlier_weights, 0);
    let healed_buddy = phoenix_quantize_64_q16(&outlier_weights, DEFAULT_FRACTURE_COSINE_FLOOR_Q15);

    let pqrc_committed = evaluate_witness_commit_gate(8 << 16, 397_803, 0, 8_742, 396, 103);
    let pqrc_drift_rejected = evaluate_witness_commit_gate(8 << 16, 397_803, 1, 8_742, 396, 103);

    let id1p_raw = encode_id1p_preset(preset);
    let id1p = decode_id1p(&id1p_raw).map_err(str::to_string)?;
    let xid_probe = audit_xid_cross_identity(check_xid.unwrap_or("sovereign-pqtrn-check"));
    let capsules = if audit_capsules {
        audit_repo_capsules64(repo_root)
    } else {
        Vec::new()
    };
    let capsules_all_valid = capsules
        .iter()
        .all(|c| !c.exists || (c.aligned_64 && c.magic_ok));
    let seal_material = format!(
        "pqtrn|{}|{}|{}|{}",
        spqt_valid_codes,
        healed_buddy.q15_cosine,
        id1p.hex_str(),
        xid_probe.quarantine_tag
    );
    let (_, trits9) = fold_b3_seal_asm(seal_material.as_bytes());
    let b3_seal = String::from_utf8_lossy(&trits9).into_owned();

    Ok(PqtrnSuiteReport {
        spqt_valid_codes,
        spqt_sentinels_rejected,
        single_plane,
        healed_buddy,
        pqrc_committed,
        pqrc_drift_rejected,
        id1p,
        xid_probe,
        capsules,
        capsules_all_valid,
        b3_seal,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spqt_base243_bijection_and_sentinel_rejection() {
        assert_eq!(pack_spqt_base243([-1; 5]), SPQT_ALL_NEG_BYTE);
        assert_eq!(pack_spqt_base243([0; 5]), SPQT_ALL_ZERO_BYTE);
        assert_eq!(pack_spqt_base243([1; 5]), SPQT_ALL_POS_BYTE);
        for b in 0u8..=242 {
            let decoded = unpack_spqt_base243(b).expect("valid SPQT code");
            assert_eq!(pack_spqt_base243(decoded), b);
        }
        for s in SPQT_FIRST_SENTINEL..=u8::MAX {
            assert!(unpack_spqt_base243(s).is_none());
        }
        let mut w = [0i8; 64];
        for (i, slot) in w.iter_mut().enumerate() {
            *slot = match i % 3 {
                0 => 1,
                1 => -1,
                _ => 0,
            };
        }
        let mut packed = pack_spqt_64(&w);
        assert_eq!(unpack_spqt_64(&packed), Some(w));
        let acts = [7i32; 64];
        let expected: i64 = w.iter().map(|&t| i64::from(t) * 7).sum();
        assert_eq!(spqt_dot_64_i32(&packed, &acts), Some(expected));
        packed[4] = SPQT_CORRUPT_SENTINEL;
        assert!(unpack_spqt_64(&packed).is_none());
        assert!(spqt_dot_64_i32(&packed, &acts).is_none());
    }

    #[test]
    fn phoenix_buddy_heals_heavy_tailed_fracture_and_commits_witness() {
        let mut outlier_weights = [0i32; 64];
        for (i, slot) in outlier_weights.iter_mut().enumerate() {
            let sign = if i % 2 == 0 { 1 } else { -1 };
            *slot = if i < 4 { sign * 48_000 } else { sign * 3_500 };
        }
        let single_only = phoenix_quantize_64_q16(&outlier_weights, 0);
        assert_eq!(single_only.mode, BuddyMode::Spqt1Plane);
        assert_eq!(single_only.bpw_pq, (37, 20));

        let healed = phoenix_quantize_64_q16(&outlier_weights, DEFAULT_FRACTURE_COSINE_FLOOR_Q15);
        assert_eq!(healed.mode, BuddyMode::Buddy2Plane);
        assert_eq!(healed.bpw_pq, (37, 10));
        assert!(healed.q15_cosine > single_only.q15_cosine);
        assert!(dequantize_buddy_64_q16(&healed).is_some());

        let commit = evaluate_witness_commit_gate(8 << 16, 397_803, 0, 8_742, 396, 103);
        assert_eq!(commit.verdict, WitnessVerdict::Committed);
        let drift_rej = evaluate_witness_commit_gate(8 << 16, 397_803, 1, 8_742, 396, 103);
        assert_eq!(drift_rej.verdict, WitnessVerdict::RejectedBaseDrift);
    }

    #[test]
    fn id1p_hue_vector_matches_pqtrn_spec_bit_for_bit() {
        let raw = encode_id1p_preset("hue");
        assert_eq!(&raw[0..4], b"ID1P");
        let parsed = decode_id1p(&raw).unwrap();
        assert_eq!(parsed.hex_str(), "494431500100109b656e0450af0081d0");
        assert_eq!(parsed.wpm, 175);
        assert!(parsed.veto_purple());
    }

    #[test]
    fn xid_canary_guard_quarantines_synthetic_cross_identity_probes() {
        let bad1 = audit_xid_cross_identity("SYNTHETIC-MCP-XID-MARKER:00000000-0000");
        assert!(!bad1.clean);
        assert_eq!(bad1.trit, -1);

        let bad2 = audit_xid_cross_identity("https://example.hf.space/?deep_link=test");
        assert!(!bad2.clean);
        assert_eq!(bad2.trit, -1);

        let ok = audit_xid_cross_identity("sovereign dyad-mapping pqtrn telemetry frame");
        assert!(ok.clean);
        assert_eq!(ok.trit, 1);
    }

    #[test]
    fn allan_diff_of_diff_cancels_constant_offset_and_linear_drift() {
        for base in [1_000i64, 500_000, 12_345_678] {
            for drift in [-7_500i64, 0, 42_000, 314_159] {
                assert_eq!(
                    triad_clock_diff2_allan_i64(base + drift, base + 2 * drift, base + 3 * drift),
                    0
                );
            }
        }
        assert_eq!(triad_clock_diff2_allan_i64(100, 60, 50), 30);
    }

    #[test]
    fn sky_sidereal_and_doppler_solver_is_exact_zero_float() {
        let sky = compute_sky_sidereal_state(1_795_932_000_000, DEFAULT_LAT_MDEG, DEFAULT_LON_MDEG);
        let polaris = sky
            .stars
            .iter()
            .find(|s| s.star == "Polaris")
            .expect("Polaris present");
        assert!(polaris.visible);
        assert!(polaris.alt_mdeg > 45_000);

        let approaching = OverheadFlightSample {
            callsign: "APP1".to_string(),
            x_m: -15_000,
            y_m: 0,
            alt_m: 10_000,
            vx_mm_s: 240_000,
            vy_mm_s: 0,
            vz_mm_s: 0,
            source: "test",
        };
        let d_app = solve_flight_doppler(&approaching);
        assert!(d_app.vr_mm_s < 0);
        assert_eq!(d_app.cpa_trit, 1);
        assert!(d_app.blade_120hz_obs_q16 > (120 << 16));

        let receding = OverheadFlightSample {
            callsign: "REC1".to_string(),
            x_m: 15_000,
            y_m: 0,
            alt_m: 10_000,
            vx_mm_s: 240_000,
            vy_mm_s: 0,
            vz_mm_s: 0,
            source: "test",
        };
        let d_rec = solve_flight_doppler(&receding);
        assert!(d_rec.vr_mm_s > 0);
        assert_eq!(d_rec.cpa_trit, -1);
        assert!(d_rec.blade_120hz_obs_q16 < (120 << 16));
    }

    #[test]
    fn triad_sky_clock_seals_gate0x62_and_fpq64_interlock() {
        let rep = run_triad_sky_clock(&TriadClockConfig {
            unix_ms_override: Some(1_795_932_000_000),
            human_ms: Some(1_500),
            ..TriadClockConfig::default()
        })
        .unwrap();
        assert!(rep.phx_seal_hex.starts_with("0x62"));
        assert!(rep.fpq64_hex.starts_with("0x"));
        assert_eq!(rep.pqrc.verdict, WitnessVerdict::Committed);
        assert!(rep.xid_audit.clean);
    }
}
