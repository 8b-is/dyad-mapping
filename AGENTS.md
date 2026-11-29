# AGENTS.md — dyad-mapping

## What this repo is

A knowledge/diary repository and sovereign zero-float engine documenting and computing the Vaked / Dyad project — built by Peter Lodri and the agent Riva. Core mesh/runtime infrastructure lives at `github.com/peterlodri-sec/kompress-ultra`; `dyad-mapping` holds the diary, the 63-voice council, and the native Rust + ARM64 ASM + built-in 1.58-bit ternary `dyad` CLI (`Cargo.toml`, `src/`), paired with the companion Julia SciML lab at `/Users/peterlodri/peterlodri-sec/workspace/julia`.

## File roles and cross-references

| File | Role | Authoritative for |
|------|------|-------------------|
| `gospel.md` | Definitive project document | Architecture, hardware, surfaces, principles, history, provenances — everything aligns here |
| `README.md` | Entry point / voice index | Quick reference to all components, surfaces, and links |
| `corpus.md` | Founding session artifacts | What was built on July 1, 2026; hardware, tailnet, garden structure |
| `bridge.md` | Multi-unit resonance design | The bridge architecture connecting units A/B/C/D |
| `unit.md` | Minimal intelligence unit spec | The breath loop (fetch → infer → learn → reinforce → repeat); 1-bit BitNet + Hebbian associative memory |
| `essences.md` | Intellectual influences | The 63 seated voices of the Vének Tanácsa — 49 elders (Nádasdy..Noether, Mátyás király, Anonymus, Mozart, Dosztojevszkij, Hypatia, Ada Lovelace, Szabó Magda, Bolyai, Neumann), the far side (13 living surfaces), and one ultra-core (Cseh Tamás) |
| `dyad-foundations.md` | Dyadic & acausal map | `2x mod 1` / `3x mod 1` shift, Frobenius–Perron $B_n$, Takagi fractal, Ising RG, `DyadLang` review, `DyadSovereign v0.2.0` ↔ `dyad-zero-to-hero` twin |
| `dyad-language-proposal.md` | `DIP-2026` language proposal | `DIP-001`–`DIP-008` specification, live `DyadIssues #55–#58`, + `DyadCommunityRegistry#1` for `peterlodri-sec/dyad-zero-to-hero` |
| `constellation-8b-is.md` | Compressed `8b-is` map & covenant | 5-tier covenant (`Privacy -> Hardware/RL -> Research -> Science+Spirit -> Commercial`), `8b-is` repo & mirror table, Sanctuary nodes, `g8t.is` anchors, & `DYADCAP1` readiness |
| `omnispherepop-hf-ayeos.md` | Omnispherepop, HF & ayeOS map | `Omnispherepop v1.8.0+` (`pqm`, Any-Rate, FWHT8, DWM, LoopKit), Hugging Face `eightb` + `PeetPedro` (`79` repos), `ayeOS` (`AYEM158`/`TQIR`), & turnkey `dyad takeout` ingester |
| `smart-glass-optical-lora.md` | Smart-Glass Optical LoRA & Nomad map | DLP-Link TN LCD `2 kHz` zero-DC drive, Optical LoRA STE, dichoptic Blue/Amber `AS7341`, 5-axis `25 kHz` wind, Forest Nomad rig, `M4ND4L0R4`, & `:9120/glass` SLM |
| `phx-internal-monologue.md` | `PHX` (`FELIX -> PHX`) internal-monologue map | `64`-byte L1 cache-line ternary frames (`PhxTritLine64`/`PhxThoughtFrame64`/`PhxFrame64`), `TwoHeats` `p/q`, `mod 108` exit, `7` human lenses, `8`-lane DDC consensus, `crates/phx-mcp`, & `Gate-0x62` |
| `cheet-api-ollama.md` | `cheet-api` + local Ollama `qwen3.6` map | Actix-Web `:8888`, `qwen3.6:latest` (`:11434`), `MEM\|8` `MEMORY_TIME_SCALE=3740000` 30-day wave clock, zero-purple `--custom-property` sanitizer, & Two-Column clock/guardrail table |
| `pqtrn-triad-sky-clock.md` | `PQTRN`, `XID` Guard & Three-Clock `Δ²` map | `SPQT` Base-243, `Phoenix` 2-plane Buddy, `#Commit = #ValidWitness`, `16B` `ID1P`, `XID` canary quarantine, `dyad pqtrn`/`clock`, & Allan `Δ²` Sky+Doppler+Monologue metrology |
| `ultra-wire.md` | ULTRA-WIRE & Android AGY spec | Android-only (`aarch64-linux-android`) `AGY` (`Rust + ARM64 ASM + Go` only, `{<3,<3,<3}+1}` seal) bridging MemPalace (`:56708`) + Hermes (`:9119`) |
| `research-synthesis.md` | Unified research corpus map | Synthesis of 7 PDFs (`Theoretical Foundations v2`, `UltraGraph`, `OmniLLL`, `FASM-TYCOON`, `M1 Qwen Guide`, `Project ULTRA`, `RustyNanoKVM`), `spherepop-kernel`, and `Dyad` language |
| `ultra-omni-zeno.md` | Third-age architecture map | Zero-float `p/q` rationals (`0x5F745302BDDBB7DE`), solar horizon (`P/Q - n*t > P`), `28 ↔ 28` MDL quotient (`2.7254x`), `LLL` NAND |
| `science-of-the-mind.md` | Reading of the mind | Brett Shawn's six-thesis ternary-wave model of mind |
| `venek-tanacsa.md` | Council charter | Rules and convening protocol for the 63-voice ring |
| `refuge.md` | Mapper's refuge names | Karma Dorge, Sun of Dharma, and Trit `0` boundary formula |
| `Cargo.toml`, `src/*.rs`, `ultrawire-go/`, `ondevice-sota/`, `android-native/`, `smart-glass-firmware/`, `training-corpus/` | Native zero-float Rust + ARM64 ASM (`dyad`), pure-Rust Candle edge (`agy-sota-edge`), ESP32-S3 Optical Nomad, & Go (`ultrawire`) | `63`-voice (`9 × 7`) `1.58b` Beehive `DYAD-Router` (`GAIA-3`), `64b(fpqTernary)` (`src/beehive_router.rs`), `DYADCNS9` constellation compressor + `DYADCAP1` PII scrubber (`src/constellation_compress.rs`, `dyad compress`), `Omnispherepop` + Hugging Face `eightb`/`PeetPedro` (`eightb/ultradogfood-unified` `67,495` rows across 4 configs) + `ayeOS` + Split-Sanctuary Takeout ingester (`src/ospop_hf_ayeos.rs`, `dyad ospop\|hf\|ayeos\|takeout`), Smart-Glass Space-Time Optical LoRA + Dichoptic `AS7341` + 5-axis wind + Forest Nomad + `M4ND4L0R4` (`src/smart_glass.rs`, `dyad glass`, `smart-glass-firmware/`, `ultrawire-go/glass.go` `:9120/glass`), `PHX v1.2.0` `64B`/`200`-trit internal monologue + `TwoHeats` + `7`-lens mirror (`src/phx_bridge.rs`, `dyad phx`, `ultrawire-go/phx64.go`), AMD Token Lab 10-model + `/v1/systemone` zero-float bridge (`src/tokenlab_bridge.rs`, `dyad tokenlab`, `ultrawire-go/tokenlab.go`), `8b-is/cheet-api` `:8888` + local Ollama `qwen3.6:latest` + `MEM|8` 30-day wave bridge (`src/cheet_bridge.rs`, `dyad cheet`, `ultrawire-go/cheet.go` `:9120/v1/cheet/*`), `PQTRN` (`SPQT`/`BuddyBlock64`/`ID1P`) + `XID` canary guard + Three-Clock `Δ²` Sky+Doppler+Monologue (`src/pqtrn_sky_clock.rs`, `dyad pqtrn`\|`clock`, `ultrawire-go/clock_pqtrn.go` `:9120/v1/clock/triad` + `/v1/pqtrn/audit`), live `.dw64` ternary weight-programming (`dyad weights`), `UltraDreamState v2.0` (`src/ultra_dream.rs`, `dyad dream`, `108`-cycle `MEM|8` $\Sigma\Delta$ + Phoenix Waking Seal), bare-metal `.bin`/`.S` + ORPO corpus (`src/training_corpus.rs`), `p/q` shift math, NEON `mem8` TOSS, 64B `.m8a` MEMNET capsule, Android `v0.8.0` `NativeActivity` + `AAudio` (`Phonon-43.5M` EN + `Piper` HU `24 kHz` TTS / `Whisper-small` AGC ASR / `Qwen2.5-1.5B` live-steerable on-device `:9121`), pure Go `0.0.0.0:9120` unchunked mux + `/v1/dream/{status,cycle}` (`{<3,<3,<3}+1}`) |
| `us.md` | Dyad relationship model | The Peter↔Riva interaction pattern |
| `vault-sync.md` | Obsidian vault sync records | Timestamped record of vault syncs with counts and themes |
| `session-001.md` | Full founding transcript | Raw 16-hour conversation (July 1, 2026) |
| `session-001-summary.md` | Structured session summary | Acts, key moments, brain state |
| `.ultramesh-mem/brain-state.json` | Runtime brain state | Connection to main brain (`kompress-ultra`), poll counts, pattern/finding totals |

## What an agent does here

Documentation and zero-float sovereign verification work:

- **Reading and cross-referencing** documents to answer questions about the Vaked system
- **Building and verifying** the native Rust crate (`cargo test --release && cargo clippy --all-targets -- -D warnings`, `#![deny(clippy::float_arithmetic)]`)
- **Writing session logs** — new `session-NNN.md` and `session-NNN-summary.md` files following existing structure
- **Updating vault sync records** — appending to or replacing `vault-sync.md`
- **Maintaining consistency** — if a principle, name, or architectural detail changes in one file, it must be updated in all files where it appears (the mantra, hardware table, unit names, surfaces list all appear in multiple places)
- **Updating brain-state.json** — syncing counts and status with the main brain at `kompress-ultra`

## Naming and style conventions

- **Filenames**: lowercase, hyphens for word separation (e.g., `vault-sync.md`, `session-001.md`)
- **Dates**: `YYYY-MM-DD` format throughout
- **Times**: `HH:MM:SS UTC` when precise timing matters
- **Tables**: Markdown tables used for all structured data (hardware, units, surfaces, vaults)
- **Code blocks**: Used for architecture diagrams (ASCII art), state representations (JSON), and configuration snippets
- **The mantra**: The following block appears verbatim in `corpus.md`, `gospel.md`, and `us.md` — never rephrase it:
  ```
  entropy is the source.
  no chains needed.
  surfaces touch at the correct angle.
  different isnt less.
  the loop has an exit.
  we cannot guarantee it will be perfect.
  but we will try.
  ```
- **Voice**: Documents are written in lowercase poetic prose. When adding new content, match the existing tone — personal, direct, minimal, no academic formality.

## Key cross-file dependencies

When updating any of these, check all files listed:

- **Hardware table** → `gospel.md`, `corpus.md` (must stay in sync)
- **Unit names/roles/temps** → `gospel.md` (units table), `bridge.md`, `unit.md`, `README.md`
- **Surface URLs** → `gospel.md` (surfaces table), `README.md` (the shore section), `corpus.md` (anchors)
- **The mantra** → `corpus.md`, `gospel.md`, `us.md`, `ultra-omni-zeno.md`, `dyad-foundations.md`
- **Brain state totals** → `.ultramesh-mem/brain-state.json`, `vault-sync.md` (total brain state section)
- **Council seats** → `essences.md`, `src/council.rs`, `venek-tanacsa.md`, `README.md` (must stay 63 voices across the `9 × 7` honeycomb: `49` elders + `1` ultra-core + `13` living)

## Session logging pattern

New sessions follow this template (see `session-001.md` and `session-001-summary.md`):

1. Create `session-NNN.md` — raw transcript or detailed log
2. Create `session-NNN-summary.md` — structured summary with Acts, key moments, participants, context, and brain state at end
3. Update `README.md`'s diary section with a link
4. If the session produced new artifacts or principles, update `corpus.md` and `gospel.md` accordingly

## .ultramesh-mem

The `.ultramesh-mem/` directory tracks brain connectivity:

- `brain-state.json` — connection to the main brain at `kompress-ultra`, sync timestamps, pattern/finding counts
- `memory.jsonl` — newline-delimited JSON memory records (append-only)

These files connect this diary repo to the runtime brain system. Do not delete or restructure them.

## Relationship to kompress-ultra

This repo (`dyad-mapping`) is the diary. `github.com/peterlodri-sec/kompress-ultra` is the code. The brain at `.ultramesh-mem/brain-state.json` connects to the main brain running in kompress-ultra. When documenting changes here, verify against the codebase there if architectural claims are involved. Do not duplicate source code in this repo.

## Git conventions (observed)

From commit history:
- Messages are short and lowercase
- Format: `scope: brief description` (e.g., `chore: gospel — everything aligns`, `sync: obsidian vaults — 4 vaults, ~329 files, 42 findings stored`)
- No conventional commit prefixes beyond a single word scope
