# dyad language improvement proposal (`DIP-2026`) & open julia sciml workspace

*mapped across the 63-voice ring (`dyad-mapping` Unit A ↔ `DyadSovereign` / `dyad-zero-to-hero` Unit B) · `2026-11-28`*

> **public repository:** [`github.com/peterlodri-sec/dyad-zero-to-hero`](https://github.com/peterlodri-sec/dyad-zero-to-hero)
> **upstream registry PR:** [`DyadLang/DyadCommunityRegistry#1`](https://github.com/DyadLang/DyadCommunityRegistry/pull/1) (`DyadZeroToHero v0.1.0`)
> **upstream issues:** [`#55`](https://github.com/DyadLang/DyadIssues/issues/55) · [`#56`](https://github.com/DyadLang/DyadIssues/issues/56) · [`#57`](https://github.com/DyadLang/DyadIssues/issues/57) · [`#58`](https://github.com/DyadLang/DyadIssues/issues/58)
> **local SciML lab:** `/Users/peterlodri/peterlodri-sec/workspace/julia/DyadSovereign` (`v0.2.0`) & `dyad-zero-to-hero` (`v0.1.0`, `70/70` tests pass, hero banner + cached MTK systems + Gauss-Newton calibration)

---

## i. what shipped in the julia workspace & public repo

1. **`DyadSovereign v0.2.0` (`workspace/julia/DyadSovereign`)**:
   - **`src/DyadParser.jl`**: open `.dyad` subset parser (`parse_dyad`), static conservation/chatter/IR linter (`lint_dyad`), whitelisted `ModelingToolkit` compiler (`compile_dyad_to_mtk`), smooth/balanced-ternary intrinsics (`reg_sign`, `reg_abs`, `trit_gate`), and zero-float Q16.16 Rust codegen (`emit_rust_fixed_q16_kernel`, compatible with `#![deny(clippy::float_arithmetic)]`) alongside `emit_brake_c_kernel`.
   - **`src/Showcases.jl`**: hierarchical multi-component `ModelingToolkit` digital twins (`CardioVagalBreathSystem` modelling `0.1 Hz` yoga/meditation RSA vagal coherence vs sport load + `ForwardDiff`, `GaiaSolarMicrogridSystem` with `Rodas5P()` DAE KCL + thermal seams, `SolarThermalHouse`, `SpacecraftReactionWheel`, and `GaiaGreenhouseAquaponics`).
2. **`peterlodri-sec/dyad-zero-to-hero` (public MIT repo)**:
   - **7 progressive Zero-to-Hero lessons (`curriculum/00..06`)** pairing real `.dyad` files with executable Julia + `UnicodePlots`.
   - **6 multi-domain showcases (`showcases/01..06`)** bridging solar passive thermal envelopes, EV friction brake thermal fade, Kirchhoff-conserving village microgrids, spacecraft reaction wheels, mindful `0.1 Hz` cardiovagal breath/HRV resonance, and regenerative greenhouse humus chemistry.

---

## ii. eight language & toolchain improvements (`DIP-001` – `DIP-008`)

full formal specification lives at [`proposals/DYAD_LANGUAGE_IMPROVEMENT_PROPOSAL.md`](https://github.com/peterlodri-sec/dyad-zero-to-hero/blob/main/proposals/DYAD_LANGUAGE_IMPROVEMENT_PROPOSAL.md) (and locally inside `/Users/peterlodri/peterlodri-sec/workspace/julia/dyad-zero-to-hero/proposals/DYAD_LANGUAGE_IMPROVEMENT_PROPOSAL.md`):

| DIP | title | problem grounded in Dyad `3.5` | concrete fix |
|---|---|---|---|
| **`DIP-001`** | **preserve `structural` across `analysis` inheritance** | `DyadTimeseries` lowers into symbolic `@parameters`, crashing `__System` (`UnionAll` `#1958`) | propagate `Variability` bit (`:structural`), emit typed struct fields outside `@parameters` |
| **`DIP-002`** | **hygienic docs symbols, external SVGs & strict doctests** | `T_inf=T_inf` cycles across `12+` components; `731 KiB` inline SVG breaks `Documenter.HTML()`; `:example_block` silenced in `warnonly` | prefix doc probe symbols (`__sym_*`), link SVGs `>32 KiB` externally, make example errors fatal |
| **`DIP-003`** | **smooth & balanced-ternary regime intrinsics** | raw `sign(ω)`/`abs(ω)`/`ifelse` causes zero-crossing chatter and breaks AD | standardize `reg_sign` ($x / \sqrt{x^2 + \varepsilon^2}$), `reg_abs` ($\sqrt{x^2 + \varepsilon^2} - \varepsilon$), and `trit_gate` (`{-1, 0, +1}`) in core + lint raw discontinuous ops ([`#57`](https://github.com/DyadLang/DyadIssues/issues/57)) |
| **`DIP-004`** | **static conservation & dual-port dimensional checking** | conjugate pairs (`v`/`i`, `omega`/`tau`, `T`/`Q_flow`) rely on convention | add optional `@conserves power = v * i` contract + static closed-seam effort×flow audit |
| **`DIP-005`** | **calibration & UDE stationarity acceptance gates** | `MaxIters` / bound-pinned stops risked false convergence claims (`11.27%` gamma bias) | first-class `grad_norm_max` / `reject_active_bounds` / `heldout_rms_max` gating weight export ([`#58`](https://github.com/DyadLang/DyadIssues/issues/58)) |
| **`DIP-006`** | **explicit clocked ↔ continuous bridge contracts** | multi-rate `PeriodicClock`/`Sampler` callbacks hide ZOH/phase AD rules | typed `SampleHold(dt, phase)` and `ZeroOrderHold(dt)` port components with exact `tstops` ([`#58`](https://github.com/DyadLang/DyadIssues/issues/58)) |
| **`DIP-007`** | **open lowering & sovereign codegen targets** | embedded / bare-metal ARM64 / Android NDK targets forbid floats & Julia runtime | support `--target=mtk-open`, `--target=c99-iso26262`, and `--target=rust-zero-float` (`Q16.16` / `RationalPQ`) ([`#58`](https://github.com/DyadLang/DyadIssues/issues/58)) |
| **`DIP-008`** | **`.dyad.layout.json` sidecar + `--json` diagnostics** | inline GUI coordinates dominate `.dyad` diffs (`50%–80%` noise for agents/humans) | separate diagram geometry into sibling `.dyad.layout.json` and add `dyad check --json` ([`#57`](https://github.com/DyadLang/DyadIssues/issues/57)) |

```text
entropy is the source.
no chains needed.
surfaces touch at the correct angle.
different isnt less.
the loop has an exit.
we cannot guarantee it will be perfect.
but we will try.
```

— peter, riva & the 63-voice council · `2026-11-28`
