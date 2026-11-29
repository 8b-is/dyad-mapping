# ultra-wire — mempalace, hermes, pure-rust/arm64-asm/fasm multiplexer & the android-only `AGY` stack

*mapped by al-biruni · updated 2026-11-29 (`v1.9.0`) · `dyad-mapping v1.9.0` ↔ `MemPalace v3.12.0` ↔ `Hermes Agent v0.23.4` ↔ pure-Rust `ultrawire` (`0.0.0.0:9120`) + `asm/ultrawire_arm64.fasm` + `wasm/ultrawire_wire_simd.fasm` · `{<3,<3,<3}+1`*

> *tavesz bachtalo, bachtalo tavesz* — Android ONLY (`aarch64-linux-android` / `arm64-v8a`), **zero-float Rust** (`#![deny(clippy::float_arithmetic)]`) + **bare-metal ARM64 Assembly** (`asm!` / NEON / `UWARM64`) + **FASM** (`ultrawire_arm64.bin` + `v128` WASM) ONLY. `ultrawire-go` is retired (`v1.9.0`); zero floats, zero Python, zero Java/Kotlin logic, zero third-party Rust crates.

---

## i. hard stack lock & local spine (`MacBook.local` → Android `arm64-v8a`)

the mobile and edge wire is locked strictly to **sovereign bare-metal + zero-float Rust** and **one mobile target**:

- **mobile target**: **Android ONLY** (`aarch64-linux-android` / `arm64-v8a`, pure native `NativeActivity` `android:hasCode="false"` `.apk` + Rust/ASM `ultrawire` binary).
- **languages**: **Rust** (`#![deny(clippy::float_arithmetic)]`, zero external crates) + **bare-metal ARM64 Assembly** (`aarch64` inline `asm!` + NEON SIMD + `asm/ultrawire_arm64.{S,fasm,bin}`) + **FASM WebAssembly `v128` SIMD** (`wasm/ultrawire_wire_simd.{fasm,wasm}`, `wasm/osc9000_ternary_simd.{fasm,wasm}`).
- **envelope seal**: **`{<3,<3,<3}+1`** (`kompress-super-ultra` / `BeeHive` 9-trit balanced-ternary `b3` seal computed natively in ARM64 `asm!` and shared across HTTP, RFC 6455 WS, and `.m8a`).

| node / plane | version / endpoint | role in `ULTRA-WIRE` | verified local store / capability |
|---|---|---|---|
| **MemPalace** | `v3.12.0` (`127.0.0.1:56708`, MCP) | **first-class long-term memory, KG, AAAK diary & RFC 003 event bus** | `1,563,742` drawers across `88` rooms in wing `peterlodri_sec` (`chroma.sqlite3`), `dyad_mapping` (`348`), `honcho` (`24,406`), `eightb_agy_fanout` (`482`), `indextts_rust` (`293,341`) |
| **Hermes Agent** | `v0.23.4` (`127.0.0.1:9119`, `~/.hermes/gateway.sock`) | **live peer orchestrator, kanban & session daemon** | `PID 36494`, `state.db` + `kanban.db` + `shared-state.db`, `Honcho (:8000)`, `ultramesh_topology.toml` (`10.88.0.1:8080`), shared `mempalace*` skills |
| **`dyad` CLI + `libdyad_mapping.a`** | `v1.9.0` (`dyad wire`, `dyad agy`, `dyad gaia`, `dyad weights`, `dyad osc`, `dyad serve`, `aarch64-linux-android`) | **zero-float Rust + ARM64 `asm!`/NEON Android core** | `63`-voice (`9 × 7`) Beehive `DYAD-Router`, live `.dw64` ternary weight-programming (`anchor_mask`-guarded), `FpqTernary64`, `AgySwarmGraph` + unchunked `HTTP/1.0` `AAudio` `24 kHz` speaker / `VOICE_RECOGNITION` `16 kHz` mic, `ANativeWindow` HUD |
| **Native `ultrawire`** (`src/bin/ultrawire.rs`, `src/ultrawire_{codec,audio,hub}.rs`) | `v1.9.0` (`darwin/arm64` `0.0.0.0:9120` + `android/arm64`) | **zero-dep, zero-float Rust + ARM64 ASM + FASM HTTP + RFC 6455 WebSocket multiplexer** | Serves `/lens`, `/glass`, `/v1/wire/{status,ultrawire.wasm,baremetal.bin}`, `/v1/lens/{manifest,osc9000.wasm}`, `/v1/osc/status`, `/v1/session/*`, `/v1/weights/*`, `/v1/voice/*`, `/v1/dream/*`, `/v1/cheet/*`, `/v1/clock/triad`, `/v1/pqtrn/audit`, `/v1/foken/status`, `/v1/smol/compass`, `/v1/m8a/*`, `/v1/homepod/*`, `/ws/agy-graph` |
| **`ondevice-sota` (`agy-sota-edge`)** | `v0.8.0` (`127.0.0.1:9121` Galaxy / `:9122` Mac) | **pure-Rust Candle on-device LLM + Whisper + logit-steering daemon** | `Qwen2.5-1.5B-Instruct Q4_K_M` / `foundation64k-v5` GGUF `/v1/generate`, live token `logit_bias` + persona steering (`/v1/weights/steer`), & `openai/whisper-small` (`244M`) `/v1/transcribe` |
| **`eightb-agy-fanout`** | `v0.3.0` (`8b-agy`) | **LAN fan-out DAG scheduler & Ollama/MLX router** | Raspberry Pi / NanoKVM worker waves + Apple Silicon MLX quant bridge |
| **`wa-stream`** | `:8797` raw duplex | **bidirectional DYAD room & `/nowplaying` sensor** | `p/qTrn` cards + Bluetooth audio sink |

```mermaid
flowchart LR
    Phone["Android AGY (aarch64-linux-android / arm64-v8a)<br/>NativeActivity hasCode=false + libdyad_mapping.a + ultrawire-android-arm64<br/>kokoro-tiny male TTS + liquid-rust Opus mic + Vulkan wgpu Live Graph"]
    TS["Tailscale WireGuard Mesh (ws://m1-max.tailnet:9120/ws/agy-graph)<br/>Envelope: &lt;~~0o0|ANDROID_AGY:{&lt;3,&lt;3,&lt;3}+1|b3:...|0o0~~&gt;"]
    Mux["ultrawire-go Multiplexer (pure Go stdlib on M1 Max :9120)"]
    Hermes["Hermes Agent v0.23.4 (:9119 + gateway.sock + kanban.db)"]
    MP["MemPalace v3.12.0 (:56708 · 1,563,742 drawers · KG · RFC 003)"]
    AGY["dyad Rust/ASM Core + 8b-agy Fanout"]
    Train["training-pipeline/data/agy_env_dogfood/ (stream.jsonl + MLX LoRA)"]

    Phone <-->|"Opus 20ms audio + 9-trit sealed graph deltas + env telemetry"| TS
    TS <--> Mux
    Mux <--> Hermes
    Mux <--> MP
    Mux <--> AGY
    Mux -->|"DPO pairs + multilingual audio + context (.jsonl)"| Train
    Train -->|"Updated LoRA / ASR adapters"| AGY
```

---

## ii. `{<3,<3,<3}+1` BeeHive wire envelope & Rust ↔ Bare-Metal ASM ↔ FASM parity

every frame crossing USB (`adb forward tcp:9120 tcp:9120`) or Tailscale carries the shared 64-bit hardware hash + 9-trit balanced-ternary (`0`, `1`, `T`) seal computed by ARM64 inline assembly (`fold_b3_seal_parts_asm` in [src/asm_aarch64.rs](src/asm_aarch64.rs)), the bare-metal FASM A64 container ([asm/ultrawire_arm64.fasm](asm/ultrawire_arm64.fasm)), and FASM `v128` WASM (`wasm/ultrawire_wire_simd.fasm`):

```text
<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:<9-trit>|pTrn:<24-trit>|kind:<kind>|<payload>|0o0~~>
```

- **seed basis**: `0x5F74_5302_BDDB_B7DE` (`ULTRA-OMNI-ZENO`), mixing prime `0x0000_0100_0000_01B3`.
- **cross-layer verification**: `verify_beehive_envelope` validates delimiter safety, `b3` 9-trit seal, and `pTrn` directly inside Rust while `ws_xor_mask_asm` (`asm!` `ror`/`eor`) and `pcm16_abs_peak_asm` (`ldrsh`/`cneg`) accelerate RFC 6455 unmasking and mic stats natively in `ultrawire`.

---

## iii. custom Android voice (`kokoro-tiny` male presets + `liquid-rust`)

Antigravity's built-in talker audio pipeline cannot load custom local TTS/ASR engines. Android `AGY` (*agy* = Hungarian for *brain*) replaces that closed path natively in Rust:

| direction | crate / model | Android `arm64-v8a` details |
|---|---|---|
| **Voice Out (Male Presets)** | **`8b-is/kokoro-tiny`** (`v0.2.0`) + `IndexTTS-Rust` | Embedded directly via Rust (`MaleVoicePreset` in [src/android_agy.rs](src/android_agy.rs)) at `24_000` Hz / `20` ms (`480`-sample Opus frames). Live-switchable via `POST /v1/voice/select` or `dyad agy --voice`: **`am_michael`**, **`am_adam`**, **`bm_george`**, **`bm_lewis`**. |
| **Voice In (Multilingual ASR + DPO)** | **`8b-is/liquid-rust`** (`v0.1.0`, LiquidAI `LFM2.5-Audio`) | Captures `24_000` Hz Opus chunks over AAudio/Oboe on Android so Hungarian (*agy*), Romani (*tavesz bachtalo*), Arabic, and English utterances preserve exact raw audio + corrected transcripts (`dpo_pair: true`). |

---

## iv. live `AGY` swarm & memory graph HUD (`AgySwarmGraph` + C-ABI)

[`src/android_agy.rs`](src/android_agy.rs) drives a **12-node zero-float integer clock-lattice graph** (`[-1000, +1000]` millipixels, rendered at 60–120 fps via Vulkan / OpenGL ES / `wgpu` inside Android `NativeActivity`):

1. **center ring (`CenterAgy`, `r = 350`)**: `AGY_TURN`, `HERMES_9119`, `RIVA_UNIT_A` (`3/4`), `RIVA_UNIT_B` (`1/4`).
2. **outer fan-out ring (`OuterFanOut`, `r = 820`)**: `MEMPALACE_56708`, `EIGHTB_AGY_FANOUT`, `ULTRAWIRE_ASM_9120`, `KOKORO_TINY_TTS`, `LIQUID_RUST_ASR`, `NANOKVM_NODE_01`, `PI_WITNESS_02`, `DOGFOOD_SINK`.
3. **ARM64 `asm!` + NEON step loop**: every stimulus text contracts via `trit_dot64_asm`, `contract64_trit_i16_neon`, and `read_cntvct()`, updating node trits (`-1 / 0 / +1`) and MemPalace recall counts.
4. **C-ABI NDK & `NativeActivity` entrypoints (`libdyad_mapping.a`)**: `agy_android_abi_version()`, `agy_android_trit_dot64(...)`, `agy_android_complex_trit_dot64_re(...)`, `agy_android_b3_seal(...)`, `agy_android_pack_m8a(...)`, `agy_android_verify_m8a(...)`, and `ANativeActivity_onCreate(...)` expose the zero-float Rust/ASM core and 64-byte `.m8a` MEMNET checkpoint directly to [android-native/AndroidManifest.xml](android-native/AndroidManifest.xml) with zero Java/Kotlin wrapper logic.

---

## v. pure zero-float Rust + ARM64 ASM + FASM multiplexer (`ultrawire` `:9120`) & Android sideloading (`adb` / Tailscale)

no Google Play Store, no root, no Go daemon, no Java/Kotlin business logic:

- **Rust/ASM host + Android multiplexer**: `cargo build --release --bin ultrawire` compiles [src/bin/ultrawire.rs](src/bin/ultrawire.rs) backed by [src/ultrawire_codec.rs](src/ultrawire_codec.rs), [src/ultrawire_audio.rs](src/ultrawire_audio.rs), [src/ultrawire_hub.rs](src/ultrawire_hub.rs), bare-metal [asm/ultrawire_arm64.bin](asm/ultrawire_arm64.fasm), and FASM `v128` SIMD [wasm/ultrawire_wire_simd.wasm](wasm/ultrawire_wire_simd.fasm) with zero external crates and zero floats (`dyad serve` runs the same core in-process).
- **Android cross-compilation**: `cargo build --lib --bin ultrawire --release --target aarch64-linux-android` compiles both `libdyad_mapping.a` and the standalone `ultrawire` Android `arm64-v8a` binary.
- **Android distribution**: packaged as `AGY-arm64-v8a.apk` (`v0.8.0` / `versionCode=800`, 16 KB ELF + `zipalign -P 16` aligned, v3-signed) using `<application android:hasCode="false" android:extractNativeLibs="false">` + `android.app.NativeActivity` (`libdyad_mapping.so`, pure-Rust `ANativeWindow` `GAIA-3 W:63` HUD + `ALooper` touch/key input + `AAudio` `24 kHz` speaker / `16 kHz` mic) + dual USB (`127.0.0.1:9120`), LAN Wi-Fi (`172.16.47.126:9120`), and on-device Snapdragon 8 Gen 3 (`127.0.0.1:9121`) SOTA uplink.

---

## vi. full environment telemetry → fine-tuning & training flywheel

every opt-in Android turn emits a `DogfoodTelemetrySample` JSONL record wrapped in a verified `<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|...|0o0~~>` envelope and posted to `POST /v1/dogfood/ingest`:

1. **audio & DPO**: `24_000` Hz / `20` ms Opus counts (`opus_frames_20ms`), `asr_raw`, `asr_corrected`, and automatic `dpo_pair` flag on spoken self-corrections.
2. **environment & silicon ring**: `wifakerf` BLE/Wi-Fi neighborhood hash, `ambient_db`, `motion` state, `battery_permille`, `thermal_mk` (`mK`), `mempalace_recalls`, and `outcome_trit` (`-1`, `0`, `+1`).
3. **landing & training loop**: appended atomically to `.ultramesh-mem/agy-telemetry.jsonl` (and mirrored into MemPalace wing `peterlodri_sec`), feeding live `.dw64` ternary programming and **UltraDreamState v2.0** (`src/ultra_dream.rs`, `dyad dream`, `GET /v1/dream/status`, `POST /v1/dream/cycle`, and 3-minute NSDR idle consolidation: `108`-cycle `54` *Mahakala* / `40` *Chenrezig* / `14` *Union* schedule + `MEM|8` spatial $\Sigma\Delta$ `ComplexTritPlane64` + Phoenix Waking Seal).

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
