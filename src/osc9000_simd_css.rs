#![deny(clippy::float_arithmetic)]

//! Zero-float Rust twin for the FASM-assembled WebAssembly `v128` SIMD
//! OSC-9000 kernel (`wasm/osc9000_ternary_simd.wasm`) and pure CSS parallel
//! ternary SIMD `--nand: calc(-1 * min(var(--trit), var(--nbr)))`.

/// Embedded FASM-assembled WebAssembly 1.0 + SIMD128 module bytes.
pub const OSC9000_FASM_WASM: &[u8] = include_bytes!("../wasm/osc9000_ternary_simd.wasm");

/// FNV-1a 64-bit offset basis and prime shared across FASM WASM, JS, and Rust.
const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
const GATE0X62_PREFIX: u64 = 0x6200_0000_0000_0000;
const GATE0X62_MASK: u64 = 0x00FF_FFFF_FFFF_FFFF;

/// Default oscilloscope sampling rate in integer Hz matching `osc9000_freq_zc64`.
pub const OSC9000_DEFAULT_SAMPLE_RATE_HZ: i32 = 44_100;

/// Full 64-lane state produced by one deterministic `mod 108` OSC-9000 step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc9000StepResult {
    pub mala_norm: i32,
    pub left: [i8; 64],
    pub right: [i8; 64],
    pub nand: [i8; 64],
    pub wave: [i8; 64],
    pub graph_edges: [u8; 64],
    pub gate0x62_seal: u64,
    pub freq_hz: i32,
    pub trigger_hits: u8,
}

/// Summary of WASM binary audit confirming zero floating-point instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmZeroFloatAudit {
    pub valid_magic_version: bool,
    pub byte_len: usize,
    pub has_v128_simd_nand64: bool,
    pub float_opcode_count: usize,
}

/// Strong Kleene NAND(a, b) = -min(a, b) on normalized trits {-1, 0, +1}.
#[inline]
#[must_use]
pub const fn strong_kleene_nand(left: i8, right: i8) -> i8 {
    let m = if left < right { left } else { right };
    -m
}

/// Computes `osc9000_simd_nand64` across 64 ternary lanes using zero floats.
#[must_use]
pub fn osc9000_simd_nand64(left: &[i8; 64], right: &[i8; 64]) -> [i8; 64] {
    let mut out = [0_i8; 64];
    for (dst, (&l, &r)) in out.iter_mut().zip(left.iter().zip(right.iter())) {
        *dst = strong_kleene_nand(l, r);
    }
    out
}

/// Counts rising zero crossings in `wave` and returns exact integer frequency Hz.
#[must_use]
pub fn osc9000_freq_zc64(wave: &[i8; 64], sample_rate_hz: i32) -> i32 {
    if sample_rate_hz <= 0 {
        return 0;
    }
    let mut prev = wave[0];
    let mut zc: u32 = 0;
    for &cur in &wave[1..] {
        if prev < 0 && cur >= 0 {
            zc = zc.saturating_add(1);
        }
        prev = cur;
    }
    ((zc.saturating_mul(sample_rate_hz as u32)) / 63) as i32
}

/// Exact bit-for-bit Rust twin of `osc9000_css_loop_step` from
/// `wasm/osc9000_ternary_simd.fasm`.
#[must_use]
pub fn osc9000_step_exact(mala_idx: i32, gain_q8: i32, trig_q8: i32) -> Osc9000StepResult {
    let mala_norm = mala_idx.rem_euclid(108);
    let mut left = [0_i8; 64];
    let mut right = [0_i8; 64];

    for i in 0..64_usize {
        let iu = i as u32;
        let mu = mala_norm as u32;
        let l = ((iu.wrapping_mul(5).wrapping_add(mu.wrapping_mul(7)).wrapping_add(iu >> 2)) % 3)
            as i8
            - 1;
        let r = ((iu
            .wrapping_add(3)
            .wrapping_mul(11)
            .wrapping_add(mu.wrapping_mul(4))
            .wrapping_add(iu >> 1))
            % 3) as i8
            - 1;
        left[i] = l;
        right[i] = r;
    }

    let nand = osc9000_simd_nand64(&left, &right);
    let mut wave = [0_i8; 64];
    let mut graph_edges = [0_u8; 64];
    let mut h = FNV_OFFSET;
    let mut trigger_hits: u8 = 0;

    for i in 0..64_usize {
        let raw_i32 =
            ((i32::from(nand[i]) * 64 + i32::from(left[i]) * 32).wrapping_mul(gain_q8)) >> 8;
        let raw = raw_i32.clamp(-127, 127) as i8;
        wave[i] = raw;

        let trig: u8 = if i32::from(raw) >= trig_q8 { 1 } else { 0 };
        trigger_hits = trigger_hits.saturating_add(trig);

        let next_node = (((i as i32)
            + 1
            + (i32::from(nand[i]) + 1) * 7
            + (mala_norm & 3))
            & 63) as u8;
        let edge_b = next_node | (trig << 6);
        graph_edges[i] = edge_b;

        let mix32 = ((i32::from(nand[i]) & 0xFF)
            ^ ((i32::from(raw) & 0xFF) << 8)
            ^ ((i32::from(edge_b) & 0xFF) << 16)) as u32;
        h = (h ^ u64::from(mix32)).wrapping_mul(FNV_PRIME);
    }

    let gate0x62_seal = (h & GATE0X62_MASK) | GATE0X62_PREFIX;
    let freq_hz = osc9000_freq_zc64(&wave, OSC9000_DEFAULT_SAMPLE_RATE_HZ);

    Osc9000StepResult {
        mala_norm,
        left,
        right,
        nand,
        wave,
        graph_edges,
        gate0x62_seal,
        freq_hz,
        trigger_hits,
    }
}

/// Validates the FASM WASM header, export name presence, and Code section for
/// zero floating-point scalar opcodes (`f32`/`f64`).
#[must_use]
pub fn audit_wasm_zero_float_opcodes(wasm: &[u8]) -> WasmZeroFloatAudit {
    let valid_magic_version = wasm.len() >= 8 && &wasm[..8] == b"\0asm\x01\0\0\0";
    let has_v128_simd_nand64 = wasm
        .windows(b"osc9000_simd_nand64".len())
        .any(|w| w == b"osc9000_simd_nand64");

    if !valid_magic_version {
        return WasmZeroFloatAudit {
            valid_magic_version: false,
            byte_len: wasm.len(),
            has_v128_simd_nand64,
            float_opcode_count: 0,
        };
    }

    let mut pos = 8_usize;
    let mut float_opcode_count = 0_usize;

    while pos < wasm.len() {
        let sec_id = wasm[pos];
        pos += 1;
        let Some((sec_len, adv)) = read_uleb_u32(&wasm[pos..]) else {
            break;
        };
        pos += adv;
        let end = pos.saturating_add(sec_len as usize).min(wasm.len());
        if sec_id == 0x0A {
            // Walk function bodies in the Code section without mistaking
            // literal integer immediates or type declarations for opcodes
            // as best-effort scan outside raw type headers; specifically flag
            // standard scalar float instructions when 0xFD prefix is absent.
            let body = &wasm[pos..end];
            let Some((count, body_off)) = read_uleb_u32(body) else {
                break;
            };
            let mut cur = body_off;
            for _ in 0..count {
                let Some((fn_len, fadv)) = read_uleb_u32(&body[cur..]) else {
                    break;
                };
                cur += fadv;
                let fn_end = cur.saturating_add(fn_len as usize).min(body.len());
                float_opcode_count += scan_wasm_body_for_float_opcodes(&body[cur..fn_end]);
                cur = fn_end;
            }
        }
        pos = end;
    }

    WasmZeroFloatAudit {
        valid_magic_version,
        byte_len: wasm.len(),
        has_v128_simd_nand64,
        float_opcode_count,
    }
}

fn read_uleb_u32(bytes: &[u8]) -> Option<(u32, usize)> {
    let mut val = 0_u32;
    let mut shift = 0_u32;
    for (idx, &b) in bytes.iter().enumerate().take(5) {
        val |= u32::from(b & 0x7F) << shift;
        if b & 0x80 == 0 {
            return Some((val, idx + 1));
        }
        shift += 7;
    }
    None
}

fn read_sleb_len(bytes: &[u8]) -> usize {
    for (idx, &b) in bytes.iter().enumerate().take(10) {
        if b & 0x80 == 0 {
            return idx + 1;
        }
    }
    bytes.len()
}

fn scan_wasm_body_for_float_opcodes(fn_bytes: &[u8]) -> usize {
    let Some((local_groups, mut cur)) = read_uleb_u32(fn_bytes) else {
        return 0;
    };
    for _ in 0..local_groups {
        let Some((_, c_adv)) = read_uleb_u32(&fn_bytes[cur..]) else {
            return 0;
        };
        cur += c_adv + 1; // count + valtype byte
    }

    let mut float_ops = 0_usize;
    while cur < fn_bytes.len() {
        let op = fn_bytes[cur];
        cur += 1;
        match op {
            // float load/store + float const + float arithmetic + int/float conv
            0x2A..=0x2B | 0x38..=0x39 => {
                float_ops += 1;
                if let Some((_, a1)) = read_uleb_u32(&fn_bytes[cur..]) {
                    cur += a1;
                }
                if let Some((_, a2)) = read_uleb_u32(&fn_bytes[cur..]) {
                    cur += a2;
                }
            }
            0x43 => {
                float_ops += 1;
                cur = cur.saturating_add(4);
            }
            0x44 => {
                float_ops += 1;
                cur = cur.saturating_add(8);
            }
            0x5B..=0x66 | 0x8B..=0xA6 | 0xB2..=0xBB | 0xBE..=0xBF => {
                float_ops += 1;
            }
            0x41 | 0x42 => {
                cur += read_sleb_len(&fn_bytes[cur..]);
            }
            0x28..=0x29 | 0x2C..=0x37 | 0x3A..=0x3E => {
                if let Some((_, a1)) = read_uleb_u32(&fn_bytes[cur..]) {
                    cur += a1;
                }
                if let Some((_, a2)) = read_uleb_u32(&fn_bytes[cur..]) {
                    cur += a2;
                }
            }
            0x02..=0x04 => {
                cur += 1; // blocktype
            }
            0x0C | 0x0D | 0x10 | 0x20..=0x24 => {
                if let Some((_, a1)) = read_uleb_u32(&fn_bytes[cur..]) {
                    cur += a1;
                }
            }
            0xFD => {
                if let Some((simd_op, a1)) = read_uleb_u32(&fn_bytes[cur..]) {
                    cur += a1;
                    // f32x4 / f64x2 SIMD float opcodes live above 0xE0
                    if simd_op >= 0xE0 {
                        float_ops += 1;
                    }
                    // v128.load / v128.store take memarg (2 ULEBs)
                    if simd_op == 0x00 || simd_op == 0x0B {
                        if let Some((_, m1)) = read_uleb_u32(&fn_bytes[cur..]) {
                            cur += m1;
                        }
                        if let Some((_, m2)) = read_uleb_u32(&fn_bytes[cur..]) {
                            cur += m2;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    float_ops
}

/// Emits CSS declarations for the first `limit` lanes showing exact `--trit`,
/// `--nbr`, and pure-CSS `--nand: calc(-1 * min(var(--trit), var(--nbr)))`.
#[must_use]
pub fn render_css_custom_properties(step: &Osc9000StepResult, limit: usize) -> String {
    let n = limit.min(64);
    let mut out = String::new();
    for i in 0..n {
        let edge_to = step.graph_edges[i] & 0x3F;
        let trig = (step.graph_edges[i] >> 6) & 1;
        out.push_str(&format!(
            ".q-lane[data-i=\"{i}\"]{{--trit:{};--nbr:{};--nand:calc(-1 * min(var(--trit),var(--nbr)));--wave:{};--edge:{};--trig:{};}}\n",
            step.left[i], step.right[i], step.wave[i], edge_to, trig
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_binary_has_valid_header_and_zero_float_opcodes() {
        let audit = audit_wasm_zero_float_opcodes(OSC9000_FASM_WASM);
        assert!(audit.valid_magic_version);
        assert!(audit.has_v128_simd_nand64);
        assert_eq!(audit.float_opcode_count, 0);
        assert_eq!(audit.byte_len, 659);
    }

    #[test]
    fn rust_twin_matches_node_fasm_wasm_golden_output() {
        let step = osc9000_step_exact(27, 96, 8);
        assert_eq!(step.mala_norm, 27);
        assert_eq!(step.gate0x62_seal, 0x62e1_a368_469b_ca7f);
        assert_eq!(step.freq_hz, 4200);
        assert_eq!(
            &step.wave[..12],
            &[12, -12, 0, 12, 12, 36, 24, 12, 12, 12, 0, 12]
        );
        assert_eq!(
            &step.graph_edges[..12],
            &[82, 5, 13, 85, 86, 87, 88, 89, 90, 84, 21, 93]
        );
    }

    #[test]
    fn strong_kleene_truth_table_all_nine_pairs() {
        let pairs = [
            (-1, -1, 1),
            (-1, 0, 1),
            (-1, 1, 1),
            (0, -1, 1),
            (0, 0, 0),
            (0, 1, 0),
            (1, -1, 1),
            (1, 0, 0),
            (1, 1, -1),
        ];
        let mut left = [0_i8; 64];
        let mut right = [0_i8; 64];
        for i in 0..64 {
            let p = pairs[i % pairs.len()];
            left[i] = p.0;
            right[i] = p.1;
        }
        let out = osc9000_simd_nand64(&left, &right);
        for i in 0..64 {
            assert_eq!(out[i], pairs[i % pairs.len()].2);
        }
    }

    #[test]
    fn mala_phase_wraps_mod_108_cleanly() {
        assert_eq!(osc9000_step_exact(-1, 96, 8), osc9000_step_exact(107, 96, 8));
        assert_eq!(osc9000_step_exact(135, 96, 8), osc9000_step_exact(27, 96, 8));
    }
}
