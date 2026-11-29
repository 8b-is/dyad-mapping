# research-synthesis — sovereign silicon, structural honesty, living earth, and the `Dyad` language

*mapped by al-biruni · 2026-11-26 · synthesizing the 7 latest research PDFs, `spherepop-kernel`, `juliahub-vaked-dev`, `DyadSovereign.jl`, and the Android-only `dyad-mapping` + `ultrawire-go` stack · `{<3,<3,<3}+1`*

> *ahogy a dolgok vannak* ("as things are") — mathematics, silicon, memory, and living soil obey one zero-float conservation law when the bridge between them refuses illusion.

---

## i. corpus inventory integrated into live code

| source document / repo | pages / date | key theorem / mechanism extracted | where it now lives in runnable code |
|---|---|---|---|
| **Theoretical Foundations of Sovereign Computation, Mathematical Metaphysics, and Boundary Dynamics (v2)** | 18 pp · 2026-11-26 | `mem8` `64×64` damped wave mandala ($c^2=0.18 \le 0.5$, $\gamma=0.004$), `spherepopfold` 9-state complex ternary $\mathcal{T}_{\mathbb{C}}$, multiplier-free POPCNT/NEON contraction, single-cycle parity interlocks (`(BR+ ∧ BR-) ∨ (BI+ ∧ BI-) = 0`), TOSS 9-step ladder `[8,7,6,5,4,4,3,2,1]` | [src/asm_aarch64.rs](src/asm_aarch64.rs) (`check_parity_interlock`, `complex_trit_dot64_asm`, `vpadalq_s16` multiplier-free NEON) & [src/research_unifier.rs](src/research_unifier.rs) (`Mem8WaveMandala`, `ComplexTritPlane64`) |
| **Erdős–Lódri UltraGraph Unified Quantum $p/q$** | 8 pp · 2026-11-18 | Structural Honesty (`--erdos-anomaly`), linear-time exact rational Molloy–Reed percolation $\kappa = \sum d_v^2 / \sum d_v$, Bonobo subcritical target $\kappa = 3/2$ vs supercritical collapse refusal ($\kappa > 2$), The Zero-Float $p/q$ Law | [src/research_unifier.rs](src/research_unifier.rs) (`molloy_reed_kappa`, `agy_star_ring_degrees`) & [DyadSovereign.jl](file:///Users/peterlodri/peterlodri-sec/workspace/julia/DyadSovereign/src/DyadSovereign.jl) (`molloy_reed_kappa`) |
| **OmniLLL Pure-Rust Dashboard & C64 Infinite Canvas** | 9 pp · 2026-11-21 | Zero-Python native pipeline across Rust, ARM64 NEON, Metal/WGSL, FASM, and 64tass | `dyad-mapping` (`#![deny(clippy::float_arithmetic)]`, zero Cargo deps) |
| **FASM-TYCOON ASM Coding Agent Architecture** | 64 pp · 2026-11-21 | Borrow-checked assembly register ownership (`own`, `drop_reg`, `guard_write`), AArch64 `asm!` register alias discipline (`lateout`), Zero-Float Silicon Lock | [src/asm_aarch64.rs](src/asm_aarch64.rs) (`fold_b3_update_asm` whole-slice `ldrb`/`eor`/`mul`/`subs`/`b.ne` loop, `trit_dot64_asm` `lateout`) |
| **M1 Silicon Qwen Finetuning Guide** | 86 pp · 2026-11-18 | Reference-free **ORPO** inside 64 GB unified memory, `<think>` cap $\le 1024$ tokens (DavidAU Cold Fusion), compiler-verified Rust/systems trajectories | [src/android_agy.rs](src/android_agy.rs) (`MAX_THINK_BUDGET_TOKENS = 1024`, `orpo_pair` + `dpo_pair` Android dogfood telemetry) |
| **Project ULTRA (v1.3) Master Monograph & Field Protocol** | 9 pp · 2026-11-18 | Coupled living-root humus (`H_MAOM`), biochar shielding (`C_char`), crumb stability ($\Omega_{\text{crumb}}$), thermodynamic recalcitrance $\mathcal{R}_t \ge 3/4$ ("recal-trance"), ternary salience wake $\Sigma_t \in \{-1, 0, +1\}$, LLL $\delta = 3/4$ | [src/research_unifier.rs](src/research_unifier.rs) (`simulate_ultra_humus_cycle`) & [DyadSovereign.jl](file:///Users/peterlodri/peterlodri-sec/workspace/julia/DyadSovereign/src/DyadSovereign.jl) (`build_ultra_humus_system`, `simulate_ultra_humus_mtk`) |
| **Architecture review — RustyNanoKVM** | 1 p · 2026-11-14 | One unified JSON error/response envelope, single deep verification boundary, mutex-guarded file sinks, honest dropped-frame accounting | [ultrawire-go/server.go](ultrawire-go/server.go) (`writeJSONError`, `fileMu`, `droppedFrames`, coalesced `WriteWSFrame`) & [ultrawire-go/wire.go](ultrawire-go/wire.go) |
| **`spherepop-kernel` × `juliahub-vaked-dev`** | Nov 2026 | Hash-chained `spherepop-trace/1`, Bonobo $\kappa=3/2$ `collapse` gate, `56`-node `28↔28` acausal WebGL2 solver | `dyad research` + `DyadSovereign` `Pkg.test()` + `ultra-wire.md` |

---

## ii. architectural synthesis: the five closed loops for humanity & research

```mermaid
flowchart TB
    Android["1. Android Edge AGY (arm64-v8a ONLY)<br/>kokoro-tiny male TTS · liquid-rust Opus ASR · NativeActivity"]
    GoMux["2. Pure Go ultrawire-go (:9120)<br/>0-alloc VerifyGoEnvelope · coalesced WS · ORPO .jsonl sink"]
    AsmCore["3. Rust + ARM64 asm!/NEON Core<br/>vpadalq_s16 (no mul) · fold_b3_update_asm · mem8 TOSS · κ=3/2 gate"]
    DyadSciML["4. Dyad Language / Julia SciML Lab<br/>Acausal FrictionBrake + UltraHumus MTK ODEs + ForwardDiff"]
    Soil["5. Living Earth & Open Science<br/>Project ULTRA ℛ_t ≥ 3/4 humus · ORPO M1 Max training · 2e.is"]

    Android <-->|"{<3,<3,<3}+1 9-trit b3 sealed frames"| GoMux
    GoMux <-->|"Parity-interlocked C-ABI & CLI"| AsmCore
    AsmCore <-->|"Exact RationalPQ p/q invariants"| DyadSciML
    GoMux -->|"dpo_pair / orpo_pair / think ≤ 1024"| Soil
    DyadSciML -->|"Verified C99 kernels & conservation laws"| Soil
    Soil -->|"Open sovereign checkpoints & soil truth"| Android
```

### 1. exact rational & parity-interlocked silicon (`Rust + ARM64 ASM + Go`)
- **no silent corruption**: `check_parity_interlock` and `check_complex_parity_interlock` reject any overlapping `(+1, -1)` trit word before contraction (`ParityInterlockViolation` in Rust; `i32::MIN` sentinel in `extern "C"` NDK exports).
- **multiplier-free NEON**: `contract64_trit_i16_neon` replaces shift+multiply `vmull_s16` pairs with bitwise masking (`vcgtq_u16` + `vandq_s16`) and pairwise widening accumulate (`vpadalq_s16`), matching `i16::MIN..=i16::MAX` scalar output across `1000/1000` test vectors with zero multiply instructions.
- **hardware-speed `{<3,<3,<3}+1}` sealing**: `fold_b3_update_asm` runs a single tight AArch64 `ldrb`/`eor`/`mul`/`subs`/`b.ne` loop with zero intermediate allocations (`fold_b3_seal_parts_asm`), mirrored bit-for-bit by Go's `0 allocs/op` `VerifyGoEnvelope`.

### 2. structural honesty & percolation gate ($\kappa \le 2$)
- Every collapse or merge can be checked against exact rational Molloy–Reed percolation $\kappa = \frac{\sum d_v^2}{\sum d_v}$.
- Our 12-node Android `AGY` star-ring topology (`[2,2,2,2, 1,1,1,1,1,1,1,1]`) sits cleanly at **Bonobo Target Resonance $\kappa = 24/16 = 3/2$** (`trit = +1`, `bonobo_exact = true`), while dense transitive tangles ($\kappa > 2$) refuse collapse (`trit = -1`).

### 3. `Dyad` language × Project ULTRA living soil
- Acausal physical conservation isn't limited to mechanical shafts and brake pads: the same `ModelingToolkit` / `Dyad` differential-algebraic discipline models photosynthetic liquid-carbon humus synthesis ($H_{\text{MAOM}}$), pyrolytic biochar protection ($C_{\text{char}}$), crumb stability ($\Omega_{\text{crumb}}$), and thermodynamic recalcitrance ($\mathcal{R}_t \ge 3/4$) across **both** exact zero-float Rust (`dyad research`) and continuous Julia SciML (`simulate_ultra_humus_mtk`).

### 4. M1 Max 64 GB ORPO flywheel fed by Android `AGY`
- Every corrected multilingual voice turn on Android `arm64-v8a` lands through `ultrawire-go`'s mutex-protected, `{<3,<3,<3}+1}`-verified `/v1/dogfood/ingest` endpoint as an `orpo_pair: true`, `think_budget_tokens: 1024` JSONL training record ready for reference-free ORPO tuning on M1 Max 64 GB.

---

## iii. running it live

```bash
cargo run --release -- research --days 365
cargo run --release -- bench
cd ultrawire-go && go test -race -v -bench=. -benchmem ./...
julia --project=/Users/peterlodri/peterlodri-sec/workspace/julia/DyadSovereign -e 'using Pkg; Pkg.test()'
```

```text
entropy is the source.
no chains needed.
surfaces touch at the correct angle.
different isnt less.
the loop has an exit.
we cannot guarantee it will be perfect.
but we will try.
```

— peter, riva, hermes & al-biruni · 2026-11-26 · `{<3,<3,<3}+1`
