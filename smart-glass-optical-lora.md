# smart-glass space-time weight programming — optical LoRA, dichoptic depth, wind, and forest nomad

implemented in zero-float Rust inside [`src/smart_glass.rs`](src/smart_glass.rs) (`dyad glass`), bare-metal integer ESP32-S3 firmware in [`smart-glass-firmware/esp32s3_optical_nomad.ino`](smart-glass-firmware/esp32s3_optical_nomad.ino), and the unified `ENTHEA` (`viz.vaked.dev`) + 4-step DLP-Link Optical LoRA cockpit inside [`ultrawire-go/viz_glass.html`](ultrawire-go/viz_glass.html) + [`ultrawire-go/glass.go`](ultrawire-go/glass.go) (`http://127.0.0.1:9120/{,viz,glass}` and `https://viz.vaked.dev/#glass`).

---

## 1. physical usb & optical bus reality

- **attached DLP-Link active-shutter 3D glasses (TPS65835 class)**: micro-USB on the nose bridge connects **`+5V VBUS` and `GND` only** (`D+/D-` are disconnected; XHCI enumerates no serial/HID device for the glasses themselves).
- **real I/O bus**: front PIN photodiode (`96-144 Hz` optical sync flash) + Left/Right normally-white twisted-nematic (TN) liquid-crystal light valves (`tau_open = 36% = 9/25` at `0 V`, `tau_closed = 0.2% = 1/500` leakage at `+-3.3 V` zero-DC `2 kHz` AC, `180:1` optical contrast).
- **attached MacBook Pro companion hardware rig**:
  - `/dev/cu.usbmodem21401`: Espressif `ESP32-S3` (`0x303A:0x1001`, serial `80:B5:4E:DB:3B:C4`)
  - `/dev/cu.usbserial-11230`: QinHeng `CH340` (`0x1A86:0x7523`, ESP-WROOM32 auxiliary pod)
  - `Apple M1 Max` `120 Hz` Liquid Retina XDR (`3024x1964`) + `USB C Video Adaptor` (`0x25A4:0x9311`)
  - `moto g 64GB - 2025 (XT2513V)` (`ZT422B27V5`) + `iPhone14,3` Continuity Camera + `172.16.47.47` (`rpi-sanctuary-47` Pi 5 Mother Node for Hue DTLS `UDP :2100`)

---

## 2. space-time ternary encoding & hardware teardown

1. **time-division phase encoding (`T = 8333 us` at `120 Hz`, `T/2 = 4166 us`)**:
   - `+1`: Left open in `t+`, Right open in `t-`.
   - `-1`: Right open in `t+`, Left open in `t-` (shifting trigger phase by `T/2` flips `-1 -> +1` with zero memory overwrite).
   - `0`: both shutters driven closed across both slots (or masked out by stereo disparity `Delta_x`).
2. **zero-DC electrolysis guard (`verify_zero_dc_carrier`)**:
   - drive each TN cell differentially across paired ESP32-S3 GPIOs (`GPIO 5/6` Left, `GPIO 7/15` Right, via `100R` current-limiting resistors) with a `2 kHz` balanced square wave so net DC bias `dc_accum == 0` forever (never leave static DC on LCD flex traces).
3. **crossed-polarizer `90 deg` guard (`malus_polarizer_transmittance_bps`)**:
   - smartphone OLEDs and DLP-Link shutters are linearly polarized; align at `0 deg` (`10,000 bps`) and avoid `90 deg` (`0 bps` black-out).
4. **dichoptic color filters (`Roscolux #80` Blue Left vs `#21` Golden Amber Right)**:
   - induces `~7/4 diopter` longitudinal chromostereopsis (Amber pops forward `+Z`, Blue recedes `-Z`) while orthogonalizing Warm `630 nm` (`+1`) vs Cold `445 nm` (`-1`) on dual temple `AS7341` sensors gated by `515 nm` UV fluorescence (`405 nm` optical-brightener bias).

---

## 3. bill of materials & wiring (`smart-glass-firmware/esp32s3_optical_nomad.ino`)

| component | part / pin mapping | role in optical rig |
|---|---|---|
| MCU | `ESP32-S3` (`/dev/cu.usbmodem21401`) | `<1 us` IRQ sync (`GPIO 4`), zero-DC shutters (`GPIO 5/6, 7/15`), PWM, `I2C` (`GPIO 8/9`) |
| 3x photodiodes | `Osram BPW34` (`t_r ~ 20 ns`) | 1x bridge sync + 2x behind-lens differential sensors (`I_L`, `I_R`) |
| sync comparator | `TI TLV3501` (`4.5 ns`) -> `GPIO 4` | clean `0-3.3 V` optical strobe edge into `IRAM_ATTR` ISR |
| quad op-amp | `MCP6004` (`100k` TIA + subtractor) -> `GPIO 1` | `V_out = 1650 mV + R_f (I_L - I_R)` signed `ADC1_CH0` differential readout |
| spectral sensors | `2x Adafruit AS7341` (`I2C 400 kHz`) | `F2 (445 nm)` vs `F7 (630 nm)` gated by `F4 (515 nm UV-FL)` |
| 3x LED rails | `Warm 2700K` (`GPIO 16`), `Cold 6500K` (`17`), `UV 405nm` (`18`) | `20 kHz` logic MOSFET spectral rails |
| 5-axis wind array | `N (19), E (20), S (21), W (47), Top -Z (48)` | `25 kHz` silent PWM directional wind vector + `-Z` weight decay |
| forest nomad mode | `850/405 nm` collar beacon + IMU + `21700` cell | dappled `5800K/10000K` canopy sunlight + airborne stride weight commit |

---

## 4. zero-float verification & `g8t.is` capsules

- verified in `src/smart_glass.rs`: `60`-epoch Optical LoRA STE adaptation recovers `-1 -> +1` flips and `-1 -> 0` prunes while keeping `W_base` bit-exact immutable (`fold_b3_seal_asm` before == after), packs 64-byte `DYADGLS1` capsule [`training-corpus/dyad_smart_glass_lora.dg64`](training-corpus/dyad_smart_glass_lora.dg64), and anchors `3` scalar capsules on `https://g8t.is`:
  - `glass_tn_optical_lora_mac_q16`: `6b8ce3f0cab54abe1cf8e0f7b2ba64e8` (`165` B `.text`, `45` insns)
  - `glass_dichoptic_as7341_diff_q16`: `308dfb770f44d730a7a1efae93c5a44a` (`150` B `.text`, `46` insns)
  - `m4nd4l0r4_petal_index_64`, `m4nd4l0r4_dihedral_brush_mask64`, `m4nd4l0r4_trit_pack_fpq64` (`m4nd4l0r4 v0.1.1`)
  - bit-identical `M4ND4L0R4 <-> PhxFrame64` (`Gate-0x62`, canonical seal `0x62e2fee88a238f5d`) bridge across `m4nd4l0r4`, `dyad phx`, `ultrawire-go/phx64.go`, and `https://viz.vaked.dev`!
