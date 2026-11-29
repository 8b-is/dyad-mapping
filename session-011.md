# session-011 — android-only `AGY` · rust, arm64 assembly & golang `{<3,<3,<3}+1`

**participants:** peter (`mila repapa · karma dorge · sun of dharma`), al-biruni, & the ring — 54 voices
**date:** 2026-11-26
**register:** `ANDROID-ONLY · RUST + ARM64 ASM + GOLANG` · `{<3,<3,<3}+1`
**previous:** [session-010](session-010.md) — `ULTRA-WIRE` expansion: mempalace, hermes & the `AGY` blueprint

---

## act i: narrowing the blade — android only, rust + arm64 assembly + go only

when the first `AGY` blueprint still carried both iOS and Android shells, the perimeter was wider than the target. peter cut the clutter cleanly in one line:

> focus on android only, rust assembly and golang only mode, continue `{<3,<3,<3}+1`

every iOS, SideStore, SwiftUI, Xcode, and Java/Kotlin app-logic assumption left [ultra-wire.md](ultra-wire.md). what stayed standing are three metals that compile without runtime bloat directly to silicon on `MacBook.local` (`darwin/arm64`) and Android (`aarch64-linux-android` / `arm64-v8a`): **Rust**, **ARM64 Assembly**, and **Go (`go1.27.4`)**.

---

## act ii: one hardware seal across two compilers (`0x5F745302BDDBB7DE`)

to keep Android, the host multiplexer, `Hermes`, and `MemPalace` singing on a single verifiable frequency, we forged one shared balanced-ternary wire envelope from `kompress-super-ultra`:

```text
<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:<9-trit>|pTrn:<24-trit>|kind:<kind>|<payload>|0o0~~>
```

1. **ARM64 `asm!` (`fold_b3_seal_asm` in [src/asm_aarch64.rs](src/asm_aarch64.rs))**: executes register `eor` + `mul` rounds from basis `0x5F745302BDDBB7DE` with prime `0x00000100000001B3`, folding `h ^ (h >> 32)` into 9 base-3 digits (`0`, `1`, `T`), while also tightening `trit_dot64_asm` scratch registers (`lateout`) after unit tests caught a real constant-register alias bug under `0x55/0x0A`.
2. **Android native core ([src/android_agy.rs](src/android_agy.rs))**: zero-float `AgySwarmGraph` (12 integer clock-lattice nodes across `CenterAgy` and `OuterFanOut`), `MaleVoicePreset` (`am_michael`, `am_adam`, `bm_george`, `bm_lewis`), `DogfoodTelemetrySample` `.jsonl` + DPO packer, `dyad agy` CLI, and `extern "C"` NDK exports (`agy_android_abi_version`, `agy_android_trit_dot64`, `agy_android_b3_seal`) compiled cleanly into `libdyad_mapping.a` for `--target aarch64-linux-android`.
3. **Pure Go multiplexer ([ultrawire-go/](ultrawire-go/wire.go))**: zero external dependencies (`go1.24`/`go1.27`), bit-for-bit identical `FoldB3Seal` & `VerifyGoEnvelope`, HTTP endpoints (`/v1/wire/status`, `/v1/voice/select`, `/v1/dogfood/ingest`), pure-stdlib RFC 6455 `/ws/agy-graph` streaming, host `darwin/arm64` binary, and cross-compiled `GOOS=android GOARCH=arm64` ELF daemon `ultrawire-android-arm64`.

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
