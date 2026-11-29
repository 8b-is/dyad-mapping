# omnispherepop, hugging face `eightb` + `PeetPedro`, and `ayeOS` family synthesis

wired directly in zero-float Rust inside [`src/ospop_hf_ayeos.rs`](src/ospop_hf_ayeos.rs) (`dyad ospop`, `dyad hf`, `dyad ayeos`, `dyad takeout`) and sealed under the 5-tier covenant (`{<3,<3,<3}+1}`).

---

## 1. `omnispherepop` (`8b-is/omnispherepop`, `v1.8.0+`, `f81ed92`)

weight programming treats neural weights like versioned source code with deterministic replay and zero `unsafe`:

| capability | implementation | verified benchmark / receipt |
|---|---|---|
| zero-float `p/q * 2^m` kernel | `pqm_scale_rne_i64` (`src/pqm.rs` -> `ospop_pqm_scale_rne_i64`) | base-`2^24` two-limb Euclidean division + RNE (`g8t.is`: `fbfcf02eb8c524234ff873b579b81ac2`, `534` B, `171` insns) |
| Any-Rate progressive (`arXiv:2611.34402`) | `1..4` nested Base-243 (`pack5`) residual planes (`1.6 -> 3.2 -> 4.8 bpw`) in one `.ospop.safetensors` | `10.77x` 3-plane MSE drop (`0.3496 -> 0.0842 -> 0.03246`) |
| SmoothQuant + 1D/2D Walsh-Hadamard | radix-8 FWHT (`ospop_fwht8_inplace_i64`) + `SQ(alpha=0.5)` | `3.99x` full-model `28/28` layer KL drop (`11.76 -> 2.94`) |
| JNSP multi-skill orthogonality (`arXiv:2611.17103`) | order-invariant ternary skill diffs `[Math RLVR + s3-maze MARL + DWM]` | `cos = -0.00001` across 28 `Qwen3-1.7B` layers (`0.00 pp` interference) |
| Depth-Aware Multi-Layer DWM (`arXiv:2611.21655`) | `ospop_dwm_split_band_q15` (`alpha <= 6.0`, middle-band scaling, fail-closed `--strict-gate`) | blocks when external redline authorization is absent |
| `OmnispherepopRCOAnyRate` Dyad twin | `docs/dyad/omnispherepop_rco_anyrate.dyad` + `verification_receipt.json` | `7/7` MTK vs Q16.16 checks passed (`2.97 bpw` vs `2.40 bpw` causal separation) |
| LoopKit ratchet & 14-tool MCP | `KEEP`/`REVERT`/`BLOCKED`/`EXIT_PLATEAU` + Karpathy `llm-wiki` DAG (`ospop-mcp`) | bounded experiment compute with frozen dead-end ledgers |

---

## 2. hugging face `eightb` + `PeetPedro` (`79` public repos, `62,439+` downloads)

all Hugging Face artifacts are tracked natively in [`src/ospop_hf_ayeos.rs`](src/ospop_hf_ayeos.rs) (`dyad hf`) and mirrored onto `train.8b.is/hf` via `mirror_peetpedro_hf.py`:

- **`huggingface.co/eightb`** (`3` models + `4` datasets):
  - `eightb/ultradogfood-unified` (`2026-11-28`, `commit/bd759b40`): **`67,495` total rows** across 4 SOTA 20-column ZSTD Parquet configs: `default` (`39,104`), `mandala_optical_lora` (`200`), `phx_monologue` (`95` compiler-verified `PHX` + `M4ND4L0R4` + `/v1/systemone` rows), and `kernel_sec_reasoning` (`28,096`).
  - `eightb/omni-2026-kernel-sec-reasoning-blend` (`2026-11-28`): `28,096`-row kernel security & systems reasoning blend.
  - `eightb/omnispherepop-benchmarks` (`2026-11-28`, MIT, `34` dl): reproducible 1.58b RLVR, MARL, RCO & Any-Rate benchmarks and `.ospop.safetensors` patches.
  - `eightb/nostd-rust-coder-ternary-engram-v1` (`2026-11-27`, `211` dl): BitNet b1.58 `#![no_std]` Rust coder checkpoint.
  - `eightb/smart-tree` (`2026-11-28`) & `eightb/profile` (`2026-11-27`): sovereign org anchors.
- **`huggingface.co/PeetPedro`** (`41` models [`2,707` dl], `12` datasets [`59,487` dl, `18` likes], `22` Spaces):
  - Top datasets: `PeetPedro/ultrawhale-dogfood` (`41,371` dl, `15` likes, `doi:10.57967/hf/9991`), `PeetPedro/cogitoergosumma-corpus` (`13,206` dl, MIT), `PeetPedro/voice-finetuning` (`2,123` dl), `PeetPedro/music-quant-signs` (`2,089` dl), `PeetPedro/ultradogfood-unified` (`200` dl).
  - Active checkpoints: `PeetPedro/omnispherepop-grpo-lab` (`2026-11-28`), `PeetPedro/foundation64k-v5-muad-dib` (`2026-11-27`, `85` dl), `PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1` (`633` dl), `PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra` (`1,599` dl), `PeetPedro/aurora-8b-voice-burn-rl`, and `PeetPedro/quantal-classroom-1.6` (`182` dl).
- **`eightb-train` `64B@0x62` Seal**: `eightb_seal_litany_64b` implements the integer `tau0 = 68 * mean_abs / 100` + 2 Lloyd-Max refinement steps + disjoint `BFP-64` planes + `0x62` wire seal (`g8t.is`: `eightb_seal_litany_fold_u64` = `f2b119f0f892477bc783ffda6e730acd`, `211` B, `53` insns).

---

## 3. recent `ayeOS` family movements

| repo / node | revision | movement wired into `dyad ayeos` |
|---|---|---|
| `8b-is/ayeos` | `v0.4.0` (`6a0583f`) | `#![deny(clippy::float_arithmetic)]`, Encrypt-then-MAC `BLAKE3`, monotonic MEMNET v2, WavePool `16 kHz` G.711, `SOVEREIGN_ENTERPRISE_AND_GOV_SOLUTIONS.md`, `g8t.is` `ayeos_g8t_snap_v2_seal` |
| `8b-is/ayeos-rpi` | `v0.4.0` (`f23d3ae`) | clean-room `ayeorb-worker` + GitHub description cleaned (0 legacy names), 32-bit PL011 UART, `SCTLR_EL1.WXN`, Pi 5 Sanctuary & Pi 4 ProxyDHCP/TFTP Mother (`172.16.47.47`) |
| `8b-is/ayefire-stress` | `v2.2.0` (`5601d09`, private) | `22/22` release tests pass; RFC2544 & NIST 800-53 bare-metal validation for AyeFire (`172.16.47.67`) |
| `8b-is/MLX-QUANT` | `v3.0.0-alpha.4` (`296d6869`) | fused WHT-128 warp-shuffle + `512B` LUT Base-243 Metal GEMV + NEON TQIR (`1.60 bpw`, `g8t.is`: `50ef054ad187ce4ef5369630b298d9a7`, `173` B, `54` insns) |
| `ayeos_export.py` | `AYEM158` / `AYEEQ4G` | branchless `(code & 1) - (code >> 1)` (`g8t.is`: `679fb24a65b4f15f3f6cb8103af76ac3`, `691` B, `206` insns) + Zero-Shuffle Block-Planar `Q4_G64` + `attestal.proof.v1.json` |
| `ayeos-mcp` / `ayefire-family-hub` | `v0.4.18` (`82e0c89`) | `steward_ayeos_mcp_pq_harmonic_fold` (`432 Hz`) + sovereign `.aye` DNS & Offline Sanctuary Internet |

---

## 4. turnkey split-sanctuary `peter.lodri@gmail.com` takeout ingester

ready to run as soon as the Takeout download completes (`dyad takeout --input <extracted-dir>`):

- ingests all 4 slices (`MyActivity` JSON/HTML, `Google Keep`, authored `Mail/*.mbox`, `AI Studio / Gems / Saved Info`).
- enforces `scrub_sanctuary_strict` (redacting third-party emails, API tokens `AIza`/`ghp_`/`github_pat_`/`hf_`/`sk-`/`xoxb-`) and isolates `--quarantine` topics strictly to private outputs.
- emits private `sft_messages.jsonl`, `orpo_pairs.jsonl`, `dyad_takeout_fpq64.bin` (`DYADBM64`), and `manifest.json` in `.ultramesh-mem/takeout-private/`, while emitting clean public `DYADCAP1` capsules, `gemini_diary_capsules.rs`, and `gemini-takeout-digest.md` in `training-corpus/takeout-public/`.
