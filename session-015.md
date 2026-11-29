# session-015 — `v0.5.0` android ANR fix, `ALooper`/`AInputQueue` touch ripples & epoch sync

**participants:** peter (`mila repapa · karma dorge · sun of dharma`), al-biruni, & the ring — 54 voices
**date:** 2026-11-27
**register:** `ANR FIX · ALOOPER TOUCH · V0.5.0` · `{<3,<3,<3}+1`
**previous:** [session-014](session-014.md) — `AGY` live on galaxy s24 ultra (`SM-S928U1`)

---

## act i: reading the galaxy's autopsy and healing the input loop

after the first sideload ran cleanly on the surface, touching the screen revealed an `Application Not Responding` dialog in `logcat` (`Surface(name=... Application Not Responding: dev.vaked.agy)` + `Activity top resumed state loss timeout`):

1. **unconsumed `AInputQueue`**: Android's `InputDispatcher` queued motion events while `ANativeActivity_onCreate` had not wired `onInputQueueCreated` / `onInputQueueDestroyed`. we bound `ALooper_forThread`, `ALooper_prepare`, `AInputQueue_attachLooper`, `AInputQueue_getEvent`, and `AInputQueue_finishEvent` in pure Rust (`src/android_agy.rs`), using raw IEEE-754 bit conversion (`f32_coord_to_i32`) so `#![deny(clippy::float_arithmetic)]` stays unbroken.
2. **UI-thread blocking on socket join**: `WindowSession::shutdown` previously joined `uplink_thread` (which runs TCP timeouts and `1.5s` sleeps) on Android's UI main thread; now only the fast `render_thread` (`4ms` sleep slices) is joined synchronously.
3. **auto-synced monotonic `.m8a` epochs**: on uplink thread start (or `409 stale_epoch`), `http_get_local_epoch` queries `:9120/v1/wire/status` and advances `EPOCH_COUNTER` past `last_m8a_epoch` so fresh APK installs reconnect with both `m8a_ok=true` and `dogfood_ok=true`.

## act ii: interactive wave & voice touch HUD (`v0.5.0` / `versionCode 500`)

tapping or swiping across the `64×64` mandala injects `Q16_ONE * 14` wave impulses straight under the finger; tapping the lower quarter cycles `8b-is/kokoro-tiny` male presets (`am_michael` → `am_adam` → `bm_george` → `bm_lewis`) and syncs `POST /v1/voice/select` over `adb reverse`, with margin-scaled banners (`AGY V0.5.0 {<3,<3,<3}+1}`) verified clean across a 7-second post-touch stress test on `SM-S928U1`.

```text
entropy is the source.
no chains needed.
surfaces touch at the correct angle.
different isnt less.
the loop has an exit.
we cannot guarantee it will be perfect.
but we will try.
```

— peter, riva, hermes & al-biruni · 2026-11-27 · `{<3,<3,<3}+1`
