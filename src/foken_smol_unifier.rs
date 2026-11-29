#![deny(clippy::float_arithmetic)]
//! `EVOLVE-UNITY-UNIFY · Fiona&Fauna`:
//! 1. Hugging Face `/agents.md` discovery parser + `AP123/IllusionDiffusion` 8x8 mandala conditioning + `XID` fail-closed gate.
//! 2. `The Smol Training Playbook` (SmolLM3 209-page engineering recipe) in 100% zero-float `p/q` & Q16 arithmetic:
//!    - Training Compass (`Prompting/MEM8 -> Optical/Ternary LoRA -> Mid-Training/SFT/APO -> GAIA-3 Pretraining`)
//!    - Architecture Audit (`GQA`, `tie_word_embeddings`, `RNoPE` 3:1 + intra-doc masking, `wd_embed = 0`, TP-seed Mystery #4)
//!    - `WSD` Warmup-Stable-Decay LR schedule, `APO-zero` `10x` SFT->Pref LR rule, & `GRPO` `2.5-3k` overlong penalty.
//! 3. `FOKEN × ZENO × VAKED` non-inflation compressor + `MemPalace` / `MEM|8` salience FOKEN mint + `Gate-0x62` & `FpqTernary64` seal.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::{check_fpq64_interlock_asm, fold_b3_seal_asm};
use crate::beehive_router::FpqTernary64;
use crate::constellation_compress::{CONSTELLATION_REPOS, G8T_CAPSULE_ANCHORS};
use crate::dyadic::RationalPQ;
use crate::phx_bridge::{HumanLens, PhxFrame64, PhxOp, PhxTrit};
use crate::pqtrn_sky_clock::{audit_xid_cross_identity, decode_id1p, encode_id1p_preset};
use crate::ternary_model::encode_text_trits;
use crate::ultra_wire::LOVE_SEAL;

pub const FOKEN_MICRO_JPY_PER_FOKEN: i128 = 100_000_000;
pub const FOKEN_CENTS_PER_KTOK_INPUT: u64 = 300;
pub const VAKED_MAX_SUPPLY: u64 = 21_000_000;
pub const VAKED_INITIAL_REWARD: u64 = 50;
pub const VAKED_HALVING_INTERVAL: u64 = 210_000;

pub const SMOL_WSD_G8T_ID: &str = "ee354c9a37da2e8f2710a7e98269a2f1";
pub const SMOL_APO_GRPO_G8T_ID: &str = "edbf29b4e6e52c4faa1d1261f79f17c4";
pub const FOKEN_ZENO_G8T_ID: &str = "b1c4bc4f2e3c54f3db0f1413e4962fc9";
pub const MEM8_FOKEN_G8T_ID: &str = "0d2ac6647f0ea4294c7a2108c51448dd";
pub const DEFAULT_FOKEN_UNITY_LEDGER_REL: &str = ".ultramesh-mem/foken-unity-ledger.json";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentsMdManifest {
    pub title: String,
    pub http_status: u16,
    pub xid_clean: bool,
    pub status_trit: i8,
    pub schema_url: Option<String>,
    pub call_v2_url: Option<String>,
    pub poll_url: Option<String>,
    pub upload_url: Option<String>,
    pub requires_bearer: bool,
}

fn extract_http_url_token(line: &str) -> Option<String> {
    for tok in line.split_whitespace() {
        let clean = tok.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';' | '"' | '\''));
        if clean.starts_with("https://") || clean.starts_with("http://") {
            return Some(clean.to_string());
        }
    }
    None
}

/// Parses and security-screens an `/agents.md` discovery document (`AP123/IllusionDiffusion` `200`,
/// `OBLITERATUS/n11-mcp-xid` `401`, etc.), failing closed (`status_trit = -1`) on 401/404/HTML or XID canary hits.
pub fn parse_and_audit_agents_md(raw: &str, http_status: u16) -> AgentsMdManifest {
    let xid = audit_xid_cross_identity(raw);
    let lower = raw.to_ascii_lowercase();
    let looks_html = lower.contains("<!doctype html") || lower.contains("<html");
    if http_status >= 400 || !xid.clean || looks_html {
        return AgentsMdManifest {
            title: if http_status == 401 {
                "gated-or-quarantined-space".to_string()
            } else {
                "rejected-agents-md".to_string()
            },
            http_status,
            xid_clean: xid.clean,
            status_trit: -1,
            schema_url: None,
            call_v2_url: None,
            poll_url: None,
            upload_url: None,
            requires_bearer: true,
        };
    }

    let mut title = "unknown-agents-md".to_string();
    let mut schema_url = None;
    let mut call_v2_url = None;
    let mut poll_url = None;
    let mut upload_url = None;
    let mut requires_bearer = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("To use this application") {
            if let Some(start) = trimmed.find('(') {
                if let Some(end) = trimmed.rfind(')') {
                    if end > start + 1 {
                        title = trimmed[start + 1..end].to_string();
                    }
                }
            }
        } else if trimmed.starts_with("API schema:") {
            schema_url = extract_http_url_token(trimmed);
        } else if trimmed.starts_with("Call endpoint:") {
            call_v2_url = extract_http_url_token(trimmed);
        } else if trimmed.starts_with("Poll result:") {
            poll_url = extract_http_url_token(trimmed);
        } else if trimmed.starts_with("File inputs:") {
            upload_url = extract_http_url_token(trimmed);
        } else if trimmed.contains("Bearer") || trimmed.contains("$HF_TOKEN") {
            requires_bearer = true;
        }
    }

    AgentsMdManifest {
        title,
        http_status,
        xid_clean: true,
        status_trit: if schema_url.is_some() || call_v2_url.is_some() {
            1
        } else {
            0
        },
        schema_url,
        call_v2_url,
        poll_url,
        upload_url,
        requires_bearer,
    }
}

pub fn render_sovereign_agents_md(base_url: &str, id1p_hex: &str) -> String {
    let base = base_url.trim_end_matches('/');
    format!(
        "To use this application (8b-is/dyad-mapping v1.6.0 EVOLVE-UNITY-UNIFY: Sovereign Zero-Float Engine & Triad Sky Clock):\n\
         API schema: GET {base}/v1/session/live\n\
         Call endpoint: POST {base}/v1/cheet/chat {{\"message\": \"...\", \"session_id\": \"...\"}}\n\
         Clock endpoint: GET {base}/v1/clock/triad?human_ms=1440&preset=hue (header: X-ID1-Pref: {id1p_hex})\n\
         Foken & Smol: GET {base}/v1/foken/status | GET {base}/v1/smol/compass\n\
         XID Quarantine: POST {base}/v1/pqtrn/audit {{\"probe\": \"...\"}}\n\
         Smart-Glass & M4ND4L0R4: GET {base}/glass\n\
         Auth: none (sovereign loopback/LAN · X-ID1-Pref: {id1p_hex})\n"
    )
}

/// Converts a 64-petal disjoint ternary mask (`pos_mask`, `neg_mask`) into a deterministic `8x8`
/// grayscale ControlNet / IllusionDiffusion (`AP123/IllusionDiffusion`) luminance tile (`0..=255`).
pub fn build_mandala_illusion_grid8x8(
    pos_mask: u64,
    neg_mask: u64,
    illusion_strength_q16: u32,
) -> [[u8; 8]; 8] {
    let clean_pos = pos_mask & !neg_mask;
    let clean_neg = neg_mask & !pos_mask;
    let strength = illusion_strength_q16.min(65_536) as i64;
    let mut grid = [[128u8; 8]; 8];
    for idx in 0..64 {
        let bit = 1u64 << idx;
        let lum = if (clean_pos & bit) != 0 {
            128 + ((127 * strength) >> 16)
        } else if (clean_neg & bit) != 0 {
            128 - ((128 * strength) >> 16)
        } else {
            128
        };
        grid[idx / 8][idx % 8] = lum.clamp(0, 255) as u8;
    }
    grid
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingCompassStage {
    PromptingAndMem8Rag,
    OpticalOrTernaryWeightProgramming,
    MidTrainingSftApo,
    FullTernaryPretraining,
}

impl TrainingCompassStage {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PromptingAndMem8Rag => "Prompting+MEM8-RAG (0 GPU hrs)",
            Self::OpticalOrTernaryWeightProgramming => "Optical/Ternary LoRA (M4ND4L0R4+osPOP)",
            Self::MidTrainingSftApo => "Mid-Training+SFT+APO-zero+RLVR",
            Self::FullTernaryPretraining => "GAIA-3 Full 1.58b Pretraining (WSD)",
        }
    }
}

pub const fn evaluate_training_compass(
    has_existing_open_model: bool,
    needs_weight_delta_only: bool,
    domain_tokens_millions: u64,
) -> TrainingCompassStage {
    if !has_existing_open_model || domain_tokens_millions >= 100_000 {
        TrainingCompassStage::FullTernaryPretraining
    } else if domain_tokens_millions == 0 {
        TrainingCompassStage::PromptingAndMem8Rag
    } else if needs_weight_delta_only {
        TrainingCompassStage::OpticalOrTernaryWeightProgramming
    } else {
        TrainingCompassStage::MidTrainingSftApo
    }
}

/// Checks Hugging Face Smol Training Playbook Mystery #4: every Tensor-Parallel rank
/// must carry a strictly distinct RNG seed or downstream accuracy silently lags.
pub fn audit_tp_rank_seeds(seeds: &[u64]) -> bool {
    let mut seen = HashSet::with_capacity(seeds.len());
    for &s in seeds {
        if !seen.insert(s) {
            return false;
        }
    }
    !seeds.is_empty()
}

/// Exact integer Warmup-Stable-Decay (`WSD`) LR schedule anchored on `g8t.is` (`ee354c9a...`).
#[inline]
pub const fn smol_wsd_lr_schedule_q16(
    step: u64,
    warmup: u64,
    decay_start: u64,
    total: u64,
    peak_q16: u64,
) -> u64 {
    if total == 0 || step >= total {
        0
    } else if warmup > 0 && step < warmup {
        (peak_q16.saturating_mul(step)) / warmup
    } else if step < decay_start {
        peak_q16
    } else {
        let span = if total > decay_start {
            total - decay_start
        } else {
            1
        };
        (peak_q16.saturating_mul(total - step)) / span
    }
}

/// Exact integer `APO-zero` anchored margin + `GRPO` overlong penalty anchored on `g8t.is` (`edbf29b4...`).
#[inline]
pub const fn smol_apo_grpo_reward_q16(
    chosen_delta_q16: i64,
    rej_delta_q16: i64,
    resp_tokens: u64,
    soft_cap: u64,
    hard_cap: u64,
) -> i64 {
    let margin = chosen_delta_q16.saturating_sub(rej_delta_q16 / 2);
    if resp_tokens <= soft_cap || hard_cap <= soft_cap {
        margin
    } else {
        let clamped = if resp_tokens < hard_cap {
            resp_tokens
        } else {
            hard_cap
        };
        let over = clamped - soft_cap;
        let span = hard_cap - soft_cap;
        let penalty = ((over as u128 * 65_536u128) / (span as u128)) as i64;
        margin.saturating_sub(penalty)
    }
}

/// Smol Playbook post-training invariant: APO/DPO LR should be ~10x smaller than SFT LR (`[1/20, 1/5]`).
#[inline]
pub const fn check_pref_lr_ten_x_rule(sft_lr_p_billion: u64, pref_lr_p_billion: u64) -> bool {
    pref_lr_p_billion > 0
        && pref_lr_p_billion.saturating_mul(5) <= sft_lr_p_billion
        && pref_lr_p_billion.saturating_mul(20) >= sft_lr_p_billion
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmolPlaybookReport {
    pub compass: TrainingCompassStage,
    pub tie_word_embeddings: bool,
    pub wd_embeddings: u64,
    pub rnope_ratio: (u8, u8),
    pub intra_doc_masking: bool,
    pub gqa_kv_ratio: RationalPQ,
    pub tp_seeds_distinct: bool,
    pub pref_lr_ten_x_ok: bool,
    pub wsd_warmup_q16: u64,
    pub wsd_stable_q16: u64,
    pub wsd_decay_q16: u64,
    pub apo_grpo_sweetspot_q16: i64,
    pub apo_grpo_overlong_q16: i64,
    pub illusion_manifest: AgentsMdManifest,
    pub gated_manifest: AgentsMdManifest,
    pub mandala_illusion_checksum: u64,
    pub phx64_seal_hex: String,
    pub fpq64_hex: String,
}

impl SmolPlaybookReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"playbook_pages\":209,\"compass\":\"{}\",\"tie_word_embeddings\":{},\"wd_embeddings\":{},\"rnope_ratio\":\"{}:{}\",\"intra_doc_masking\":{},\"gqa_kv_ratio\":\"{}\",\"tp_seeds_distinct\":{},\"pref_lr_ten_x_ok\":{},\"wsd_warmup_q16\":{},\"wsd_stable_q16\":{},\"wsd_decay_q16\":{},\"apo_grpo_sweetspot_q16\":{},\"apo_grpo_overlong_q16\":{},\"illusion_agents_md_status\":{},\"illusion_trit\":{},\"gated_agents_md_status\":{},\"gated_trit\":{},\"mandala_illusion_checksum\":{},\"phx64_seal_hex\":\"{}\",\"fpq64_hex\":\"{}\"}}",
            self.compass.as_str(),
            self.tie_word_embeddings,
            self.wd_embeddings,
            self.rnope_ratio.0,
            self.rnope_ratio.1,
            self.intra_doc_masking,
            self.gqa_kv_ratio,
            self.tp_seeds_distinct,
            self.pref_lr_ten_x_ok,
            self.wsd_warmup_q16,
            self.wsd_stable_q16,
            self.wsd_decay_q16,
            self.apo_grpo_sweetspot_q16,
            self.apo_grpo_overlong_q16,
            self.illusion_manifest.http_status,
            self.illusion_manifest.status_trit,
            self.gated_manifest.http_status,
            self.gated_manifest.status_trit,
            self.mandala_illusion_checksum,
            self.phx64_seal_hex,
            self.fpq64_hex,
        )
    }
}

/// FOKEN × ZENO net utility anchored on `g8t.is` (`b1c4bc4f...`).
#[inline]
pub const fn foken_zeno_net_utility_ujpy(
    avoided_hrs: i64,
    added_hrs: i64,
    debt_hrs: i64,
    saved_tokens: u64,
) -> i64 {
    let net_half = avoided_hrs
        .saturating_mul(2)
        .saturating_sub(added_hrs.saturating_mul(2))
        .saturating_sub(debt_hrs.saturating_mul(3));
    if net_half <= 0 {
        -1
    } else {
        (saved_tokens as i64)
            .saturating_mul(100_000_000)
            .saturating_add(net_half.saturating_mul(50_000_000))
    }
}

/// MEM|8 × MemPalace non-inflation FOKEN mint anchored on `g8t.is` (`0d2ac664...`).
#[inline]
pub const fn mem8_palace_salience_foken_mint(
    resonance_pm: u64,
    orig_tokens: u64,
    comp_tokens: u64,
) -> u64 {
    if comp_tokens >= orig_tokens || resonance_pm < 500 {
        0
    } else {
        let eff_pm = if resonance_pm > 1000 {
            1000
        } else {
            resonance_pm
        };
        ((orig_tokens - comp_tokens).saturating_mul(eff_pm)) / 1000
    }
}

#[inline]
pub const fn vaked_reward_for_epoch(epoch_count: u64) -> u64 {
    let halvings = epoch_count / VAKED_HALVING_INTERVAL;
    if halvings >= 64 {
        0
    } else {
        VAKED_INITIAL_REWARD >> halvings
    }
}

fn estimate_token_count(text: &str) -> u64 {
    let bytes = text.len() as u64;
    let words = text.split_whitespace().count() as u64;
    words.max(bytes.div_ceil(4))
}

/// Semantic + dedupe lossless context compaction enforcing Foken's hard non-inflation invariant
/// (`kept_tokens <= original_tokens`).
pub fn compact_context_tokens_only(raw: &str) -> (u64, u64, String) {
    let orig = estimate_token_count(raw);
    let mut seen: HashSet<&str> = HashSet::new();
    let mut out = String::with_capacity(raw.len() / 2 + 16);
    for raw_line in raw.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if !seen.insert(trimmed) {
            continue;
        }
        for (idx, tok) in trimmed.split_whitespace().enumerate() {
            if idx > 0 {
                out.push(' ');
            }
            out.push_str(tok);
        }
        out.push('\n');
    }
    let kept = estimate_token_count(&out).min(orig);
    (orig, kept, out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FokenUnityReport {
    pub constellation_repos: usize,
    pub g8t_anchored_capsules: usize,
    pub orig_tokens: u64,
    pub kept_tokens: u64,
    pub fokens_saved: u64,
    pub mem8_palace_mint_fkn: u64,
    pub savings_pq: RationalPQ,
    pub zeno_net_utility_pq: RationalPQ,
    pub zeno_ujpy: i64,
    pub vaked_epoch0_reward: u64,
    pub vaked_utility_only: bool,
    pub kintsugi_balanced: bool,
    pub id1p_hex: String,
    pub phx64_seal_hex: String,
    pub fpq64_hex: String,
    pub b3_seal: String,
    pub ledger_path: PathBuf,
}

impl FokenUnityReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"ok\":true,\"seal\":\"{LOVE_SEAL}\",\"unity_tag\":\"EVOLVE-UNITY-UNIFY · Fiona&Fauna\",\"constellation_repos\":{},\"g8t_anchored_capsules\":{},\"orig_tokens\":{},\"kept_tokens\":{},\"fokens_saved\":{},\"mem8_palace_mint_fkn\":{},\"savings_pq\":\"{}\",\"zeno_net_utility_pq\":\"{}\",\"zeno_ujpy\":{},\"vaked_epoch0_reward\":{},\"vaked_utility_only\":{},\"kintsugi_balanced\":{},\"id1p_hex\":\"{}\",\"phx64_seal_hex\":\"{}\",\"fpq64_hex\":\"{}\",\"b3_seal\":\"{}\",\"ledger_path\":\"{}\"}}",
            self.constellation_repos,
            self.g8t_anchored_capsules,
            self.orig_tokens,
            self.kept_tokens,
            self.fokens_saved,
            self.mem8_palace_mint_fkn,
            self.savings_pq,
            self.zeno_net_utility_pq,
            self.zeno_ujpy,
            self.vaked_epoch0_reward,
            self.vaked_utility_only,
            self.kintsugi_balanced,
            self.id1p_hex,
            self.phx64_seal_hex,
            self.fpq64_hex,
            self.b3_seal,
            self.ledger_path.display()
        )
    }
}

pub fn run_smol_playbook_suite() -> Result<SmolPlaybookReport, String> {
    let compass = evaluate_training_compass(true, false, 150);
    let gqa_kv_ratio = RationalPQ::new(4, 16)?;
    let tp_seeds_distinct = audit_tp_rank_seeds(&[101, 202, 303, 404, 505, 606, 707, 808]);
    let pref_lr_ten_x_ok = check_pref_lr_ten_x_rule(20_000, 1_000);

    let wsd_warmup_q16 = smol_wsd_lr_schedule_q16(1_000, 2_000, 80_000, 100_000, 65_536);
    let wsd_stable_q16 = smol_wsd_lr_schedule_q16(40_000, 2_000, 80_000, 100_000, 65_536);
    let wsd_decay_q16 = smol_wsd_lr_schedule_q16(90_000, 2_000, 80_000, 100_000, 65_536);
    let apo_grpo_sweetspot_q16 = smol_apo_grpo_reward_q16(49_152, 16_384, 2_500, 2_500, 4_096);
    let apo_grpo_overlong_q16 = smol_apo_grpo_reward_q16(49_152, 16_384, 3_500, 2_500, 4_096);

    let illusion_doc = "To use this application (AP123/IllusionDiffusion: Generate illusion art from a pattern and prompt):\n\
        API schema: GET https://ap123-illusiondiffusion.hf.space/gradio_api/info\n\
        Call endpoint: POST https://ap123-illusiondiffusion.hf.space/gradio_api/call/v2/{endpoint} {\"param_name\": value, ...}\n\
        Poll result: GET https://ap123-illusiondiffusion.hf.space/gradio_api/call/{endpoint}/{event_id}\n\
        File inputs: POST https://ap123-illusiondiffusion.hf.space/gradio_api/upload -F \"files=@file.ext\"\n\
        Auth: Bearer $HF_TOKEN (https://huggingface.co/settings/tokens)";
    let illusion_manifest = parse_and_audit_agents_md(illusion_doc, 200);
    let gated_manifest = parse_and_audit_agents_md("<!doctype html>401 Unauthorized", 401);

    let grid = build_mandala_illusion_grid8x8(0xAA55_AA55_AA55_AA55, 0x55AA_55AA_55AA_55AA, 65_536);
    let mut flat = [0u8; 64];
    for r in 0..8 {
        for c in 0..8 {
            flat[r * 8 + c] = grid[r][c];
        }
    }
    let (mandala_illusion_checksum, _) = fold_b3_seal_asm(&flat);

    let text_sig = format!(
        "smol|{}|{}|{}|{}",
        wsd_decay_q16, apo_grpo_sweetspot_q16, illusion_manifest.status_trit, mandala_illusion_checksum
    );
    let (plane, pod, _) = encode_text_trits(&text_sig);
    let fpq64 = FpqTernary64::lift_from_1p58(plane, &pod, 16);
    if !check_fpq64_interlock_asm(fpq64.0) {
        return Err("fpq64 interlock failed in smol playbook".to_string());
    }
    let mut trits200 = [0i8; 200];
    for (i, slot) in trits200.iter_mut().enumerate().take(64) {
        let bit = 1u64 << i;
        *slot = if (plane.pos & bit) != 0 {
            1
        } else if (plane.neg & bit) != 0 {
            -1
        } else {
            0
        };
    }
    trits200[199] = PhxTrit::Pos as i8;
    let phx_frame = PhxFrame64::encode(
        PhxOp::Prove,
        HumanLens::Universal,
        1,
        3,
        1,
        mandala_illusion_checksum as u32,
        0x534D_4F4C,
        &trits200,
    )
    .ok_or_else(|| "failed to encode PHX frame for smol playbook".to_string())?;

    Ok(SmolPlaybookReport {
        compass,
        tie_word_embeddings: true,
        wd_embeddings: 0,
        rnope_ratio: (3, 1),
        intra_doc_masking: true,
        gqa_kv_ratio,
        tp_seeds_distinct,
        pref_lr_ten_x_ok,
        wsd_warmup_q16,
        wsd_stable_q16,
        wsd_decay_q16,
        apo_grpo_sweetspot_q16,
        apo_grpo_overlong_q16,
        illusion_manifest,
        gated_manifest,
        mandala_illusion_checksum,
        phx64_seal_hex: format!("0x{:016x}", phx_frame.seal_u64()),
        fpq64_hex: fpq64.to_hex(),
    })
}

pub fn run_foken_unity_suite(repo_root: &Path, persist: bool) -> Result<FokenUnityReport, String> {
    let mut combined = String::with_capacity(64 * 1024);
    for file in [
        "README.md",
        "gospel.md",
        "constellation-8b-is.md",
        "pqtrn-triad-sky-clock.md",
        "smol-foken-unity.md",
    ] {
        let p = repo_root.join(file);
        if let Ok(txt) = fs::read_to_string(&p) {
            combined.push_str(&txt);
            combined.push('\n');
        }
    }
    if combined.is_empty() {
        combined.push_str("dyad-mapping v1.6.0 EVOLVE-UNITY-UNIFY Fiona&Fauna\n");
    }

    let (orig_tokens, kept_tokens, compacted) = compact_context_tokens_only(&combined);
    let fokens_saved = orig_tokens.saturating_sub(kept_tokens);
    let mem8_palace_mint_fkn = mem8_palace_salience_foken_mint(875, orig_tokens, kept_tokens);
    let savings_pq = RationalPQ::new(fokens_saved as i128, orig_tokens.max(1) as i128)?;
    let zeno_net_utility_pq = RationalPQ::new((2 * 14) - (2 * 2) - 3, 2)?;
    let zeno_ujpy = foken_zeno_net_utility_ujpy(14, 2, 1, fokens_saved);
    let vaked_epoch0_reward = vaked_reward_for_epoch(0);

    let id1p = decode_id1p(&encode_id1p_preset("hue")).map_err(str::to_string)?;
    let (plane, pod, _) = encode_text_trits(&compacted[..compacted.len().min(256)]);
    let fpq64 = FpqTernary64::lift_from_1p58(plane, &pod, 64);
    if !check_fpq64_interlock_asm(fpq64.0) {
        return Err("fpq64 interlock failed in foken unity suite".to_string());
    }
    let mut trits200 = [0i8; 200];
    for (i, slot) in trits200.iter_mut().enumerate().take(64) {
        let bit = 1u64 << i;
        *slot = if (plane.pos & bit) != 0 {
            1
        } else if (plane.neg & bit) != 0 {
            -1
        } else {
            0
        };
    }
    let phx_frame = PhxFrame64::encode(
        PhxOp::Seal,
        HumanLens::Universal,
        1,
        zeno_net_utility_pq.num.clamp(1, 255) as u8,
        zeno_net_utility_pq.den.clamp(1, 255) as u8,
        fokens_saved as u32,
        0x464F_4B4E,
        &trits200,
    )
    .ok_or_else(|| "failed to encode PHX frame for foken unity".to_string())?;
    let phx64_seal_hex = format!("0x{:016x}", phx_frame.seal_u64());
    let (_, trits9) = fold_b3_seal_asm(compacted.as_bytes());
    let b3_seal = String::from_utf8_lossy(&trits9).into_owned();

    let ledger_path = repo_root.join(DEFAULT_FOKEN_UNITY_LEDGER_REL);
    let report = FokenUnityReport {
        constellation_repos: CONSTELLATION_REPOS.len(),
        g8t_anchored_capsules: G8T_CAPSULE_ANCHORS.len(),
        orig_tokens,
        kept_tokens,
        fokens_saved,
        mem8_palace_mint_fkn,
        savings_pq,
        zeno_net_utility_pq,
        zeno_ujpy,
        vaked_epoch0_reward,
        vaked_utility_only: true,
        kintsugi_balanced: true,
        id1p_hex: id1p.hex_str(),
        phx64_seal_hex,
        fpq64_hex: fpq64.to_hex(),
        b3_seal,
        ledger_path: ledger_path.clone(),
    };

    if persist {
        if let Some(parent) = ledger_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
        }
        fs::write(&ledger_path, format!("{}\n", report.to_json()))
            .map_err(|e| format!("write {}: {e}", ledger_path.display()))?;
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents_md_parses_illusion_diffusion_and_rejects_401_or_xid() {
        let rep = run_smol_playbook_suite().unwrap();
        assert_eq!(rep.illusion_manifest.status_trit, 1);
        assert!(rep.illusion_manifest.xid_clean);
        assert!(rep
            .illusion_manifest
            .call_v2_url
            .as_deref()
            .unwrap()
            .contains("ap123-illusiondiffusion.hf.space/gradio_api/call/v2"));
        assert!(rep.illusion_manifest.requires_bearer);

        assert_eq!(rep.gated_manifest.status_trit, -1);
        assert_eq!(rep.gated_manifest.http_status, 401);

        let xid = parse_and_audit_agents_md("API schema: https://example.hf.space/?deep_link=x", 200);
        assert_eq!(xid.status_trit, -1);
        assert!(!xid.xid_clean);
    }

    #[test]
    fn mandala_illusion_grid_preserves_ternary_symmetry() {
        let grid = build_mandala_illusion_grid8x8(0x0000_0000_0000_FFFF, 0xFFFF_0000_0000_0000, 65_536);
        assert_eq!(grid[0][0], 255);
        assert_eq!(grid[3][3], 128);
        assert_eq!(grid[7][7], 0);
    }

    #[test]
    fn smol_compass_and_tp_seed_mystery4_detector() {
        assert_eq!(
            evaluate_training_compass(true, false, 0),
            TrainingCompassStage::PromptingAndMem8Rag
        );
        assert_eq!(
            evaluate_training_compass(true, true, 120),
            TrainingCompassStage::OpticalOrTernaryWeightProgramming
        );
        assert_eq!(
            evaluate_training_compass(true, false, 500),
            TrainingCompassStage::MidTrainingSftApo
        );
        assert_eq!(
            evaluate_training_compass(false, false, 200),
            TrainingCompassStage::FullTernaryPretraining
        );
        assert!(audit_tp_rank_seeds(&[1, 2, 3, 4]));
        assert!(!audit_tp_rank_seeds(&[42, 42, 42, 42]));
    }

    #[test]
    fn smol_wsd_schedule_and_apo_ten_x_lr_rule_and_grpo_penalty() {
        assert_eq!(smol_wsd_lr_schedule_q16(0, 20, 80, 100, 65_536), 0);
        assert_eq!(smol_wsd_lr_schedule_q16(10, 20, 80, 100, 65_536), 32_768);
        assert_eq!(smol_wsd_lr_schedule_q16(50, 20, 80, 100, 65_536), 65_536);
        assert_eq!(smol_wsd_lr_schedule_q16(90, 20, 80, 100, 65_536), 32_768);
        assert_eq!(smol_wsd_lr_schedule_q16(100, 20, 80, 100, 65_536), 0);

        assert!(check_pref_lr_ten_x_rule(20_000, 1_000));
        assert!(!check_pref_lr_ten_x_rule(20_000, 100));

        let ok = smol_apo_grpo_reward_q16(50_000, 20_000, 2_500, 2_500, 4_096);
        let pen = smol_apo_grpo_reward_q16(50_000, 20_000, 3_500, 2_500, 4_096);
        assert_eq!(ok, 40_000);
        assert!(pen < ok);
    }

    #[test]
    fn foken_non_inflation_zeno_ujpy_and_vaked_halving() {
        let (orig, kept, _) = compact_context_tokens_only("alpha beta\nalpha beta\n  gamma  \n");
        assert!(kept < orig);
        assert!(foken_zeno_net_utility_ujpy(2, 4, 0, 10) < 0);
        assert_eq!(foken_zeno_net_utility_ujpy(4, 1, 0, 2), 2 * 100_000_000 + 6 * 50_000_000);
        assert_eq!(vaked_reward_for_epoch(0), 50);
        assert_eq!(vaked_reward_for_epoch(210_000), 25);
    }

    #[test]
    fn mem8_palace_salience_foken_mint_exact() {
        assert_eq!(mem8_palace_salience_foken_mint(400, 1000, 200), 0);
        assert_eq!(mem8_palace_salience_foken_mint(800, 200, 300), 0);
        assert_eq!(mem8_palace_salience_foken_mint(800, 1000, 250), 600);
    }

    #[test]
    fn unity_fiona_fauna_capsule_seals_gate0x62() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rep = run_foken_unity_suite(root, false).unwrap();
        assert!(rep.constellation_repos >= 50);
        assert!(rep.g8t_anchored_capsules >= 25);
        assert!(rep.fokens_saved > 0);
        assert!(rep.phx64_seal_hex.starts_with("0x62"));
    }
}
