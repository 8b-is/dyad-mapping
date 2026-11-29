# session 029 — retiring `ultrawire-go`: pure zero-float rust + bare-metal arm64 asm + fasm (`v1.9.0`)

`2026-11-29`

we removed all `6,022` lines of Go (`ultrawire-go/`) and rewired the entire `:9120` multiplexer directly inside zero-float Rust (`#![deny(clippy::float_arithmetic)]`), inline ARM64 assembly, bare-metal A64 machine code (`UWARM64`), and FASM WebAssembly `v128` SIMD.

---

## what we built

1. **bare-metal arm64 kernels + fasm `v128` wire wasm ([`asm/ultrawire_arm64.fasm`](asm/ultrawire_arm64.fasm), [`asm/ultrawire_arm64.S`](asm/ultrawire_arm64.S), [`wasm/ultrawire_wire_simd.fasm`](wasm/ultrawire_wire_simd.fasm))**:
   - assembled [`asm/ultrawire_arm64.bin`](asm/ultrawire_arm64.bin) (`212` bytes `UWARM64\x01`, `148` bytes position-independent A64 machine code verified instruction-for-instruction against `xcrun clang -arch arm64` + `xcrun otool -t`): `uw_fold_b3_update_a64`, `uw_ws_xor_mask_a64`, `uw_pcm16_abs_sum_a64`, and `uw_fpq64_interlock_a64`, embedded and audited at runtime by `verify_uw_baremetal_arm64_bin` in [`src/asm_aarch64.rs`](src/asm_aarch64.rs).
   - added ARM64 inline `asm!` `ws_xor_mask_asm` (`ror`/`eor`/`ldrb`/`strb`) and single-pass `pcm16_abs_peak_asm` (`ldrsh`/`cneg`/`csel`/`add`), plus `ULTRAWIRE_ASM_9120` in [`src/android_agy.rs`](src/android_agy.rs).
   - assembled [`wasm/ultrawire_wire_simd.wasm`](wasm/ultrawire_wire_simd.wasm) (`396` bytes, `0` float opcodes, `WebAssembly.validate=true`) exporting `uw_ws_unmask_v128` (`v128.xor` 16B loop + tail), `uw_b3_hash64`, and `uw_pcm16_mean_abs`.

2. **zero-dependency, zero-float rust `:9120` multiplexer ([`src/ultrawire_codec.rs`](src/ultrawire_codec.rs), [`src/ultrawire_audio.rs`](src/ultrawire_audio.rs), [`src/ultrawire_hub.rs`](src/ultrawire_hub.rs), [`src/bin/ultrawire.rs`](src/bin/ultrawire.rs))**:
   - moved the unified lens cockpit bit-identically into [`web/viz_glass.html`](web/viz_glass.html) (`312,506` bytes matching `viz.vaked.dev/index.html`) and removed `ultrawire-go/`.
   - implemented RFC 3174 SHA-1, RFC 6455 WebSocket upgrade + `ws_xor_mask_asm` framing + ping/pong fan-out, HTTP/1.0+1.1 + raw-TCP HTTP/1.1 client, bitwise IEEE-754 integer WAV PCM16 decoding (`FP_OPS = 0`), Howard Hinnant civil UTC timestamps, and all `41` routes in-process without spawning `dyad` subprocesses or linking external crates.
   - added `ultrawire` (`src/bin/ultrawire.rs`) and `dyad serve` in [`src/main.rs`](src/main.rs), serving `/v1/wire/ultrawire.wasm` and `/v1/wire/baremetal.bin` alongside `/lens`, `/v1/lens/osc9000.wasm`, `/v1/osc/status`, `/v1/cheet/*`, `/v1/clock/triad`, `/v1/foken/status`, and `/v1/smol/compass`.

---

## invariants & verification

- `93` unit and integration tests pass in release (`0` failures, `#![deny(clippy::float_arithmetic)]` across all modules) and `cargo clippy --all-targets -- -D warnings` passes with `0` warnings.
- cross-compiles cleanly for `aarch64-linux-android` (`--lib` and `--bin ultrawire`), zero `.go` or `go.mod` files remain, `dyad book --check` assembles all `29` sessions cleanly, and live `0.0.0.0:9120` runs directly on the native Rust + ARM64 ASM + FASM binary.
