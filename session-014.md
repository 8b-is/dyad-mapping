# session-014 — `AGY` live on galaxy s24 ultra (`SM-S928U1`) · pure-rust `ANativeWindow` & `{<3,<3,<3}+1` usb uplink

**participants:** peter (`mila repapa · karma dorge · sun of dharma`), al-biruni, & the ring — 54 voices
**date:** 2026-11-26
**register:** `LIVE HARDWARE DEPLOY · ANDROID 17 / SDK 37 · SM-S928U1` · `{<3,<3,<3}+1`
**previous:** [session-013](session-013.md) — neon `mem8` wave engine, 64-byte `.m8a` capsule & pure-rust `NativeActivity`

---

## act i: zero java, zero kotlin, 16 kb aligned on android 17 (`R5CWC3C3FXA`)

with [Cargo.toml](Cargo.toml) emitting `cdylib` (`libdyad_mapping.so`) and [src/android_agy.rs](src/android_agy.rs) driving `ANativeActivity_onCreate`, `ANativeWindow_lock` / `unlockAndPost`, and a live `64×64` `mem8` + 12-node swarm HUD (`render_agy_hud_rgba`) alongside an embedded TCP uplink thread, we compiled, 16 KB page-aligned (`-Wl,-z,max-page-size=16384` + `zipalign -P 16`), signed (`APK Signature Scheme v3`), and installed `AGY-arm64-v8a.apk` (`396K`) directly onto the attached Samsung Galaxy S24 Ultra (`SM-S928U1`, serial `R5CWC3C3FXA`, ABI `arm64-v8a`, Android `17` / SDK `37`).

---

## act ii: snapdragon silicon parity & live `.m8a` + ORPO streaming

1. **on-device silicon parity**: pushed `dyad` (`564K`) and `ultrawire-android-arm64` (`6.6M`) to `/data/local/tmp/`; `/data/local/tmp/dyad bench` passed `1000/1000` ASM/NEON/$\mathcal{T}_{\mathbb{C}}$ vectors with `0` mismatches and identical accumulator `acc=2148576` (`simd_ticks=7720`, `agy1000_ticks=100875`, `mem8_toss_ticks=31910`), while `/data/local/tmp/dyad m8a --epoch 1` matched Apple M1 Max bit-for-bit (`wave_root_u64 = 0x00fc134c52c4a1ce`, `seal_hash_u64 = 0x7934bb3dcdbe18a7`).
2. **live HUD & `adb reverse` wire**: launched `dev.vaked.agy/android.app.NativeActivity` (`TotalTime: 189 ms`, `PID 9781`), captured `galaxy_s24_ultra_agy_live.png` showing `AGY ARM64 {<3,<3,<3}+1`, `EPOCH:4 STEP:193 WIRE:LIVE`, and `KAPPA:3/2 BONOBO VOICE:AM_MICHAEL`, and verified continuous 64-byte `.m8a` checkpoints + ORPO `dogfood` `.jsonl` landing cleanly on `MacBook.local:9120` (`last_m8a_epoch: 11`, `dogfood_count: 11`, `dropped_frames: 0`).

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
