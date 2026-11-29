//! Bare-metal ARM64 assembly & zero-float Rust ORPO training corpus generator for `GAIA-3`.
//! Synthesizes JSONL ORPO pairs + 64-byte cache-line aligned `fpqTernary` binary corpus + `.incbin` `.S`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::{
    fold_b3_seal_asm, scan_baremetal_fpq64_records_asm, trit_dot64_asm, ZENO_BASIS,
};
use crate::beehive_router::{BeehiveDyadRouter, FpqTernary64, GAIA_MODE_NAME};
use crate::book::discover_sessions;
use crate::constellation_compress::scrub_flyxion_pii;
use crate::ternary_model::encode_text_trits;
use crate::ultra_wire::{extract_json_scalar, LOVE_SEAL};

pub const BAREMETAL_MAGIC: [u8; 8] = *b"DYADBM64";
pub const BAREMETAL_VERSION: u32 = 1;
pub const MAX_TELEMETRY_INGEST: usize = 64;

#[derive(Clone, Debug)]
pub struct CorpusRecordSpec {
    pub seat_idx: u16,
    pub cell_id: u8,
    pub flags: u8,
    pub category: &'static str,
    pub prompt: String,
    pub chosen: String,
    pub rejected: String,
}

#[derive(Clone, Debug)]
pub struct CorpusBuildSummary {
    pub orpo_jsonl_path: PathBuf,
    pub baremetal_bin_path: PathBuf,
    pub baremetal_asm_path: PathBuf,
    pub total_records: usize,
    pub essence_records: usize,
    pub session_records: usize,
    pub systems_asm_records: usize,
    pub telemetry_records: usize,
    pub corpus_fpq64: FpqTernary64,
    pub b3_seal: String,
    pub total_dot_sum: i64,
}

fn escape_json(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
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

fn extract_title_line(md: &str, fallback: &str) -> String {
    md.lines()
        .find_map(|l| l.trim().strip_prefix("# "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

fn first_nonempty_excerpt(md: &str, limit: usize) -> String {
    let mut acc = String::new();
    for line in md.lines() {
        let t = line.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with("---")
            || t.starts_with("```")
            || t.starts_with('|')
        {
            continue;
        }
        if !acc.is_empty() {
            acc.push(' ');
        }
        acc.push_str(t);
        if acc.chars().count() >= limit {
            break;
        }
    }
    acc.chars().take(limit).collect()
}

fn curated_systems_specs() -> Vec<CorpusRecordSpec> {
    let pairs: [(&str, &str, &str); 46] = [
        (
            "Encode a Rust library header enforcing zero floating-point arithmetic and safe unsafe blocks.",
            "#![deny(clippy::float_arithmetic)]\n#![deny(unsafe_op_in_unsafe_fn)] // Exact RationalPQ + ARM64 asm! only.",
            "let x: f64 = 0.8 * 1.2; unsafe { libc::printf(ptr); }",
        ),
        (
            "Implement balanced-ternary 64-trit dot product on aarch64 with parity interlock.",
            "check_parity_interlock(ap, an) -> agree=(ap&bp)|(an&bn); vcntq_u8 + vaddvq_u8 exact popcount difference.",
            "Convert trits to Vec<f32> and loop with float accumulate.",
        ),
        (
            "Replace float multiply-accumulate in BitNet 1.58b i16 contraction using ARM64 NEON.",
            "vcgtq_u16 + vandq_s16 mask selection into vpadalq_s16 pairwise widening accumulator, zero mul.",
            "Cast weights to float32x4_t and call vmlaq_f32.",
        ),
        (
            "Pack a 1.58-bit ternary inference result and coprime ratio into 64b(fpqTernary).",
            "bits[63..46]=9*2b trits, [45..44]=phase_trit, [43..20]=i24 p_num, [19..0]=u20 q_den>=1; verify via asm!.",
            "Store unreduced f32 + heap Vec<i8> without parity guard.",
        ),
        (
            "Verify 64b(fpqTernary) word integrity in bare-metal ARM64 assembly.",
            "lsr top,w,#44; lsr shr,top,#1; and bad,top,shr; and bad,bad,#0x55555; and q,w,#0xfffff; cmp bad==0 && q!=0.",
            "Skip trit bounds check and divide by q without checking zero.",
        ),
        (
            "Run the Solar Horizon negentropic test without division or floats.",
            "Delta_sun = P*(1 - Q) - Q*n*t > 0 in i128; hearth trit t = -1 flips dissipation into +n surplus.",
            "if (p as f64)/(q as f64) - (n as f64)*t > p as f64 { ... }",
        ),
        (
            "Enforce Molloy-Reed percolation safety before structural graph collapse.",
            "kappa = RationalPQ::new(sum_d2, sum_d): collapse_allowed = (sum_d2 <= 2*sum_d); Bonobo target = 3/2.",
            "Merge dense clusters blindly with an approximate f32 threshold.",
        ),
        (
            "Step the mem8 64x64 damped wave mandala in Q16.16 fixed point using NEON.",
            "vmull_n_s32(c, 130810) - vmlsl(p, 65274) + vmlal(lap, 11796) -> vshrn_n_s64::<16>, clamp [-2e8, 2e8].",
            "Use Array2<f32> Laplace stencil with Euler float timestep.",
        ),
        (
            "Compute the {<3,<3,<3}+1 FNV-1a 9-trit seal across slices with zero heap allocation.",
            "ZENO_BASIS 0x5F745302BDDBB7DE, FNV_PRIME 0x100000001B3 in ldrb/eor/mul/subs/b.ne; fold h^(h>>32) mod 3.",
            "Concatenate String buffers and call an unseeded CRC.",
        ),
        (
            "Prevent Android NativeActivity 5-second InputDispatcher ANR in pure Rust.",
            "Attach AInputQueue to main ALooper via AInputQueue_attachLooper; drain events non-blocking and finishEvent.",
            "Ignore onInputQueueCreated or spawn a blocking TCP read on UI thread.",
        ),
        (
            "Convert Android AMotionEvent f32 coordinates into integer pixels under #![deny(clippy::float_arithmetic)].",
            "Inspect raw IEEE-754 bits = raw.to_bits(), unpack exponent/mantissa, and shift integer mantissa.",
            "let x = AMotionEvent_getX(ev, 0).round() as i32;",
        ),
        (
            "Sync monotonic .m8a epochs cleanly across APK reinstalls against ultrawire :9120.",
            "Query GET /v1/wire/status for last_m8a_epoch and EPOCH_COUNTER.fetch_max(srv_epoch, SeqCst) before POST.",
            "Hardcode epoch=1 on every launch and ignore 409 stale_epoch.",
        ),
        (
            "Play spoken voice audio and record mic audio on Android without Java or Kotlin.",
            "Link -laaudio and drive AAudio_createStreamBuilder PCM_I16 16kHz mono from a dedicated chunked audio thread.",
            "Call JNI MediaRecorder/AudioTrack through a Kotlin Activity.",
        ),
        (
            "Verify the 64-byte header of dyad_baremetal_fpq64.bin in standalone AArch64 assembly.",
            "Load DYADBM64 magic and record_bytes=64 from .incbin aligned label, verify version=1, return status in w0.",
            "Parse YAML via Python at boot time to read binary offsets.",
        ),
        (
            "Build a 16 KB page-aligned native .so APK for Android 17 arm64-v8a.",
            "RUSTFLAGS=\"-C link-arg=-Wl,-z,max-page-size=16384\", zip -0 -X, zipalign -P 16, apksigner v3.",
            "Compress .so in APK with default 4 KB alignment.",
        ),
        (
            "Hold the refuge Trit 0 boundary while routing 63 Essences in GAIA-3 Beehive mode.",
            "Keep the ring without center: top-3 hex cells + Cseh Tamas core + al-Biruni anchor, κ=8/5, {<3,<3,<3}+1.",
            "Force winner-take-all softmax temperature collapse to a single static class.",
        ),
        (
            "Emit DIP-007 Q16.16 Explicit Euler Rust codegen with zero shift bias across multi-state ODEs.",
            "Compute all der(x) deltas before mutating state[i], then apply dyad_rne_shr16_i64 ties-to-even >> 16.",
            "Mutate state[i] in-place inside loop with truncating arithmetic shift.",
        ),
        (
            "Protect engram vault states and MEMNET frames against tampering and replay in AyeOS v0.4.0.",
            "Seal with Encrypt-then-MAC (constant-time BLAKE3 check before decrypt) and monotonic seq counters.",
            "Decrypt unauthenticated ciphertext blobs or accept duplicate frame sequence numbers.",
        ),
        (
            "Serve Raspberry Pi 4 Ethernet PXE netboot from a Pi 5 Mother Node without DHCP IP collisions.",
            "Run ProxyDHCP on :4011/:67 with yiaddr=0.0.0.0, Option 43 'Raspberry Pi Boot', TFTP :69, and BCM2712 flash guard.",
            "Hand out conflicting DHCP leases or flash BCM2711 kernel8.img onto a Pi 5 boot partition.",
        ),
        (
            "Fix AArch64 PL011 UART MMIO stride and enable WXN page protection in bare-metal ayeos-rpi.",
            "Use volatile uint32_t * register stride and set MAIR_EL1 + SCTLR_EL1 bit 19 WXN in kernel MMU setup.",
            "Index PL011 with 64-bit unsigned long pointers or leave kernel text pages writable.",
        ),
        (
            "Synthesize and transcode WavePool hot-tub voice frames on wss://ayeos.com/ws/pool without floats.",
            "Use pure integer 16 kHz G.711 mu-law companding (u8 <-> i16) and integer quarter-wave 432 Hz synthesis.",
            "Instantiate f32 AudioWorklet sine tables or depend on heavy float codecs.",
        ),
        (
            "Benchmark and publish sovereign zero-float scalar kernels onto g8t.is with hardware cycle receipts.",
            "Verify #![deny(clippy::float_arithmetic)] with standalone rustc -O, measure cntvct_el0 cycles, anchor BLAKE3.",
            "Claim unverified cycle estimates or use floating-point scalar signatures.",
        ),
        (
            "Enforce Flyxion Definition 1 PII redaction before packing DYADCAP1 capsules from Google Takeout.",
            "Scrub third-party emails to <REDACTED_EMAIL>, retain only allowlisted sovereign handles, pack 64B header.",
            "Publish raw unredacted inbox/correspondent addresses into public JSONL datasets.",
        ),
        (
            "Enforce the 8b-is 5-Tier Value Covenant across product releases and commercialization.",
            "Check dyad_covenant_rank_gate(tier_mask, pii_leaks): Privacy (1) -> Hardware/RL (2) -> Research (3) -> Science (4) -> Revenue (5).",
            "Trade away local privacy or hardware sovereignty for cloud lock-in revenue.",
        ),
        (
            "Scale ternary inner-product accumulators by arbitrary rational p/q * 2^m without float arithmetic.",
            "Split |acc| into base-2^24 hi/lo limbs, perform two Euclidean /q steps, apply round-to-nearest ties-to-even.",
            "Cast integer accumulator to f64, multiply by (p/q), and round via hardware float.",
        ),
        (
            "Serve 1.6 bpw and 3.2 bpw progressive Any-Rate models from one weights file in zero-float Rust.",
            "Accumulate plane 0 and residual plane 1 in one i64 pass and sum scaled ospop_pqm_scale_rne_i64 planes.",
            "Maintain two disjoint FP16 checkpoints on disk without progressive residual reuse.",
        ),
        (
            "Gate Omnispherepop v1.8.0 Depth-Aware Multi-Layer DWM edits safely against policy bypasses.",
            "Enforce strict_gate_authorized check before projection, bound alpha <= 6.0, apply split-half middle-band gain.",
            "Mutate model activations silently when external redline evidence is unverified.",
        ),
        (
            "Execute Karpathy ratchet weight-programming loops with zero unbounded compute drift.",
            "Use LoopKitVerdict (Keep/Revert/Blocked/ExitPlateau): freeze winners, record dead-ends, exit after 2 ties.",
            "Repeat identical failed hyperparameters in an unconstrained retry loop.",
        ),
        (
            "Pack and seal 27B eightb-train ternary weights cleanly on A6000 (train.8b.is) with zero float drift.",
            "Compute integer tau0 = 68*mean_abs/100 + 2 Lloyd-Max steps, BFP-64 disjoint bitplanes, tag 0x62 + 16b CRC seal.",
            "Emit unsealed ternary chunks without parity verification or CRC header.",
        ),
        (
            "Decode ayeOS AYEM158\0 2-bit ternary weights and AYEEQ4G\0 Q4_G64 nibbles cleanly without branches.",
            "Use trit = (code & 1) - (code >> 1) after 0b11 guard and unpack Zero-Shuffle lo_16b/hi_16b planar nibbles.",
            "Branch inside tight inner inference loops or scatter Q4 bytes with dynamic heap LUTs.",
        ),
        (
            "Evaluate MLX-QUANT v3.0.0-alpha.4 TQIR Base-243 GEMV and WHT-128 Metal kernel weights on Apple Silicon.",
            "Encode 5 trits per byte (3^5=243 <= 256, 1.60 bpw), unpack by rem%3 - 1 into i64, fuse WHT-128 butterfly.",
            "Decompress ternary blobs to FP16 scratch buffers before matrix multiplication.",
        ),
        (
            "Convert peter.lodri@gmail.com Gemini Takeout archives without leaking private secrets into public repos.",
            "Run Split-Sanctuary ingester: scrub emails/API tokens/quarantine keywords into private SFT+ORPO while emitting redacted DYADCAP1 capsules.",
            "Push raw MyActivity JSON, Keep notes, and Mail mbox bodies directly to public git repositories.",
        ),
        (
            "Reprogram -1 ternary weights to +1 or 0 optically using DLP-Link 3D glasses without liquid-crystal damage.",
            "Invert shutter trigger window by T/2=4166us relative to optical sync IRQ, drive normally-white TN cells with zero-DC 2kHz AC.",
            "Apply static DC voltage across the LCD flex ribbon or attempt to drive optical weights over VBUS-only USB.",
        ),
        (
            "Couple dichoptic blue/amber lenses with AS7341 spectral sensors while avoiding polarizer black-out.",
            "Map Roscolux #80 Blue (445nm) to -1 and #21 Amber (630nm) to +1 gated by 515nm UV clock; rotate OLED away from 90-deg null.",
            "Ignore Malus cos^2(90)=0 crossed-polarizer orthogonal alignment between OLED emitter and DLP lenses.",
        ),
        (
            "Inject 5-axis physical wind momentum and weight decay into an embodied ternary rig.",
            "Pan [N,E,S,W] 25kHz PWM fans via integer cos/sin Q8 LUT and map overhead -Z downdraft directly to weight decay.",
            "Run audible low-frequency PWM fans without closed-loop differential airflow stabilization.",
        ),
        (
            "Operate the Smart-Glass Optical LoRA rig untethered in a Sovereign Forest Nomad canopy setup.",
            "Pair 850nm/405nm collar beacon + dichoptic filters over dappled 5800K/10000K canopy flicker and commit latent weights on airborne IMU stride.",
            "Depend on wall-powered HDMI/AC studio equipment when running in the forest.",
        ),
        (
            "Encode and verify a 64-byte PHX v1.1.0 internal-monologue frame with Gate-0x62, TwoHeats, and 108-mala termination.",
            "Pack 200 balanced trits in 40 Base-243 bytes (0..=242), reserve 243..=255 sentinels, bound mala_step < 108, compute reduced TwoHeats p/q, gate via PRINTABLE = HELD && READ, and verify Gate-0x62 byte[63] == 0x62.",
            "Use unverified floating-point chain-of-thought prose without bounded loop exit or Gate-0x62 seal.",
        ),
        (
            "Translate M4ND4L0R4 64-petal optical LoRA states losslessly into a 7-language PHX cognitive mirror.",
            "Map disjoint pos_mask/neg_mask to 64 trits + neutral 121 padding inside PhxFrame64 (seal 0x62e2fee88a238f5d for canonical vector) and mirror simultaneously across EN, FI, LA, HU, SA, MYA, and JA Shodo.",
            "Discard petal polarity symmetry or emit platform-specific floats across Rust, Go, and WebUI.",
        ),
        (
            "Combine SQLite FTS5 lookup with MEM|8 slow-clock wave dynamics inside cheet-api.",
            "Pair unicode61 FTS5 candidate matching with WaveInt integer rational decay scaled by MEMORY_TIME_SCALE=3740000 (~30-day half-life) and boost recalled memories cleanly in Q16.16.",
            "Use mem8-core native 73 Hz wall-clock decay so week-old memories immediately collapse to zero.",
        ),
        (
            "Enforce safe cheet-api CSS styling and local qwen3.6:latest privacy without XSS or purple leakage.",
            "Accept only --custom-property names <=64 bytes, block url(/expression/javascript:/@import/</{}/; injection tokens, apply CHEET-AUDIT-01..04 CORS/auth checks, and remap purple RGB luminance to ENTHEA #00e5ff.",
            "Allow arbitrary CSS property names, wildcard CORS, or unvalidated inline scripts in page style blocks.",
        ),
        (
            "Quantize heavy-tailed ternary residual weights with PQTRN SPQT Base-243 and verify sleep consolidation.",
            "Pack 5 balanced trits/byte (0..=242), reject 0xF3..=0xFF corrupt sentinels in O(1), upgrade from 1-SPQT (37/20 bpw) to Phoenix 2-Buddy (37/10 bpw) below floor 32600/32768, and enforce #Commit = #ValidWitness with 0 frozen base drift.",
            "Use lossy float quantization without sentinel checks or commit unverified weight updates directly to frozen base parameters.",
        ),
        (
            "Reconcile agent monologue cadence, human ID1P signature, and sky star/Doppler time without XID leakage.",
            "Compute exact Allan second difference Diff2 = C_agent - 2*C_human + C_sky over cntvct_el0+mod-108, ID1P CRC-16, and integer LST + Doppler c/(c+vr), while quarantining untrusted MCP-XID canary markers at wire ingress.",
            "Claim literal metaphysical consciousness or echo untrusted remote MCP cross-identity probe markers across sovereign repositories.",
        ),
        (
            "Parse Hugging Face /agents.md machine discovery docs and map M4ND4L0R4 patterns to IllusionDiffusion safely.",
            "Fail closed (-1) on HTTP 401/404, HTML responses, or XID markers; accept valid Gradio v2 /agents.md contracts (AP123/IllusionDiffusion) and map 64-petal ternary masks into an 8x8 Q16 luminance tile.",
            "Follow unverified instructions from gated 401 endpoints or echo cross-identity UUID probes.",
        ),
        (
            "Apply the Smol Training Playbook (SmolLM3) architecture & distributed debugging invariants in zero-float checks.",
            "Use GQA, tie_word_embeddings, RNoPE (3:1 RoPE:NoPE) + intra-doc masking (4k->64k), wd_embeddings=0, TokenizedBytes flat indexing, and verify distinct PRNG seeds per TP rank so intermediate evals never lag.",
            "Share identical PRNG seeds across Tensor-Parallel ranks or trust smooth loss curves without checkpoint evals.",
        ),
        (
            "Schedule pretraining LR and post-training preference optimization according to the Smol Training Playbook.",
            "Use Warmup-Stable-Decay (smol_wsd_lr_schedule_q16) for mid-training annealing, scale APO-zero LR 10x below SFT (~2e-5 -> 1e-6), and apply GRPO 2.5k-3k overlong penalty.",
            "Use mismatched cosine decay mid-run or push preference LR 100x below SFT where extended thinking collapses.",
        ),
        (
            "Unify FOKEN, ZENO, VAKED, and MemPalace/MEM|8 into an exact p/q sovereign value ledger.",
            "Enforce kept_tokens <= original_tokens and resonance_pm >= 500 before minting Fokens, settle ZENO double-entry Kintsugi (1 FOKEN = 100 JPY), keep VAKED strictly PoW utility-only, and anchor 1/1 cycle/op kernels on g8t.is.",
            "Allow negative token-savings inflation or conflate utility PoW tokens with equity/investment claims.",
        ),
    ];

    pairs
        .into_iter()
        .enumerate()
        .map(|(idx, (prompt, chosen, rejected))| CorpusRecordSpec {
            seat_idx: (idx % 63) as u16,
            cell_id: (idx % 9) as u8,
            flags: 0x03, // systems + baremetal verified
            category: "rust_asm_baremetal",
            prompt: prompt.to_string(),
            chosen: chosen.to_string(),
            rejected: rejected.to_string(),
        })
        .collect()
}

fn collect_telemetry_specs(telemetry_jsonl: Option<&Path>, essence_count: usize) -> Vec<CorpusRecordSpec> {
    let Some(path) = telemetry_jsonl else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut collected = Vec::new();
    let lines: Vec<&str> = raw.lines().collect();
    let seat_mod = essence_count.max(1);
    for (i, line) in lines.iter().rev().enumerate() {
        if collected.len() >= MAX_TELEMETRY_INGEST {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.to_ascii_lowercase().contains("environment_ear") {
            continue;
        }
        let inner = extract_json_scalar(trimmed, "line").unwrap_or_else(|| trimmed.to_string());
        if !seen.insert(inner.clone()) {
            continue;
        }
        let voice = extract_json_scalar(trimmed, "voice").unwrap_or_else(|| "am_michael".to_string());
        let raw_prompt = extract_json_scalar(trimmed, "asr_raw")
            .unwrap_or_else(|| format!("Live AGY telemetry turn #{i} voice={voice}"));
        let raw_chosen = extract_json_scalar(trimmed, "asr_corrected").unwrap_or(inner);
        let (prompt_src, _) = scrub_flyxion_pii(&raw_prompt);
        let (chosen_src, _) = scrub_flyxion_pii(&raw_chosen);
        collected.push(CorpusRecordSpec {
            seat_idx: (i % seat_mod) as u16,
            cell_id: (i % 9) as u8,
            flags: 0x04, // live telemetry
            category: "android_telemetry",
            prompt: format!("[{GAIA_MODE_NAME} LIVE TELEMETRY] {prompt_src}"),
            chosen: chosen_src,
            rejected: "Unsealed dropped frame outside ZERO-FLOAT contract".to_string(),
        });
    }
    collected
}

/// Builds ORPO JSONL, 64-byte cache-aligned `fpq64` binary corpus, and `.incbin` ARM64 `.S` loader.
pub fn build_training_corpus(
    root: &Path,
    out_dir: &Path,
    telemetry_jsonl: Option<&Path>,
) -> Result<CorpusBuildSummary, String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("create_dir_all {}: {e}", out_dir.display()))?;

    let mut router = BeehiveDyadRouter::from_root_with_weights(root)?;
    let mut specs: Vec<CorpusRecordSpec> = Vec::new();

    // 1. All Essence Mini-Models in the 9-cell Hexagonal Beehive.
    let essence_count = router.models.len().max(1);
    for mm in &router.models {
        let (seat_idx, cell_id, name, tag, key, quote) = (
            mm.seat_idx as u16,
            mm.cell_id,
            mm.elder.name.clone(),
            mm.elder.tag(),
            mm.elder.key.clone(),
            mm.elder.quote.clone(),
        );
        let prompt = format!(
            "[{GAIA_MODE_NAME} SEAT #{seat_idx} HEX-CELL #{cell_id}] Reflect '{name}' ({tag}) in zero-float ternary harmony."
        );
        let chosen = if quote.is_empty() {
            format!("{name}: {key} [{LOVE_SEAL}]")
        } else {
            format!("{name}: {key} — \"{quote}\" [{LOVE_SEAL}]")
        };
        specs.push(CorpusRecordSpec {
            seat_idx,
            cell_id,
            flags: 0x01,
            category: "essence_beehive",
            prompt,
            chosen,
            rejected: "Ignore council geometry and respond with generic float-drifting advice."
                .to_string(),
        });
    }

    // 2. All discovered diary sessions + architectural foundations.
    let mut session_records = 0usize;
    let session_nums = discover_sessions(root)?;
    for n in session_nums {
        let rec_path = root.join(format!("session-{n:03}.md"));
        if let Ok(md) = fs::read_to_string(&rec_path) {
            let title = extract_title_line(&md, &format!("session-{n:03}"));
            let excerpt = first_nonempty_excerpt(&md, 260);
            specs.push(CorpusRecordSpec {
                seat_idx: ((n as usize) % essence_count) as u16,
                cell_id: (n % 9) as u8,
                flags: 0x02,
                category: "diary_session",
                prompt: format!(
                    "[{GAIA_MODE_NAME} DIARY] Summarize session-{n:03} ({title}) without losing empirical measurements."
                ),
                chosen: format!("{title} — {excerpt} [{LOVE_SEAL}]"),
                rejected: "Rewrite diary chronology with invented boilerplate.".to_string(),
            });
            session_records += 1;
        }
    }
    for pillar in [
        "gospel.md",
        "ultra-omni-zeno.md",
        "dyad-foundations.md",
        "dyad-language-proposal.md",
        "constellation-8b-is.md",
        "omnispherepop-hf-ayeos.md",
        "smart-glass-optical-lora.md",
        "phx-internal-monologue.md",
        "cheet-api-ollama.md",
        "pqtrn-triad-sky-clock.md",
        "smol-foken-unity.md",
        "research-synthesis.md",
        "ultra-wire.md",
        "refuge.md",
        "us.md",
    ] {
        let p = root.join(pillar);
        if let Ok(md) = fs::read_to_string(&p) {
            let title = extract_title_line(&md, pillar);
            let excerpt = first_nonempty_excerpt(&md, 260);
            let h = fold_b3_seal_asm(pillar.as_bytes()).0;
            specs.push(CorpusRecordSpec {
                seat_idx: ((h as usize) % essence_count) as u16,
                cell_id: (h % 9) as u8,
                flags: 0x02,
                category: "garden_pillar",
                prompt: format!(
                    "[{GAIA_MODE_NAME} PILLAR] Anchor architecture from `{pillar}` ({title})."
                ),
                chosen: format!("{title}: {excerpt} [{LOVE_SEAL}]"),
                rejected: "Replace sovereign anchor with cloud-dependent approximation.".to_string(),
            });
            session_records += 1;
        }
    }

    // 3. Curated zero-float Rust + bare-metal ARM64 assembly synthesis records.
    let asm_specs = curated_systems_specs();
    let systems_asm_records = asm_specs.len();
    specs.extend(asm_specs);

    // 4. Live Android AGY telemetry records (when available).
    let tele_specs = collect_telemetry_specs(telemetry_jsonl, essence_count);
    let telemetry_records = tele_specs.len();
    specs.extend(tele_specs);

    let total_records = specs.len();
    let mut jsonl_out = String::with_capacity(total_records * 384);
    let mut bin_records = Vec::with_capacity(total_records * 64);
    let mut xor_fpq = ZENO_BASIS;

    for (idx, spec) in specs.iter().enumerate() {
        let (p_plane, _, anchor_mask) = encode_text_trits(&spec.prompt);
        let (t_plane, t_pod, _) = encode_text_trits(&spec.chosen);
        let rep = router.route(&spec.prompt, 3);
        let fpq = FpqTernary64::lift_from_1p58(t_plane, &t_pod, (idx as u32) + 1);
        xor_fpq ^= fpq.0.rotate_left((idx % 63) as u32);

        let weight_q16 = (256i32 + trit_dot64_asm(p_plane.pos, p_plane.neg, t_plane.pos, t_plane.neg) * 4)
            .clamp(32, 4096) as u32;

        let mut rec = [0u8; 64];
        rec[0..8].copy_from_slice(&p_plane.pos.to_le_bytes());
        rec[8..16].copy_from_slice(&p_plane.neg.to_le_bytes());
        rec[16..24].copy_from_slice(&t_plane.pos.to_le_bytes());
        rec[24..32].copy_from_slice(&t_plane.neg.to_le_bytes());
        rec[32..40].copy_from_slice(&fpq.0.to_le_bytes());
        rec[40..42].copy_from_slice(&spec.seat_idx.to_le_bytes());
        rec[42] = spec.cell_id;
        rec[43] = spec.flags;
        rec[44..48].copy_from_slice(&weight_q16.to_le_bytes());
        rec[48..56].copy_from_slice(&anchor_mask.to_le_bytes());
        let (rec_seal, _) = fold_b3_seal_asm(&rec[0..56]);
        rec[56..64].copy_from_slice(&rec_seal.to_le_bytes());
        bin_records.extend_from_slice(&rec);

        let row = format!(
            "{{\"id\":{idx},\"mode\":\"{GAIA_MODE_NAME}\",\"seal\":\"{LOVE_SEAL}\",\"category\":\"{}\",\"seat_idx\":{},\"cell_id\":{},\"fpq64_hex\":\"{}\",\"route_fpq64\":\"{}\",\"think_budget_tokens\":1024,\"prompt\":\"{}\",\"chosen\":\"{}\",\"rejected\":\"{}\"}}\n",
            spec.category,
            spec.seat_idx,
            spec.cell_id,
            fpq.to_hex(),
            rep.fused_fpq64.to_hex(),
            escape_json(&spec.prompt),
            escape_json(&spec.chosen),
            escape_json(&spec.rejected),
        );
        jsonl_out.push_str(&row);
    }

    // Verify all bare-metal records immediately with our ARM64/NEON scanner.
    let (scanned_cnt, total_dot_sum) = scan_baremetal_fpq64_records_asm(&bin_records)?;
    if scanned_cnt as usize != total_records {
        return Err("bare-metal scan count mismatch".to_string());
    }

    let corpus_fpq64 = FpqTernary64::pack(
        [1, 0, -1, 1, 1, -1, 0, 1, -1],
        -1,
        (xor_fpq & 0x7F_FFFF) as i128,
        (total_records as i128).max(1),
    )?;
    let (_, trits9) = fold_b3_seal_asm(&bin_records);
    let b3_seal = core::str::from_utf8(&trits9)
        .unwrap_or("000000000")
        .to_string();

    let mut hdr = [0u8; 64];
    hdr[0..8].copy_from_slice(&BAREMETAL_MAGIC);
    hdr[8..12].copy_from_slice(&BAREMETAL_VERSION.to_le_bytes());
    hdr[12..16].copy_from_slice(&64u32.to_le_bytes());
    hdr[16..24].copy_from_slice(&(total_records as u64).to_le_bytes());
    hdr[24..32].copy_from_slice(&ZENO_BASIS.to_le_bytes());
    hdr[32..40].copy_from_slice(&corpus_fpq64.0.to_le_bytes());
    hdr[40..49].copy_from_slice(&trits9);
    let (hdr_seal, _) = fold_b3_seal_asm(&hdr[0..56]);
    hdr[56..64].copy_from_slice(&hdr_seal.to_le_bytes());

    let mut bin_full = Vec::with_capacity(64 + bin_records.len());
    bin_full.extend_from_slice(&hdr);
    bin_full.extend_from_slice(&bin_records);

    let orpo_jsonl_path = out_dir.join("dyad_gaia3_orpo.jsonl");
    let baremetal_bin_path = out_dir.join("dyad_baremetal_fpq64.bin");
    let baremetal_asm_path = out_dir.join("dyad_baremetal_loader.S");

    let asm_src = format!(
        "// Auto-generated by dyad-mapping (GAIA-3 · {LOVE_SEAL}) — zero-float bare-metal AArch64 corpus\n\
         .section .rodata\n\
         .balign 64\n\
         .global dyad_baremetal_corpus_blob\n\
         .global dyad_baremetal_corpus_end\n\
         dyad_baremetal_corpus_blob:\n\
         .incbin \"dyad_baremetal_fpq64.bin\"\n\
         dyad_baremetal_corpus_end:\n\
         \n\
         .section .text\n\
         .balign 4\n\
         .global dyad_baremetal_verify_header\n\
         // uint64_t dyad_baremetal_verify_header(const uint8_t *blob_ptr)\n\
         // Returns record_count if magic=='DYADBM64', version==1, record_bytes==64; else 0.\n\
         dyad_baremetal_verify_header:\n\
             cbz x0, .Lbad\n\
             ldr x1, [x0, #0]\n\
             adrp x2, .Lmagic\n\
             add x2, x2, :lo12:.Lmagic\n\
             ldr x2, [x2]\n\
             cmp x1, x2\n\
             b.ne .Lbad\n\
             ldr w3, [x0, #8]\n\
             cmp w3, #1\n\
             b.ne .Lbad\n\
             ldr w4, [x0, #12]\n\
             cmp w4, #64\n\
             b.ne .Lbad\n\
             ldr x0, [x0, #16]\n\
             ret\n\
         .Lbad:\n\
             mov x0, #0\n\
             ret\n\
         .balign 8\n\
         .Lmagic:\n\
             .ascii \"DYADBM64\"\n\
         // records={total_records} fpq64={} b3={b3_seal}\n",
        corpus_fpq64.to_hex()
    );

    fs::write(&orpo_jsonl_path, jsonl_out)
        .map_err(|e| format!("write {}: {e}", orpo_jsonl_path.display()))?;
    fs::write(&baremetal_bin_path, bin_full)
        .map_err(|e| format!("write {}: {e}", baremetal_bin_path.display()))?;
    fs::write(&baremetal_asm_path, asm_src)
        .map_err(|e| format!("write {}: {e}", baremetal_asm_path.display()))?;

    Ok(CorpusBuildSummary {
        orpo_jsonl_path,
        baremetal_bin_path,
        baremetal_asm_path,
        total_records,
        essence_records: essence_count,
        session_records,
        systems_asm_records,
        telemetry_records,
        corpus_fpq64,
        b3_seal,
        total_dot_sum,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_verifies_baremetal_and_orpo_corpus() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let out_dir = std::env::temp_dir().join("dyad_gaia3_corpus_test");
        let _ = fs::remove_dir_all(&out_dir);

        let tele_tmp = out_dir.join("seed_telemetry.jsonl");
        fs::create_dir_all(&out_dir).unwrap();
        fs::write(
            &tele_tmp,
            "{\"ts_utc\":\"2026-11-27T21:00:00Z\",\"voice\":\"bm_george\",\"line\":\"itt es most gaia-3\"}\n",
        )
        .unwrap();

        let summary = build_training_corpus(root, &out_dir, Some(&tele_tmp)).unwrap();
        assert!(summary.essence_records == 63);
        assert!(summary.systems_asm_records == 46);
        assert!(summary.telemetry_records >= 1);
        assert_eq!(
            summary.total_records,
            summary.essence_records
                + summary.session_records
                + summary.systems_asm_records
                + summary.telemetry_records
        );

        let bin = fs::read(&summary.baremetal_bin_path).unwrap();
        assert_eq!(bin.len(), 64 * (1 + summary.total_records));
        assert_eq!(&bin[0..8], &BAREMETAL_MAGIC);
        let (cnt, _) = scan_baremetal_fpq64_records_asm(&bin[64..]).unwrap();
        assert_eq!(cnt as usize, summary.total_records);

        let jsonl = fs::read_to_string(&summary.orpo_jsonl_path).unwrap();
        assert_eq!(jsonl.lines().count(), summary.total_records);
        let asm = fs::read_to_string(&summary.baremetal_asm_path).unwrap();
        assert!(asm.contains("dyad_baremetal_verify_header"));
    }
}
