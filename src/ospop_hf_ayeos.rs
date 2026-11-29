//! Unified zero-float integration for:
//! 1. Omnispherepop `v1.8.0+` (`pqm_scale_rne_i64`, Any-Rate 2-plane `3.2 bpw`, Base-243 pack5,
//!    radix-8 FWHT, Depth-Aware Split-Band DWM `alpha <= 6.0` fail-closed gate, LoopKit ratchet)
//! 2. Hugging Face `eightb` + `PeetPedro` sovereign artifact ledger (`79` repos, `62,439+` dl) &
//!    `eightb-train` `64B@0x62` exact integer Lloyd-Max `p/q` weight-deck seal
//! 3. `ayeOS` family (`AYEM158\0` branchless 2-bit trits, `AYEEQ4G\0` zero-shuffle `Q4_G64`,
//!    `MLX-QUANT v3.0.0-alpha.4` TQIR Base-243, `ayeos-mcp v0.4.18`, `ayefire-family-hub`)
//! 4. Turnkey Split-Sanctuary `peter.lodri@gmail.com` Takeout/Gemini ingester (`dyad takeout`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::{check_fpq64_interlock_asm, fold_b3_seal_asm, ZENO_BASIS};
use crate::beehive_router::FpqTernary64;
use crate::constellation_compress::{
    classify_trit_int, pack_dyadcap1_preview, scrub_flyxion_pii,
};
use crate::dyadic::RationalPQ;
use crate::ternary_model::encode_text_trits;
use crate::training_corpus::BAREMETAL_MAGIC;
use crate::ultra_wire::{extract_json_scalar, LOVE_SEAL};

pub const AYEOS_MATRIX_MAGIC: [u8; 8] = *b"AYEM158\0";
pub const AYEOS_EMBED_MAGIC: [u8; 8] = *b"AYEEQ4G\0";
pub const HF_PEETPEDRO_MODELS: u32 = 41;
pub const HF_PEETPEDRO_DATASETS: u32 = 12;
pub const HF_PEETPEDRO_SPACES: u32 = 22;
pub const HF_EIGHTB_MODELS: u32 = 3;
pub const HF_EIGHTB_DATASETS: u32 = 4;
pub const HF_TOTAL_REPOS: u32 =
    HF_PEETPEDRO_MODELS + HF_PEETPEDRO_DATASETS + HF_PEETPEDRO_SPACES + HF_EIGHTB_MODELS + HF_EIGHTB_DATASETS;
pub const HF_TOTAL_DOWNLOADS: u64 = 62_439;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HfArtifactSpec {
    pub repo_id: &'static str,
    pub org: &'static str,
    pub kind: &'static str,
    pub downloads: u64,
    pub likes: u32,
    pub updated_date: &'static str,
    pub role: &'static str,
}

pub const HF_SOVEREIGN_ARTIFACTS: &[HfArtifactSpec] = &[
    HfArtifactSpec {
        repo_id: "eightb/ultradogfood-unified",
        org: "eightb",
        kind: "dataset",
        downloads: 0,
        likes: 0,
        updated_date: "2026-11-28",
        role: "SOTA 20-col ZSTD Parquet unified corpus (67,495 rows across default, mandala_optical_lora, phx_monologue [95], kernel_sec_reasoning)",
    },
    HfArtifactSpec {
        repo_id: "eightb/omni-2026-kernel-sec-reasoning-blend",
        org: "eightb",
        kind: "dataset",
        downloads: 0,
        likes: 0,
        updated_date: "2026-11-28",
        role: "28,096-row kernel security & systems zero-fluff reasoning blend mirrored into ultradogfood-unified",
    },
    HfArtifactSpec {
        repo_id: "eightb/omnispherepop-benchmarks",
        org: "eightb",
        kind: "dataset",
        downloads: 34,
        likes: 0,
        updated_date: "2026-11-28",
        role: "Omnispherepop 1.58b RLVR, s3-maze MARL, RCO 2.80 bpw & Any-Rate patches",
    },
    HfArtifactSpec {
        repo_id: "eightb/nostd-rust-coder-ternary-engram-v1",
        org: "eightb",
        kind: "model",
        downloads: 211,
        likes: 0,
        updated_date: "2026-11-27",
        role: "b1.58 no_std Rust coder ternary engram model",
    },
    HfArtifactSpec {
        repo_id: "eightb/smart-tree",
        org: "eightb",
        kind: "model",
        downloads: 0,
        likes: 0,
        updated_date: "2026-11-28",
        role: "Smart-Tree Rust ternary quantization companion artifact",
    },
    HfArtifactSpec {
        repo_id: "eightb/profile",
        org: "eightb",
        kind: "model",
        downloads: 0,
        likes: 0,
        updated_date: "2026-11-27",
        role: "8b-is Hugging Face org profile & sovereign manifest",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/omnispherepop-grpo-lab",
        org: "PeetPedro",
        kind: "model",
        downloads: 0,
        likes: 0,
        updated_date: "2026-11-28",
        role: "Qwen3 1.58b GRPO/RLVR & Test-Time Training lab checkpoints",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/foundation64k-v5-muad-dib",
        org: "PeetPedro",
        kind: "model",
        downloads: 85,
        likes: 0,
        updated_date: "2026-11-27",
        role: "Llama-3.2 64K foundation GGUF/MLX on-device sovereign checkpoint",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/ultrawhale-dogfood",
        org: "PeetPedro",
        kind: "dataset",
        downloads: 41371,
        likes: 15,
        updated_date: "2026-11-25",
        role: "Primary sovereign dogfood corpus (doi:10.57967/hf/9991)",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/ultradogfood-unified",
        org: "PeetPedro",
        kind: "dataset",
        downloads: 200,
        likes: 1,
        updated_date: "2026-11-20",
        role: "Unified parquet distillation & multi-agent dogfood traces",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1",
        org: "PeetPedro",
        kind: "model",
        downloads: 633,
        likes: 0,
        updated_date: "2026-11-18",
        role: "27B ColdFusion Heretic lineage target for eightb-train A6000 p/q seal",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra",
        org: "PeetPedro",
        kind: "model",
        downloads: 1599,
        likes: 0,
        updated_date: "2026-11-09",
        role: "8B abliterated + kompress-ultra checkpoint",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/cogitoergosumma-corpus",
        org: "PeetPedro",
        kind: "dataset",
        downloads: 13206,
        likes: 2,
        updated_date: "2026-10-25",
        role: "Multi-million sample reasoning corpus (MIT)",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/voice-finetuning",
        org: "PeetPedro",
        kind: "dataset",
        downloads: 2123,
        likes: 0,
        updated_date: "2026-11-09",
        role: "TTS + audio-to-audio RL voice finetuning traces",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/music-quant-signs",
        org: "PeetPedro",
        kind: "dataset",
        downloads: 2089,
        likes: 0,
        updated_date: "2026-11-09",
        role: "8b-is musical & quantized symbolic signs dataset",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/aurora-8b-voice-burn-rl",
        org: "PeetPedro",
        kind: "model",
        downloads: 0,
        likes: 1,
        updated_date: "2026-11-01",
        role: "Pure-Rust Burn TTS + GRPO voice model",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/quantal-classroom-1.6",
        org: "PeetPedro",
        kind: "model",
        downloads: 182,
        likes: 1,
        updated_date: "2026-10-25",
        role: "1.6B MLX ternary classroom model",
    },
    HfArtifactSpec {
        repo_id: "PeetPedro/1bit-llm-mesh",
        org: "PeetPedro",
        kind: "space",
        downloads: 0,
        likes: 0,
        updated_date: "2026-10-25",
        role: "Interactive 1-bit BitNet ternary mesh demo Space",
    },
];

/// Exact zero-float base-`2^24` two-limb Euclidean division with round-to-nearest ties-to-even (RNE).
/// Mirrors `omnispherepop/crates/ospop-core/src/pqm.rs::pqm_scale_rne_i64` bit-for-bit.
#[inline]
pub fn ospop_pqm_scale_rne_i64(acc: i64, p: i64, q: i64, m: i64) -> i64 {
    if acc == 0 || p <= 0 || q <= 0 {
        return 0;
    }
    let neg = acc < 0;
    let a = acc.unsigned_abs() as i64;
    let a_hi = a >> 24;
    let a_lo = a & 0xFF_FFFF;

    let hi_p = a_hi.wrapping_mul(p);
    let lo_p = a_lo.wrapping_mul(p);
    let q_hi = hi_p / q;
    let r_hi = hi_p - q_hi * q;
    let mid = (r_hi << 24) + lo_p;
    let q_lo = mid / q;
    let rem = mid - q_lo * q;

    let q_hi_n = q_hi + (q_lo >> 24);
    let q_lo_n = q_lo & 0xFF_FFFF;

    let res = if m == 0 {
        let val = (q_hi_n << 24) + q_lo_n;
        let twice_r = rem << 1;
        let ru = (twice_r > q) || (twice_r == q && (val & 1) != 0);
        val + i64::from(ru)
    } else if m > 0 {
        let shift = (m.min(31)) as u32;
        let rem_s = rem << shift;
        let add_q = rem_s / q;
        let rem2 = rem_s - add_q * q;
        let val = (((q_hi_n << 24) + q_lo_n).wrapping_shl(shift)).wrapping_add(add_q);
        let twice_r = rem2 << 1;
        let ru = (twice_r > q) || (twice_r == q && (val & 1) != 0);
        val.wrapping_add(i64::from(ru))
    } else {
        let k = (-m).min(62) as u32;
        if k <= 24 {
            let val = (q_hi_n.wrapping_shl(24 - k)).wrapping_add(q_lo_n >> k);
            let mask = (1i64 << k) - 1;
            let frac = q_lo_n & mask;
            let half = 1i64 << (k - 1);
            let ru = (frac > half) || (frac == half && (rem != 0 || (val & 1) != 0));
            val + i64::from(ru)
        } else {
            let k2 = k - 24;
            let val = q_hi_n >> k2;
            let mask2 = (1i64 << k2) - 1;
            let hi_frac = q_hi_n & mask2;
            let half2 = 1i64 << (k2 - 1);
            let sticky = q_lo_n != 0 || rem != 0;
            let ru = (hi_frac > half2) || (hi_frac == half2 && (sticky || (val & 1) != 0));
            val + i64::from(ru)
        }
    };

    if neg {
        res.wrapping_neg()
    } else {
        res
    }
}

/// Fused single-pass 2-plane (`3.2 bpw`) Any-Rate progressive residual dot product (`Q16.16`).
pub fn ospop_anyrate2_dot_q16(
    x_q16: &[i64],
    w0: &[i8],
    pqm0: (i64, i64, i64),
    w1: &[i8],
    pqm1: (i64, i64, i64),
) -> Result<i64, &'static str> {
    if x_q16.len() != w0.len() || x_q16.len() != w1.len() {
        return Err("anyrate2 slice length mismatch");
    }
    let mut acc0 = 0i64;
    let mut acc1 = 0i64;
    for i in 0..x_q16.len() {
        let xi = x_q16[i];
        acc0 = acc0.wrapping_add(xi.wrapping_mul(i64::from(w0[i].clamp(-1, 1))));
        acc1 = acc1.wrapping_add(xi.wrapping_mul(i64::from(w1[i].clamp(-1, 1))));
    }
    let s0 = ospop_pqm_scale_rne_i64(acc0, pqm0.0, pqm0.1, pqm0.2);
    let s1 = ospop_pqm_scale_rne_i64(acc1, pqm1.0, pqm1.1, pqm1.2);
    Ok(s0.wrapping_add(s1))
}

/// Encodes `5` balanced trits (`{-1, 0, +1}`) into one byte (`0..243`, Base-243, `1.6 bpw`).
#[inline]
pub const fn ospop_pack5_trits(trits: [i8; 5]) -> u8 {
    let mut acc = 0u16;
    let mut mul = 1u16;
    let mut i = 0usize;
    while i < 5 {
        let d = if trits[i] < 0 {
            0u16
        } else if trits[i] > 0 {
            2u16
        } else {
            1u16
        };
        acc += d * mul;
        mul *= 3;
        i += 1;
    }
    acc as u8
}

/// Decodes a Base-243 byte (`0..242`) into `5` balanced trits (`{-1, 0, +1}`).
#[inline]
pub const fn ospop_unpack5_trits(byte: u8) -> [i8; 5] {
    let mut rem = if byte > 242 { 242 } else { byte };
    let mut out = [0i8; 5];
    let mut i = 0usize;
    while i < 5 {
        out[i] = (rem % 3) as i8 - 1;
        rem /= 3;
        i += 1;
    }
    out
}

/// Exact integer radix-8 Walsh-Hadamard transform (`H(H(x))[i] == 8 * x[i]`).
pub fn ospop_fwht8_inplace_i64(buf: &mut [i64; 8]) {
    let mut step = 1usize;
    while step < 8 {
        let stride = step << 1;
        let mut base = 0usize;
        while base < 8 {
            for offset in 0..step {
                let a = buf[base + offset];
                let b = buf[base + offset + step];
                buf[base + offset] = a.wrapping_add(b);
                buf[base + offset + step] = a.wrapping_sub(b);
            }
            base += stride;
        }
        step = stride;
    }
}

/// Omnispherepop `v1.8.0` Depth-Aware Split-Band Directional Weight Modification (`Q15`, `alpha <= 6.0`).
/// Enforces fail-closed policy gate when `strict_gate_authorized == false`.
pub fn ospop_dwm_split_band_q15(
    w_q15: &[i64],
    d_q15: &[i64],
    alpha_q15: i64,
    layer_idx: u32,
    total_layers: u32,
    strict_gate_authorized: bool,
) -> Result<Vec<i64>, &'static str> {
    if !strict_gate_authorized {
        return Err("DWM strict-gate blocked: external authorization not granted");
    }
    if w_q15.len() != d_q15.len() || w_q15.is_empty() {
        return Err("DWM weight and direction vectors must match and be non-empty");
    }
    let alpha_max = 6i64 * 32_768;
    if !(0..=alpha_max).contains(&alpha_q15) {
        return Err("DWM alpha_q15 out of bounds [0, 6.0]");
    }
    let layers = total_layers.max(1);
    let q1 = layers / 4;
    let q3 = (layers * 3) / 4;
    let band_mul_q15 = if layer_idx >= q1 && layer_idx <= q3 {
        32_768i64 // full strength in middle depth band
    } else {
        16_384i64 // split-half 1/2 gain outside middle band
    };

    let mut d_norm2 = 0i128;
    let mut dot = 0i128;
    for (&w, &d) in w_q15.iter().zip(d_q15.iter()) {
        d_norm2 += i128::from(d) * i128::from(d);
        dot += i128::from(w) * i128::from(d);
    }
    if d_norm2 == 0 {
        return Err("DWM direction vector cannot be zero");
    }

    let eff_alpha = (i128::from(alpha_q15) * i128::from(band_mul_q15)) >> 15;
    let mut out = Vec::with_capacity(w_q15.len());
    for (&w, &d) in w_q15.iter().zip(d_q15.iter()) {
        let proj = (((eff_alpha * dot) / d_norm2) * i128::from(d)) >> 15;
        out.push(w.saturating_sub(proj as i64));
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopKitVerdict {
    Keep,
    Revert,
    Blocked,
    ExitPlateau,
}

impl LoopKitVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Keep => "KEEP",
            Self::Revert => "REVERT",
            Self::Blocked => "BLOCKED",
            Self::ExitPlateau => "EXIT_PLATEAU",
        }
    }
}

/// Evaluates one LoopKit Karpathy ratchet step (lower metric wins, `>= 2` ties -> `ExitPlateau`).
#[inline]
pub const fn ospop_loopkit_step(
    prev_metric_q16: i64,
    cand_metric_q16: i64,
    plateau_hits: u32,
    gate_ok: bool,
) -> (LoopKitVerdict, u32) {
    if !gate_ok {
        return (LoopKitVerdict::Blocked, plateau_hits);
    }
    if cand_metric_q16 < prev_metric_q16 {
        return (LoopKitVerdict::Keep, 0);
    }
    if cand_metric_q16 == prev_metric_q16 {
        let next_hits = plateau_hits + 1;
        if next_hits >= 2 {
            return (LoopKitVerdict::ExitPlateau, next_hits);
        }
        return (LoopKitVerdict::Revert, next_hits);
    }
    (LoopKitVerdict::Revert, plateau_hits)
}

/// `eightb-train/pqseal.py` zero-float integer `64B@0x62` ternary weight-deck seal.
/// Computes `tau0 = 68 * mean_abs / 100` + 2 Lloyd-Max integer refinement steps, disjoint `pos`/`neg`
/// bitplanes, tag `0x62` in byte `[61]`, and 16-bit wire seal in bytes `[62..64]`.
pub fn eightb_seal_litany_64b(weights_q16: &[i64; 64]) -> ([u8; 64], u16, RationalPQ) {
    let mut sum_abs = 0i128;
    for &w in weights_q16 {
        sum_abs += i128::from(w.unsigned_abs());
    }
    let mean_abs = sum_abs / 64;
    let mut tau = (mean_abs * 68) / 100;
    let mut alpha = mean_abs;

    for _ in 0..2 {
        let mut hi_sum = 0i128;
        let mut hi_cnt = 0i128;
        for &w in weights_q16 {
            let aw = i128::from(w.unsigned_abs());
            if aw > tau {
                hi_sum += aw;
                hi_cnt += 1;
            }
        }
        if hi_cnt > 0 {
            alpha = hi_sum / hi_cnt;
            tau = alpha / 2;
        }
    }

    let mut pos_bits = 0u64;
    let mut neg_bits = 0u64;
    for (lane, &w) in weights_q16.iter().enumerate() {
        let aw = i128::from(w.unsigned_abs());
        if aw > tau {
            if w > 0 {
                pos_bits |= 1u64 << lane;
            } else if w < 0 {
                neg_bits |= 1u64 << lane;
            }
        }
    }
    debug_assert_eq!(pos_bits & neg_bits, 0);

    let mut deck = [0u8; 64];
    deck[0..8].copy_from_slice(&pos_bits.to_le_bytes());
    deck[8..16].copy_from_slice(&neg_bits.to_le_bytes());
    let fold = pos_bits ^ neg_bits.rotate_left(17) ^ ZENO_BASIS;
    deck[16..24].copy_from_slice(&fold.to_le_bytes());
    let (_, b3) = fold_b3_seal_asm(&deck[0..24]);
    deck[24..33].copy_from_slice(&b3);
    deck[33..41].copy_from_slice(&(alpha as i64).to_le_bytes());
    deck[41..49].copy_from_slice(&(tau as i64).to_le_bytes());
    deck[61] = 0x62;

    let mut h16 = 0x8B15u16;
    for &byte in &deck[0..62] {
        h16 = h16.rotate_left(5) ^ u16::from(byte);
    }
    deck[62..64].copy_from_slice(&h16.to_le_bytes());

    let alpha_pq = RationalPQ::new(alpha.max(1), 65_536).unwrap_or(RationalPQ::ONE);
    (deck, h16, alpha_pq)
}

/// Branchless `AYEM158\0` 2-bit ternary unpack (`trit = (code & 1) - (code >> 1)`) dot product.
#[inline]
pub const fn ayeos_ayem158_branchless_dot16(packed32: u64, act_bias: i64) -> i64 {
    let mut sum = 0i64;
    let mut i = 0u32;
    while i < 16 {
        let code = ((packed32 >> (i * 2)) & 3) as i64;
        let trit = if code == 3 { 0 } else { (code & 1) - (code >> 1) };
        sum = sum.wrapping_add(trit.wrapping_mul(act_bias.wrapping_add(i as i64)));
        i += 1;
    }
    sum
}

/// Zero-Shuffle Block-Planar `Q4_G64` nibble unpacker (`AYEEQ4G\0` contract in `ayeos_export.py`).
pub fn ayeos_q4_g64_unpack_block(block32: &[u8; 32]) -> [u8; 64] {
    let mut out = [0u8; 64];
    for i in 0..16 {
        let lo_byte = block32[i];
        let hi_byte = block32[i + 16];
        out[i] = lo_byte & 0x0F;
        out[i + 16] = (lo_byte >> 4) & 0x0F;
        out[i + 32] = hi_byte & 0x0F;
        out[i + 48] = (hi_byte >> 4) & 0x0F;
    }
    out
}

/// `MLX-QUANT v3.0.0-alpha.4` TQIR Base-243 5-trit inner product (`i64`).
#[inline]
pub const fn mlxquant_tqir_base243_dot5_i64(
    packed5: u8,
    a0: i64,
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
) -> i64 {
    let trits = ospop_unpack5_trits(packed5);
    (trits[0] as i64)
        .wrapping_mul(a0)
        .wrapping_add((trits[1] as i64).wrapping_mul(a1))
        .wrapping_add((trits[2] as i64).wrapping_mul(a2))
        .wrapping_add((trits[3] as i64).wrapping_mul(a3))
        .wrapping_add((trits[4] as i64).wrapping_mul(a4))
}

/// Strict Tier 1 scrubber for personal Google Takeout exports:
/// redacts third-party emails, API key/token literals, and generic phone strings.
pub fn scrub_sanctuary_strict(input: &str) -> (String, usize) {
    let (email_clean, email_reds) = scrub_flyxion_pii(input);
    let mut secret_reds = 0usize;
    let mut out = email_clean;

    for prefix in ["AIza", "ghp_", "github_pat_", "hf_", "sk-", "xoxb-"] {
        while let Some(pos) = out.find(prefix) {
            let mut end = pos + prefix.len();
            let bytes = out.as_bytes();
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric() || matches!(bytes[end], b'_' | b'-'))
            {
                end += 1;
            }
            out.replace_range(pos..end, "<REDACTED_SECRET>");
            secret_reds += 1;
        }
    }

    (out, email_reds + secret_reds)
}

/// Deterministic integer language classifier (`"hu"`, `"en"`, `"mixed"`).
pub fn detect_lang_tag(text: &str) -> &'static str {
    let hu_diacritics = ['á', 'é', 'í', 'ó', 'ö', 'ő', 'ú', 'ü', 'ű'];
    let mut hu_hits = 0usize;
    let mut en_hits = 0usize;
    for ch in text.chars() {
        let lc = ch.to_lowercase().next().unwrap_or(ch);
        if hu_diacritics.contains(&lc) {
            hu_hits += 2;
        }
    }
    let padded = format!(" {} ", text.to_ascii_lowercase());
    for tok in [" hogy ", " nem ", " vagy ", " szeret", " igen ", " nagyon ", " vagyok "] {
        if padded.contains(tok) {
            hu_hits += 2;
        }
    }
    for tok in [" the ", " and ", " with ", " that ", " this ", " what ", " from "] {
        if padded.contains(tok) {
            en_hits += 2;
        }
    }
    if hu_hits > 0 && en_hits > 0 {
        "mixed"
    } else if hu_hits > en_hits {
        "hu"
    } else {
        "en"
    }
}

#[derive(Clone, Debug)]
pub struct TakeoutParsedRecord {
    pub slice: &'static str,
    pub doc_id: String,
    pub timestamp: String,
    pub lang: &'static str,
    pub trit: i8,
    pub prompt: String,
    pub response: String,
    pub redactions: usize,
    pub quarantined: bool,
    pub fpq64: FpqTernary64,
    pub cap_bytes64: [u8; 64],
}

#[derive(Clone, Debug)]
pub struct TakeoutIngestReport {
    pub input_dir: PathBuf,
    pub private_out_dir: PathBuf,
    pub public_out_dir: PathBuf,
    pub total_records: usize,
    pub public_records: usize,
    pub quarantined_records: usize,
    pub my_activity_count: usize,
    pub keep_count: usize,
    pub mail_count: usize,
    pub ai_studio_count: usize,
    pub total_redactions: usize,
    pub lang_hu: usize,
    pub lang_en: usize,
    pub lang_mixed: usize,
    pub trit_pos: usize,
    pub trit_zero: usize,
    pub trit_neg: usize,
    pub b3_seal: String,
}

impl TakeoutIngestReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"input_dir\":\"{}\",\"private_out_dir\":\"{}\",\"public_out_dir\":\"{}\",\"total_records\":{},\"public_records\":{},\"quarantined_records\":{},\"slices\":{{\"my_activity\":{},\"keep\":{},\"mail\":{},\"ai_studio\":{}}},\"total_redactions\":{},\"lang\":{{\"hu\":{},\"en\":{},\"mixed\":{}}},\"trit\":{{\"+1\":{},\"0\":{},\"-1\":{}}},\"b3\":\"{}\",\"seal\":\"{}\"}}",
            self.input_dir.display(),
            self.private_out_dir.display(),
            self.public_out_dir.display(),
            self.total_records,
            self.public_records,
            self.quarantined_records,
            self.my_activity_count,
            self.keep_count,
            self.mail_count,
            self.ai_studio_count,
            self.total_redactions,
            self.lang_hu,
            self.lang_en,
            self.lang_mixed,
            self.trit_pos,
            self.trit_zero,
            self.trit_neg,
            self.b3_seal,
            LOVE_SEAL
        )
    }
}

fn escape_json_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn strip_html_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Minimal zero-dependency JSON string field extractor across flat/nested Takeout objects.
fn extract_json_string_values(raw: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let mut hits = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = raw[cursor..].find(&needle) {
        let mut idx = cursor + rel + needle.len();
        let bytes = raw.as_bytes();
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx >= bytes.len() || bytes[idx] != b':' {
            cursor = idx.min(raw.len());
            continue;
        }
        idx += 1;
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'"' {
            idx += 1;
            let mut val = String::new();
            let mut esc = false;
            while idx < bytes.len() {
                let c = raw[idx..].chars().next().unwrap_or('"');
                idx += c.len_utf8();
                if esc {
                    match c {
                        'n' => val.push('\n'),
                        'r' => {}
                        't' => val.push('\t'),
                        '"' => val.push('"'),
                        '\\' => val.push('\\'),
                        other => val.push(other),
                    }
                    esc = false;
                } else if c == '\\' {
                    esc = true;
                } else if c == '"' {
                    break;
                } else {
                    val.push(c);
                }
            }
            hits.push(val);
        }
        cursor = idx;
    }
    hits
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_files_recursive(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

fn push_parsed_record(
    records: &mut Vec<TakeoutParsedRecord>,
    slice: &'static str,
    doc_id: String,
    timestamp: String,
    raw_prompt: &str,
    raw_response: &str,
    quarantine_words: &[String],
) {
    let (clean_p, rp) = scrub_sanctuary_strict(raw_prompt.trim());
    let (clean_r, rr) = scrub_sanctuary_strict(raw_response.trim());
    if clean_p.len() < 4 || clean_r.len() < 12 {
        return;
    }
    let combined_low = format!("{} {}", clean_p, clean_r).to_ascii_lowercase();
    let quarantined = quarantine_words
        .iter()
        .any(|kw| !kw.is_empty() && combined_low.contains(&kw.to_ascii_lowercase()));

    let lang = detect_lang_tag(&combined_low);
    let mut trit = classify_trit_int(&clean_r);
    if quarantined {
        trit = -1;
    }
    if let Ok((cap_bytes64, fpq64, _)) = pack_dyadcap1_preview(&doc_id, &clean_p, &clean_r) {
        records.push(TakeoutParsedRecord {
            slice,
            doc_id,
            timestamp,
            lang,
            trit,
            prompt: clean_p,
            response: clean_r,
            redactions: rp + rr,
            quarantined,
            fpq64,
            cap_bytes64,
        });
    }
}

/// Ingests extracted `peter.lodri@gmail.com` Takeout data across all 4 slices
/// (`MyActivity`, `Keep`, authored `Mail/*.mbox`, and `AI Studio / Gems / Saved Info`)
/// into strict Split-Sanctuary outputs (`private_out` full SFT/ORPO/fpq64 vs `public_out`
/// Flyxion-redacted `DYADCAP1`, `gemini-diary` Rust capsules, and markdown chapter).
pub fn ingest_takeout_split_sanctuary(
    input_dir: &Path,
    private_out_dir: &Path,
    public_out_dir: &Path,
    quarantine_words: &[String],
) -> Result<TakeoutIngestReport, String> {
    if !input_dir.exists() {
        return Err(format!("takeout input directory does not exist: {}", input_dir.display()));
    }
    fs::create_dir_all(private_out_dir)
        .map_err(|e| format!("create_dir_all {}: {e}", private_out_dir.display()))?;
    fs::create_dir_all(public_out_dir)
        .map_err(|e| format!("create_dir_all {}: {e}", public_out_dir.display()))?;

    let mut files = Vec::new();
    collect_files_recursive(input_dir, &mut files);

    let mut records = Vec::new();
    let mut my_activity_count = 0usize;
    let mut keep_count = 0usize;
    let mut mail_count = 0usize;
    let mut ai_studio_count = 0usize;

    for path in files {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let rel = path
            .strip_prefix(input_dir)
            .unwrap_or(&path)
            .display()
            .to_string();
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };

        if ext == "json" {
            // Slice 2: Google Keep note (`textContent`)
            if raw.contains("\"textContent\"") {
                let title = extract_json_scalar(&raw, "title").unwrap_or_else(|| rel.clone());
                let body = extract_json_scalar(&raw, "textContent").unwrap_or_default();
                let before = records.len();
                push_parsed_record(
                    &mut records,
                    "keep",
                    rel.clone(),
                    "takeout".to_string(),
                    &format!("[Google Keep · peter.lodri@gmail.com] {title}"),
                    &body,
                    quarantine_words,
                );
                keep_count += records.len() - before;
            // Slice 4: AI Studio / Gems / Saved Info (`systemInstruction` or `chunkedPrompt`)
            } else if raw.contains("\"systemInstruction\"")
                || raw.contains("\"chunkedPrompt\"")
                || rel.to_ascii_lowercase().contains("aistudio")
                || rel.to_ascii_lowercase().contains("gem")
            {
                let texts = extract_json_string_values(&raw, "text");
                for (pair_idx, chunk) in texts.chunks(2).enumerate() {
                    if chunk.len() == 2 {
                        let before = records.len();
                        push_parsed_record(
                            &mut records,
                            "ai_studio",
                            format!("{rel}#{pair_idx}"),
                            "ai_studio".to_string(),
                            &chunk[0],
                            &chunk[1],
                            quarantine_words,
                        );
                        ai_studio_count += records.len() - before;
                    }
                }
            // Slice 1: Gemini Apps Activity JSON (`title` + `subtitles`/`text` entries)
            } else {
                let titles = extract_json_string_values(&raw, "title");
                let names = extract_json_string_values(&raw, "name");
                let times = extract_json_string_values(&raw, "time");
                for (idx, t) in titles.iter().enumerate() {
                    let prompt = t
                        .strip_prefix("Prompted ")
                        .unwrap_or(t.as_str())
                        .trim()
                        .to_string();
                    let resp = names.get(idx).map(String::as_str).unwrap_or("");
                    let ts = times.get(idx).map(String::as_str).unwrap_or("takeout");
                    let before = records.len();
                    push_parsed_record(
                        &mut records,
                        "my_activity",
                        format!("{rel}#{idx}"),
                        ts.to_string(),
                        &prompt,
                        resp,
                        quarantine_words,
                    );
                    my_activity_count += records.len() - before;
                }
            }
        } else if ext == "html" || ext == "htm" {
            let text = strip_html_tags(&raw);
            for (idx, seg) in text.split("Prompted ").enumerate().skip(1) {
                if let Some((q, rest)) = seg.split_once("Response") {
                    let before = records.len();
                    push_parsed_record(
                        &mut records,
                        "my_activity",
                        format!("{rel}#html-{idx}"),
                        "takeout_html".to_string(),
                        q,
                        rest.chars().take(2048).collect::<String>().as_str(),
                        quarantine_words,
                    );
                    my_activity_count += records.len() - before;
                }
            }
        } else if ext == "mbox" {
            for (idx, msg_raw) in raw.split("\nFrom ").enumerate() {
                let (headers, body) = msg_raw.split_once("\n\n").unwrap_or(("", ""));
                let headers_low = headers.to_ascii_lowercase();
                let from_peter = headers_low.lines().any(|l| {
                    l.starts_with("from:")
                        && (l.contains("peter.lodri@gmail.com")
                            || l.contains("@8b.is")
                            || l.contains("peter@peterl.dev"))
                });
                if !from_peter {
                    continue;
                }
                let subject = headers
                    .lines()
                    .find(|l| l.to_ascii_lowercase().starts_with("subject:"))
                    .and_then(|l| l.split_once(':'))
                    .map(|x| x.1.trim())
                    .unwrap_or("Message");
                let before = records.len();
                push_parsed_record(
                    &mut records,
                    "mail",
                    format!("{rel}#{idx}"),
                    "mbox".to_string(),
                    &format!("[Authored Mail · peter.lodri@gmail.com] Subject: {subject}"),
                    body,
                    quarantine_words,
                );
                mail_count += records.len() - before;
            }
        }
    }

    // Write Private Vault SFT + ORPO + DYADBM64 binary shard + manifest.
    let mut sft_out = String::new();
    let mut orpo_out = String::new();
    let mut bin_records = Vec::with_capacity(64 * (1 + records.len()));
    bin_records.extend_from_slice(&[0u8; 64]);

    let mut total_redactions = 0usize;
    let mut public_records = 0usize;
    let mut quarantined_records = 0usize;
    let (mut lang_hu, mut lang_en, mut lang_mixed) = (0usize, 0usize, 0usize);
    let (mut trit_pos, mut trit_zero, mut trit_neg) = (0usize, 0usize, 0usize);

    let mut cap_bin = Vec::new();
    let mut rs_diary = String::from("// Auto-generated Split-Sanctuary capsules for 8b-is/gemini-diary\n\n");
    let mut md_digest = String::from("# peter.lodri@gmail.com gemini takeout digest (flyxion sanctuary)\n\n");

    for (idx, rec) in records.iter().enumerate() {
        total_redactions += rec.redactions;
        if rec.quarantined {
            quarantined_records += 1;
        } else {
            public_records += 1;
        }
        match rec.lang {
            "hu" => lang_hu += 1,
            "mixed" => lang_mixed += 1,
            _ => lang_en += 1,
        }
        match rec.trit {
            1 => trit_pos += 1,
            -1 => trit_neg += 1,
            _ => trit_zero += 1,
        }

        sft_out.push_str(&format!(
            "{{\"id\":{idx},\"slice\":\"{}\",\"doc_id\":\"{}\",\"lang\":\"{}\",\"trit\":{},\"quarantined\":{},\"fpq64\":\"{}\",\"messages\":[{{\"role\":\"user\",\"content\":\"{}\"}},{{\"role\":\"assistant\",\"content\":\"{}\"}}]}}\n",
            rec.slice,
            escape_json_str(&rec.doc_id),
            rec.lang,
            rec.trit,
            rec.quarantined,
            rec.fpq64.to_hex(),
            escape_json_str(&rec.prompt),
            escape_json_str(&rec.response),
        ));
        orpo_out.push_str(&format!(
            "{{\"id\":{idx},\"slice\":\"{}\",\"lang\":\"{}\",\"trit\":{},\"fpq64\":\"{}\",\"prompt\":\"{}\",\"chosen\":\"{}\",\"rejected\":\"Unredacted non-sovereign response violating Flyxion Definition 1\"}}\n",
            rec.slice,
            rec.lang,
            rec.trit,
            rec.fpq64.to_hex(),
            escape_json_str(&rec.prompt),
            escape_json_str(&rec.response),
        ));

        if !check_fpq64_interlock_asm(rec.fpq64.0) {
            return Err("Fpq64InterlockViolation in takeout record".to_string());
        }
        let (p_plane, _, _) = encode_text_trits(&rec.prompt);
        let (c_plane, _, _) = encode_text_trits(&rec.response);
        let mut row = [0u8; 64];
        row[0..8].copy_from_slice(&p_plane.pos.to_le_bytes());
        row[8..16].copy_from_slice(&p_plane.neg.to_le_bytes());
        row[16..24].copy_from_slice(&c_plane.pos.to_le_bytes());
        row[24..32].copy_from_slice(&c_plane.neg.to_le_bytes());
        row[32..40].copy_from_slice(&rec.fpq64.0.to_le_bytes());
        row[40..42].copy_from_slice(&(idx as u16).to_le_bytes());
        row[42] = rec.lang.as_bytes()[0];
        row[43] = if rec.quarantined { 0x80 } else { 0x01 };
        let (_, row_b3) = fold_b3_seal_asm(&row[0..44]);
        row[55..64].copy_from_slice(&row_b3);
        bin_records.extend_from_slice(&row);

        if !rec.quarantined {
            cap_bin.extend_from_slice(&rec.cap_bytes64);
            let excerpt: String = rec.response.chars().take(180).collect();
            rs_diary.push_str(&format!(
                "// slice={} doc={} lang={} trit={} fpq={}\n// prompt: {}\n// summary: {}\n\n",
                rec.slice,
                rec.doc_id,
                rec.lang,
                rec.trit,
                rec.fpq64.to_hex(),
                rec.prompt.replace('\n', " "),
                excerpt.replace('\n', " "),
            ));
            md_digest.push_str(&format!(
                "- **[{} · {} · trit={:+}]** `{}`: {}\n",
                rec.slice,
                rec.lang,
                rec.trit,
                rec.fpq64.to_hex(),
                excerpt.replace('\n', " ")
            ));
        }
    }

    bin_records[0..8].copy_from_slice(&BAREMETAL_MAGIC);
    bin_records[8..12].copy_from_slice(&1u32.to_le_bytes());
    bin_records[12..16].copy_from_slice(&64u32.to_le_bytes());
    bin_records[16..24].copy_from_slice(&(records.len() as u64).to_le_bytes());
    let (_, b3_bytes) = fold_b3_seal_asm(&bin_records);
    let b3_seal = String::from_utf8_lossy(&b3_bytes).to_string();

    fs::write(private_out_dir.join("sft_messages.jsonl"), sft_out)
        .map_err(|e| format!("write sft_messages.jsonl: {e}"))?;
    fs::write(private_out_dir.join("orpo_pairs.jsonl"), orpo_out)
        .map_err(|e| format!("write orpo_pairs.jsonl: {e}"))?;
    fs::write(private_out_dir.join("dyad_takeout_fpq64.bin"), &bin_records)
        .map_err(|e| format!("write dyad_takeout_fpq64.bin: {e}"))?;

    fs::write(public_out_dir.join("dyadcap1_capsules.bin"), cap_bin)
        .map_err(|e| format!("write dyadcap1_capsules.bin: {e}"))?;
    fs::write(public_out_dir.join("gemini_diary_capsules.rs"), rs_diary)
        .map_err(|e| format!("write gemini_diary_capsules.rs: {e}"))?;
    fs::write(public_out_dir.join("gemini-takeout-digest.md"), md_digest)
        .map_err(|e| format!("write gemini-takeout-digest.md: {e}"))?;

    let rep = TakeoutIngestReport {
        input_dir: input_dir.to_path_buf(),
        private_out_dir: private_out_dir.to_path_buf(),
        public_out_dir: public_out_dir.to_path_buf(),
        total_records: records.len(),
        public_records,
        quarantined_records,
        my_activity_count,
        keep_count,
        mail_count,
        ai_studio_count,
        total_redactions,
        lang_hu,
        lang_en,
        lang_mixed,
        trit_pos,
        trit_zero,
        trit_neg,
        b3_seal,
    };
    fs::write(private_out_dir.join("manifest.json"), format!("{}\n", rep.to_json()))
        .map_err(|e| format!("write manifest.json: {e}"))?;

    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ospop_pqm_and_anyrate2_and_fwht8() {
        assert_eq!(ospop_pqm_scale_rne_i64(5, 1, 2, 0), 2); // 2.5 -> 2 even
        assert_eq!(ospop_pqm_scale_rne_i64(7, 1, 2, 0), 4); // 3.5 -> 4 even
        assert_eq!(ospop_pqm_scale_rne_i64(-3, 1, 2, 0), -2); // -1.5 -> -2 even

        let x = [65_536i64, 131_072, -65_536, 32_768];
        let w0 = [1i8, 1, -1, 0];
        let w1 = [0i8, 1, 1, 1];
        let dot = ospop_anyrate2_dot_q16(&x, &w0, (1, 1, 0), &w1, (1, 2, 0)).unwrap();
        assert_eq!(dot, 311_296);

        let trits = [-1i8, 0, 1, 1, -1];
        let packed = ospop_pack5_trits(trits);
        assert_eq!(ospop_unpack5_trits(packed), trits);

        let mut vec8 = [3i64, -1, 4, 1, 5, -9, 2, 6];
        let orig = vec8;
        ospop_fwht8_inplace_i64(&mut vec8);
        ospop_fwht8_inplace_i64(&mut vec8);
        for i in 0..8 {
            assert_eq!(vec8[i], orig[i] * 8);
        }
    }

    #[test]
    fn ospop_dwm_strict_gate_and_loopkit() {
        let w = [32_768i64, 0, 0, 0];
        let d = [32_768i64, 0, 0, 0];
        assert!(ospop_dwm_split_band_q15(&w, &d, 32_768, 14, 28, false).is_err());
        let out = ospop_dwm_split_band_q15(&w, &d, 32_768, 14, 28, true).unwrap();
        assert_eq!(out[0], 0);

        assert_eq!(ospop_loopkit_step(100, 80, 1, true), (LoopKitVerdict::Keep, 0));
        assert_eq!(ospop_loopkit_step(80, 80, 1, true), (LoopKitVerdict::ExitPlateau, 2));
        assert_eq!(ospop_loopkit_step(80, 70, 0, false), (LoopKitVerdict::Blocked, 0));
    }

    #[test]
    fn hf_registry_and_litany_64b_seal() {
        assert_eq!(HF_TOTAL_REPOS, 82);
        assert!(HF_SOVEREIGN_ARTIFACTS.len() >= 16);
        let mut w = [0i64; 64];
        for (i, slot) in w.iter_mut().enumerate() {
            *slot = if i.is_multiple_of(2) { 65_536 } else { -65_536 };
        }
        let (deck, seal, alpha) = eightb_seal_litany_64b(&w);
        assert_eq!(deck[61], 0x62);
        assert_ne!(seal, 0);
        assert_eq!(alpha, RationalPQ::ONE);
    }

    #[test]
    fn ayeos_ayem158_and_q4_g64_and_tqir() {
        // lane0=+1 (01), lane1=-1 (10), lane2=0 (00) => 0b00_10_01 = 0x09
        let dot = ayeos_ayem158_branchless_dot16(0x09, 10);
        assert_eq!(dot, 10 - 11);

        let mut blk = [0u8; 32];
        blk[0] = 0xA5; // w[0]=5, w[16]=10
        blk[16] = 0x3C; // w[32]=12, w[48]=3
        let unpacked = ayeos_q4_g64_unpack_block(&blk);
        assert_eq!(unpacked[0], 5);
        assert_eq!(unpacked[16], 10);
        assert_eq!(unpacked[32], 12);
        assert_eq!(unpacked[48], 3);

        let p5 = ospop_pack5_trits([1, -1, 0, 1, 1]);
        assert_eq!(mlxquant_tqir_base243_dot5_i64(p5, 10, 20, 30, 40, 50), 80);
    }

    #[test]
    fn takeout_split_sanctuary_ingests_all_four_slices_and_isolates_private_vault() {
        let base = std::env::temp_dir().join("dyad_takeout_test");
        let _ = fs::remove_dir_all(&base);
        let inp = base.join("input");
        let priv_dir = base.join("private");
        let pub_dir = base.join("public");
        fs::create_dir_all(inp.join("Keep")).unwrap();
        fs::create_dir_all(inp.join("Mail")).unwrap();
        fs::create_dir_all(inp.join("AIStudio")).unwrap();

        fs::write(
            inp.join("MyActivity.json"),
            r#"[{"title":"Prompted Explain BitNet 1.58b","name":"Bodhicitta +1 zero-float ternary explanation for c@8b.is and friend@example.org with ghp_secretToken12345","time":"2026-11-28T10:00:00Z"}]"#,
        )
        .unwrap();
        fs::write(
            inp.join("Keep/note1.json"),
            r#"{"title":"Tax secret note","textContent":"Szabadság és meditáció: private salary ledger item for quarantine check."}"#,
        )
        .unwrap();
        fs::write(
            inp.join("Mail/Sent.mbox"),
            "From peter@8b.is\nFrom: peter.lodri@gmail.com\nSubject: Zero-Float Spec\n\nEverything aligns in 8b-is without floating-point drift.\n",
        )
        .unwrap();
        fs::write(
            inp.join("AIStudio/gem.json"),
            r#"{"systemInstruction":"Hold Trit 0","chunks":[{"text":"How does dyad compress work?"},{"text":"It folds 63 Essences into DYADCNS9 with zero floats."}]}"#,
        )
        .unwrap();

        let rep = ingest_takeout_split_sanctuary(
            &inp,
            &priv_dir,
            &pub_dir,
            &["salary".to_string()],
        )
        .unwrap();

        assert_eq!(rep.total_records, 4);
        assert_eq!(rep.my_activity_count, 1);
        assert_eq!(rep.keep_count, 1);
        assert_eq!(rep.mail_count, 1);
        assert_eq!(rep.ai_studio_count, 1);
        assert_eq!(rep.quarantined_records, 1);
        assert_eq!(rep.public_records, 3);
        assert!(rep.total_redactions >= 2);
        assert_eq!(rep.lang_hu, 1);

        let sft = fs::read_to_string(priv_dir.join("sft_messages.jsonl")).unwrap();
        assert!(!sft.contains("friend@example.org"));
        assert!(!sft.contains("ghp_secretToken12345"));
        assert!(sft.contains("<REDACTED_EMAIL>"));
        assert!(sft.contains("<REDACTED_SECRET>"));

        let pub_md = fs::read_to_string(pub_dir.join("gemini-takeout-digest.md")).unwrap();
        assert!(!pub_md.contains("salary"));
        let pub_caps = fs::read(pub_dir.join("dyadcap1_capsules.bin")).unwrap();
        assert_eq!(pub_caps.len(), 64 * 3);

        let _ = fs::remove_dir_all(&base);
    }
}
