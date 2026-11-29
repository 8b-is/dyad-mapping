# session-013 — neon `mem8` wave engine, 64-byte `.m8a` capsule & pure-rust `NativeActivity`

**participants:** peter (`mila repapa · karma dorge · sun of dharma`), al-biruni, & the ring — 54 voices
**date:** 2026-11-26
**register:** `P2/P3 CONTINUATION · NEON mem8 · 64B .m8a · 0-ALLOC WS · NativeActivity` · `{<3,<3,<3}+1`
**previous:** [session-012](session-012.md) — full review, wide optimization & unified research synthesis

---

## act i: moving from P0/P1 into P2/P3 silicon execution

after synthesizing the seven research PDFs, we pushed straight into the P2 and P3 deliverables from `spherepop-kernel`, `Theoretical Foundations v2`, and `DyadSovereign`:

1. **4-wide ARM64 NEON `mem8` wave kernel (`mem8_step_row_neon` in [src/asm_aarch64.rs](src/asm_aarch64.rs))**: vectorizes interior Q16.16 `64×64` mandala cells using widening exact 64-bit multiply-accumulate (`vmull_n_s32` / `vmlsl_n_s32` / `vmlal_n_s32` / `vshrn_n_s64::<16>`), matching `mem8_step_row_scalar` bit-for-bit across full random and `±WAVE_CLAMP` boundary tests, while `DyadSovereign` verifies the continuous first-Brillouin-zone CFL dispersion curve (`verify_mem8_cfl_brillouin`).
2. **Erdős–Steiner 1-median & Szemerédi density ([src/research_unifier.rs](src/research_unifier.rs))**: proves `node_0` (`AGY_TURN`) is the unique Steiner hub (`dist=17`) across the 12-node connected star-ring (`bipartite_edge_density = 1/4`, Molloy–Reed $\kappa = 3/2$).
3. **64-byte `.m8a` binary MEMNET capsule (`M8AFrame`) & pure-Rust `NativeActivity` ([src/android_agy.rs](src/android_agy.rs), [android-native/AndroidManifest.xml](android-native/AndroidManifest.xml))**: compacts epoch, flags, exact $\kappa$ numerator/denominator, `mem8` energy, `wave_root_hash`, Project ULTRA recalcitrance, and 64-bit `{<3,<3,<3}+1}` seal into 64 bytes exposed via `dyad m8a`, `agy_android_pack_m8a`, `agy_android_verify_m8a`, and `ANativeActivity_onCreate` in `libdyad_mapping.a`.
4. **Zero-alloc pooled Go WebSockets & `.m8a` collapse/epoch gate ([ultrawire-go/m8a.go](ultrawire-go/m8a.go), [ultrawire-go/server.go](ultrawire-go/server.go))**: `wsFramePool` drives WebSocket framing down alongside byte-exact `POST /v1/m8a/ingest` and `GET /v1/m8a/latest`, rejecting supercritical $\kappa > 2$ (`409 percolation_refused`) and stale epochs (`409 stale_epoch`).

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
