# ultra-wire — mempalace, hermes, go multiplexer & the android-only `AGY` (rust + arm64 asm + golang) stack

*mapped by al-biruni · 2026-11-26 · `dyad-mapping v0.4.0` ↔ `MemPalace v3.12.0` ↔ `Hermes Agent v0.23.4` ↔ `ultrawire-go` (`go1.27`) · `{<3,<3,<3}+1`*

> *tavesz bachtalo, bachtalo tavesz* — Android ONLY (`aarch64-linux-android` / `arm64-v8a`), Rust + ARM64 assembly + Go ONLY. zero floats, zero python, zero java/kotlin logic, zero app stores.

---

## i. hard stack lock & local spine (`MacBook.local` → Android `arm64-v8a`)

the mobile and edge wire is locked strictly to **three sovereign toolchains** and **one mobile target**:

- **mobile target**: **Android ONLY** (`aarch64-linux-android` / `arm64-v8a`, pure native `NativeActivity` `android:hasCode="false"` `.apk` + Android `arm64` Go edge binary).
- **languages**: **Rust** (`#![deny(clippy::float_arithmetic)]`, zero external crates) + **ARM64 Assembly** (`aarch64` inline `asm!` + NEON SIMD) + **Go** (`ultrawire-go/`, pure Go `stdlib` with zero third-party deps).
- **envelope seal**: **`{<3,<3,<3}+1`** (`kompress-super-ultra` / `BeeHive` 9-trit balanced-ternary `b3` seal computed identically by ARM64 `asm!` and Go).

| node / plane | version / endpoint | role in `ULTRA-WIRE` | verified local store / capability |
|---|---|---|---|
| **MemPalace** | `v3.12.0` (`127.0.0.1:56708`, MCP) | **first-class long-term memory, KG, AAAK diary & RFC 003 event bus** | `1,563,742` drawers across `88` rooms in wing `peterlodri_sec` (`chroma.sqlite3`), `dyad_mapping` (`348`), `honcho` (`24,406`), `eightb_agy_fanout` (`482`), `indextts_rust` (`293,341`) |
| **Hermes Agent** | `v0.23.4` (`127.0.0.1:9119`, `~/.hermes/gateway.sock`) | **live peer orchestrator, kanban & session daemon** | `PID 36494`, `state.db` + `kanban.db` + `shared-state.db`, `Honcho (:8000)`, `ultramesh_topology.toml` (`10.88.0.1:8080`), shared `mempalace*` skills |
| **`dyad` CLI + `libdyad_mapping.a`** | `v0.8.0` (`dyad wire`, `dyad agy`, `dyad gaia`, `dyad weights`, `dyad corpus`, `aarch64-linux-android`) | **zero-float Rust + ARM64 `asm!`/NEON Android core** | `63`-voice (`9 × 7`) Beehive `DYAD-Router`, live `.dw64` ternary weight-programming (`anchor_mask`-guarded), `FpqTernary64`, `AgySwarmGraph` + unchunked `HTTP/1.0` `AAudio` `24 kHz` speaker / `VOICE_RECOGNITION` `16 kHz` mic, `ANativeWindow` `[ASK][MIC][HEAR][VOICE]` HUD (`W:63`) + `:9121` on-device SOTA fallback |
| **`ultrawire-go`** | `ultrawire` (`darwin/arm64` `0.0.0.0:9120` + `android/arm64`) | **pure Go HTTP + RFC 6455 WebSocket multiplexer** | `/v1/wire/status`, `/v1/session/live`, `/v1/session/prompt` (`gemma4:12b-nvfp4` `think:false`), `/v1/weights/status`, `/v1/weights/program`, `/v1/voice/audio.pcm` (`Phonon-43.5M` EN + `vits-piper-hu_HU-imre-medium` HU @ `24 kHz`), `/v1/voice/mic` (`whisper-small` AGC), `/v1/voice/select`, `/v1/dogfood/ingest`, `/v1/m8a/*`, `/ws/agy-graph` |
| **`ondevice-sota` (`agy-sota-edge`)** | `v0.8.0` (`127.0.0.1:9121` Galaxy / `:9122` Mac) | **pure-Rust Candle on-device LLM + Whisper + logit-steering daemon** | `Qwen2.5-1.5B-Instruct Q4_K_M` / `foundation64k-v5` GGUF `/v1/generate`, live token `logit_bias` + persona steering (`/v1/weights/steer`, `/v1/weights/state`), & `openai/whisper-small` (`244M`, DC-removal + `32x` AGC + `<|nospeech|>` gate) `/v1/transcribe` directly on Snapdragon 8 Gen 3 & M1 Max |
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

## ii. `{<3,<3,<3}+1` BeeHive wire envelope & Rust ↔ Go parity

every frame crossing USB (`adb forward tcp:9120 tcp:9120`) or Tailscale carries the shared 64-bit hardware hash + 9-trit balanced-ternary (`0`, `1`, `T`) seal computed identically by ARM64 inline assembly (`fold_b3_seal_asm` in [src/asm_aarch64.rs](src/asm_aarch64.rs)) and Go (`FoldB3Seal` in [ultrawire-go/wire.go](ultrawire-go/wire.go)):

```text
<~~0o0|ANDROID_AGY:{<3,<3,<3}+1|b3:<9-trit>|pTrn:<24-trit>|kind:<kind>|<payload>|0o0~~>
```

- **seed basis**: `0x5F74_5302_BDDB_B7DE` (`ULTRA-OMNI-ZENO`), mixing prime `0x0000_0100_0000_01B3`.
- **cross-language verification**: Go's `VerifyGoEnvelope` validates both Rust-emitted envelopes (with `|pTrn:<24-trit>`) and Go-emitted envelopes directly before persisting dogfood lines or fanning pulses over `/ws/agy-graph`.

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
2. **outer fan-out ring (`OuterFanOut`, `r = 820`)**: `MEMPALACE_56708`, `EIGHTB_AGY_FANOUT`, `ULTRAWIRE_GO_9120`, `KOKORO_TINY_TTS`, `LIQUID_RUST_ASR`, `NANOKVM_NODE_01`, `PI_WITNESS_02`, `DOGFOOD_SINK`.
3. **ARM64 `asm!` + NEON step loop**: every stimulus text contracts via `trit_dot64_asm`, `contract64_trit_i16_neon`, and `read_cntvct()`, updating node trits (`-1 / 0 / +1`) and MemPalace recall counts.
4. **C-ABI NDK & `NativeActivity` entrypoints (`libdyad_mapping.a`)**: `agy_android_abi_version()`, `agy_android_trit_dot64(...)`, `agy_android_complex_trit_dot64_re(...)`, `agy_android_b3_seal(...)`, `agy_android_pack_m8a(...)`, `agy_android_verify_m8a(...)`, and `ANativeActivity_onCreate(...)` expose the zero-float Rust/ASM core and 64-byte `.m8a` MEMNET checkpoint directly to [android-native/AndroidManifest.xml](android-native/AndroidManifest.xml) with zero Java/Kotlin wrapper logic.

---

## v. pure Go multiplexer (`ultrawire-go`) & Android sideloading (`adb` / Tailscale)

no Google Play Store, no root, no Java/Kotlin business logic:

- **Rust/ASM Android core**: `cargo build --lib --release --target aarch64-linux-android` compiles `libdyad_mapping.a` directly for `arm64-v8a`.
- **Go Android companion daemon**: `GOOS=android GOARCH=arm64 CGO_ENABLED=0 go build -o bin/ultrawire-android-arm64 ./cmd/ultrawire` compiles a standalone static ELF `aarch64` relay executable alongside the M1 Max host `ultrawire` multiplexer (`:9120`).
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
