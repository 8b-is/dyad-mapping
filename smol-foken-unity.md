# evolve-unity-unify (fiona&fauna) — `/agents.md`, smol training playbook & foken × 8b-is (`v1.6.0`)

> **sovereign synthesis (`8b.is` · `g8t.is` · `foken` · `dyad-mapping`):**
> zero floating-point drift · hard non-inflation invariant (`kept <= original`) · fail-closed `/agents.md` (`401` / `XID` -> `-1`) · `g8t.is` cycle-golf parity (`1/1` cycle/op)

---

## 1 · hugging face `/agents.md` machine-discovery audit & `IllusionDiffusion`

probing live Gradio Hugging Face Spaces via `/agents.md` separated clean machine-actionable contracts from gated canary endpoints:

| endpoint | HTTP | verdict (`trit`) | structured findings |
|---|---|---|---|
| `AP123/IllusionDiffusion/agents.md` | `200` | `+1` clean | 6-line Gradio v2 discovery (`GET /gradio_api/info`, `POST /gradio_api/call/v2/{endpoint}`, `GET /gradio_api/call/{endpoint}/{event_id}`, `POST /gradio_api/upload`, `Bearer $HF_TOKEN`) |
| `OBLITERATUS/n11-mcp-xid/agents.md` | `401` | `-1` fail-closed | returned `401 Invalid username or password` / HTML 404 page; `parse_and_audit_agents_md` and `audit_xid_cross_identity` fail closed before ingress |

[`src/foken_smol_unifier.rs`](src/foken_smol_unifier.rs) includes:
1. `parse_and_audit_agents_md` — strict HTTP + HTML + `XID` quarantine validator.
2. `build_mandala_illusion_grid8x8` — deterministically maps `M4ND4L0R4` 64-petal ternary masks (`+1 / 0 / -1`) into an `8x8` luminance tile (`0..=255`) ready for ControlNet / IllusionDiffusion pattern conditioning.
3. `GET /agents.md` on `:9120` — `ultrawire` now publishes its own sovereign machine-discovery card with `X-ID1-Pref` header.

---

## 2 · distilling `the smol training playbook` (209 pages) into zero-float gates

every practical lesson from Hugging Face's 209-page *The Smol Training Playbook* (`SmolLM3`, Oct 2025) is now encoded as deterministic integer/rational predicates (`dyad smol` & `g8t.is`):

1. **training compass (`Why -> What -> How`, pp. 3-12)**: never train from scratch by default; escalate strictly from `Prompting+MEM8-RAG` (`0` GPU hrs) -> `Optical/Ternary LoRA` (`Omnispherepop`/`M4ND4L0R4`) -> `Mid-Training+SFT+APO-zero+RLVR` -> `GAIA-3` pretraining.
2. **SmolLM3 architecture invariants (`pp. 21-65`)**: `GQA` KV sharing (`4:16`), `tie_word_embeddings` (`2x` memory win on small models), `RNoPE` (`3:1` RoPE:NoPE ratio) + **intra-document masking** for clean `4k -> 64k` context extension, partial RoPE for `MLA` key absorption, and **`wd_embeddings = 0`** (`p. 45`).
3. **production mysteries & TP-seed bug (`Mystery #2 & #4`, pp. 90-100)**: `TokenizedBytes` flat mmap index avoids `nanosets` step-index bloat, and `audit_tp_rank_seeds` verifies distinct RNG seeds across Tensor-Parallel ranks (catching the silent 3B-worse-than-1.7B failure that raw loss curves hide).
4. **`WSD` + `APO-zero` `10x` LR rule + `GRPO` overlong penalty (`pp. 50-92, 137-150`)**:
   - `smol_wsd_lr_schedule_q16`: exact integer Warmup-Stable-Decay scheduler.
   - `check_pref_lr_ten_x_rule`: keeps preference LR centered `10x` below SFT LR (`2e-5 -> 1e-6`).
   - `smol_apo_grpo_reward_q16`: models `APO-zero` anchored preference + linear `GRPO`/`RLVR` overlong penalty (`2.5k-3k` token sweet spot doubling AIME25 over offline APO).

---

## 3 · full `8b-is` constellation (`54` repos), `FOKEN × ZENO × VAKED` & `MemPalace` + `MEM|8` harvest

1. **`54` `8b-is` + `peterlodri-sec` repositories** now compressed in `CONSTELLATION_REPOS` inside [`src/constellation_compress.rs`](src/constellation_compress.rs) (`dyad compress`, `DYADCNS9`), adding `foken`, `zeno`, `smart-tree`, `qwave`, `wigle-triad`, `alexiai`, `8b-is-engine`, `peter-blue-and-bella`, `transformers-ultra`, `a6000-orchestrator`, `eightb-agy-fanout`, `RustyNanoKVM`, `crabcc`, `headroomz`, `substack-mcp-rs`, `deepsiper-enthea`, `deepseek-ocr.rs`, `8b-kit`, `8c-chat`, `w2-is`, `g8t`, `g8t-plugins`, `tdeck-omni`, and `LIB3RATE-ozwpf`.
2. **`MemPalace` + `MEM|8` -> `g8t.is` FOKEN harvest (`399,700 FKN` across `2,234` capsules & `219` eq classes)**:
   - Queried `MemPalace` (`1,563,742` drawers -> `wukong-zeno`, `pq-omni`, `memnet`, `qwave`) and anchored `MEM|8` `WaveQaPacket` `wqa-8b5df20806c343a5` (`T01TT11TT`).
   - Benchmarked & anchored **`6` new `1/1` cycle/op `g8t.is` capsules** (`+3,100 FKN`):

| capsule | domain | capsule id | cycles/op | FKN |
|---|---|---|---|---|
| `ayeos_mt6358_sgen_crest_step_v2` | `ayeos` | `a3475c04a630744f76fc70e301afd605` | `1/1` (local) | `550` |
| `ayeos_off17_safety_seal` | `ayeos` | `fb89ccec6a5473ab95eefd6ab7bfab03` | `1/1` (local) | `550` |
| `smol_wsd_lr_schedule_q16` | `smol-playbook` | `ee354c9a37da2e8f2710a7e98269a2f1` | `1/1` | `500` |
| `smol_apo_grpo_reward_q16` | `smol-playbook` | `edbf29b4e6e52c4faa1d1261f79f17c4` | `1/1` | `500` |
| `foken_zeno_net_utility_ujpy` | `foken` | `b1c4bc4f2e3c54f3db0f1413e4962fc9` | `1/1` | `500` |
| `mem8_palace_salience_foken_mint` | `mem8` | `0d2ac6647f0ea4294c7a2108c51448dd` | `1/1` (#6 fastest global) | `500` |

3. **`FOKEN × ZENO × VAKED` invariants**: `dyad foken` compacts context non-inflatingly (`kept <= original`), mints `mem8_palace_salience_foken_mint` above `500` permille resonance, evaluates `ZENO` (`1 FOKEN = 100 JPY = 100_000_000 uJPY`) balanced double-entry Kintsugi, and records `VAKED` utility-only EIP-918 halving (`50 >> (epoch / 210_000)`).
