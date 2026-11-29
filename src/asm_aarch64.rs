//! ARM64 (`aarch64`) inline assembly and NEON SIMD kernels with safe scalar parity.

/// Sovereign `ULTRA-OMNI-ZENO` seed basis used by both ARM64 `asm!` and Go `ultrawire`.
pub const ZENO_BASIS: u64 = 0x5F74_5302_BDDB_B7DE;
/// 64-bit mixing prime for byte-by-byte `{<3,<3,<3}+1` balanced-ternary seals.
pub const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

/// Single-cycle orthogonal ternary parity interlock: returns `true` iff `(pos & neg) == 0`.
#[inline]
pub const fn check_parity_interlock(pos: u64, neg: u64) -> bool {
    (pos & neg) == 0
}

/// Single-cycle complex ternary parity interlock (`𝒯_ℂ`) across real and imaginary planes.
#[inline]
pub const fn check_complex_parity_interlock(
    br_pos: u64,
    br_neg: u64,
    bi_pos: u64,
    bi_neg: u64,
) -> bool {
    ((br_pos & br_neg) | (bi_pos & bi_neg)) == 0
}

/// Scalar `64b(fpqTernary)` hardware interlock: validates that the top 10 2-bit trits
/// (`9` sector trits `[63..46]` + `1` phase trit `[45..44]`) never hold illegal `0b11`
/// AND that the 20-bit denominator `q_den` (`[19..0]`) is strictly non-zero.
#[inline]
pub const fn check_fpq64_interlock_scalar(word: u64) -> bool {
    let top20 = word >> 44;
    let bad_trits = top20 & (top20 >> 1) & 0x5_5555;
    let q_den = word & 0xF_FFFF;
    bad_trits == 0 && q_den != 0
}

/// ARM64 inline `asm!` single-pass interlock check for a `64b(fpqTernary)` packed word.
#[inline]
pub fn check_fpq64_interlock_asm(word: u64) -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        let ok: u64;
        // SAFETY: pure register bitwise/shift check with no memory dereference or side effects.
        unsafe {
            core::arch::asm!(
                "lsr {top}, {w}, #44",
                "lsr {shr}, {top}, #1",
                "and {bad}, {top}, {shr}",
                "and {bad}, {bad}, {mask20}",
                "and {q}, {w}, {maskq}",
                "cmp {bad}, #0",
                "cset {ok}, eq",
                "cmp {q}, #0",
                "cset {qok}, ne",
                "and {ok}, {ok}, {qok}",
                w = in(reg) word,
                mask20 = in(reg) 0x5_5555u64,
                maskq = in(reg) 0xF_FFFFu64,
                top = out(reg) _,
                shr = out(reg) _,
                bad = out(reg) _,
                q = out(reg) _,
                qok = out(reg) _,
                ok = lateout(reg) ok,
                options(pure, nomem, nostack)
            );
        }
        ok != 0
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        check_fpq64_interlock_scalar(word)
    }
}

#[inline]
fn read_le_u64(bytes: &[u8]) -> u64 {
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[..8]);
    u64::from_le_bytes(arr)
}

/// Scans bare-metal 64-byte cache-line `fpq64` training records (`dyad_baremetal_fpq64.bin` payload),
/// enforcing `ParityInterlockViolation` on prompt/target ternary planes and `check_fpq64_interlock_asm`
/// while accumulating exact ARM64 `trit_dot64_asm` alignment across the entire corpus.
pub fn scan_baremetal_fpq64_records_asm(records_bytes: &[u8]) -> Result<(u64, i64), &'static str> {
    if !records_bytes.len().is_multiple_of(64) {
        return Err("bare-metal fpq64 record slice must be a multiple of 64 bytes");
    }
    let mut count = 0u64;
    let mut dot_sum = 0i64;
    let mut offset = 0usize;
    while offset < records_bytes.len() {
        let rec = &records_bytes[offset..offset + 64];
        let p_pos = read_le_u64(&rec[0..8]);
        let p_neg = read_le_u64(&rec[8..16]);
        let t_pos = read_le_u64(&rec[16..24]);
        let t_neg = read_le_u64(&rec[24..32]);
        let fpq_word = read_le_u64(&rec[32..40]);
        if !check_parity_interlock(p_pos, p_neg) || !check_parity_interlock(t_pos, t_neg) {
            return Err("ParityInterlockViolation in bare-metal corpus record");
        }
        if !check_fpq64_interlock_asm(fpq_word) {
            return Err("Fpq64InterlockViolation in bare-metal corpus record");
        }
        dot_sum += i64::from(trit_dot64_asm(p_pos, p_neg, t_pos, t_neg));
        count += 1;
        offset += 64;
    }
    Ok((count, dot_sum))
}

/// Finalizes a `u64` hash state into 9 balanced-ternary ASCII bytes (`0`, `1`, `T`).
#[inline]
fn extract_9_trits(mut folded: u64) -> [u8; 9] {
    let mut out = [b'0'; 9];
    for slot in &mut out {
        *slot = match folded % 3 {
            0 => b'0',
            1 => b'1',
            _ => b'T',
        };
        folded /= 3;
    }
    out
}

/// Scalar streaming hash round for `{<3,<3,<3}+1` sealing.
#[inline]
pub fn fold_b3_update_scalar(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h = (h ^ u64::from(b)).wrapping_mul(FNV_PRIME);
    }
    h
}

/// ARM64 whole-slice `asm!` streaming loop (`ldrb`/`eor`/`mul`/`subs`/`b.ne`) for `{<3,<3,<3}+1`.
#[inline]
pub fn fold_b3_update_asm(h_init: u64, bytes: &[u8]) -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        if bytes.is_empty() {
            return h_init;
        }
        let mut h = h_init;
        let ptr = bytes.as_ptr();
        let len = bytes.len();
        // SAFETY: `ptr` points to `len` readable initialized bytes in `bytes`; loop post-increments
        // `ptr` and decrements `len` until zero. `b` and `p` use `out`/`inout` so `b` can never alias `p`.
        unsafe {
            core::arch::asm!(
                "cbz {len}, 2f",
                "1:",
                "ldrb {b:w}, [{ptr}], #1",
                "eor {h}, {h}, {b}",
                "mul {h}, {h}, {p}",
                "subs {len}, {len}, #1",
                "b.ne 1b",
                "2:",
                ptr = inout(reg) ptr => _,
                len = inout(reg) len => _,
                h = inout(reg) h,
                p = in(reg) FNV_PRIME,
                b = out(reg) _,
                options(pure, readonly, nostack)
            );
        }
        h
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        fold_b3_update_scalar(h_init, bytes)
    }
}

/// Scalar zero-allocation multi-slice `{<3,<3,<3}+1` 64-bit hash + 9-trit seal.
#[inline]
pub fn fold_b3_seal_parts_scalar(parts: &[&[u8]]) -> (u64, [u8; 9]) {
    let mut h = ZENO_BASIS;
    for part in parts {
        h = fold_b3_update_scalar(h, part);
    }
    let folded = h ^ (h >> 32);
    (h, extract_9_trits(folded))
}

/// ARM64 `asm!` zero-allocation multi-slice `{<3,<3,<3}+1` 64-bit hash + 9-trit seal.
#[inline]
pub fn fold_b3_seal_parts_asm(parts: &[&[u8]]) -> (u64, [u8; 9]) {
    let mut h = ZENO_BASIS;
    for part in parts {
        h = fold_b3_update_asm(h, part);
    }
    let folded = h ^ (h >> 32);
    (h, extract_9_trits(folded))
}

/// Scalar 64-bit hash + 9-trit balanced-ternary (`0`, `1`, `T`) `{<3,<3,<3}+1` seal.
#[inline]
pub fn fold_b3_seal_scalar(bytes: &[u8]) -> (u64, [u8; 9]) {
    fold_b3_seal_parts_scalar(&[bytes])
}

/// ARM64 inline `asm!` (`ldrb` + `eor` + `mul`) `{<3,<3,<3}+1` 64-bit hash + 9-trit seal.
#[inline]
pub fn fold_b3_seal_asm(bytes: &[u8]) -> (u64, [u8; 9]) {
    fold_b3_seal_parts_asm(&[bytes])
}

/// Reads the hardware virtual counter (`cntvct_el0`) via inline ARM64 assembly.
#[inline]
pub fn read_cntvct() -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        let cnt: u64;
        // SAFETY: `cntvct_el0` is an unprivileged read-only architectural cycle/time counter on AArch64.
        unsafe {
            core::arch::asm!(
                "isb",
                "mrs {0}, cntvct_el0",
                out(reg) cnt,
                options(nomem, nostack)
            );
        }
        cnt
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        0
    }
}

/// Hardware 64-bit left shift (`lsl`) demonstrating exact `s`-bit truncation collapse after 64 steps.
#[inline]
pub fn dyadic_bitshift_asm(word: u64, steps: u32) -> u64 {
    if steps >= 64 {
        return 0;
    }
    #[cfg(target_arch = "aarch64")]
    {
        let out: u64;
        let sh = u64::from(steps);
        // SAFETY: pure register-to-register shift with bounded shift count `< 64`.
        unsafe {
            core::arch::asm!(
                "lsl {out}, {inp}, {sh}",
                inp = in(reg) word,
                sh = in(reg) sh,
                out = lateout(reg) out,
                options(pure, nomem, nostack)
            );
        }
        out
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        word << steps
    }
}

/// Portable scalar balanced-ternary 64-trit dot product: `popcount(agree) - popcount(disagree)`.
#[inline]
pub fn trit_dot64_scalar(a_pos: u64, a_neg: u64, b_pos: u64, b_neg: u64) -> i32 {
    let agree = (a_pos & b_pos) | (a_neg & b_neg);
    let disagree = (a_pos & b_neg) | (a_neg & b_pos);
    agree.count_ones() as i32 - disagree.count_ones() as i32
}

/// ARM64 inline `asm!` + NEON SIMD (`vcnt.8`, `addv.8b`) balanced-ternary 64-trit dot product.
#[inline]
pub fn trit_dot64_asm(a_pos: u64, a_neg: u64, b_pos: u64, b_neg: u64) -> i32 {
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        use core::arch::aarch64::{vaddvq_u8, vcntq_u8, vld1q_u64, vreinterpretq_u8_u64};
        let agree: u64;
        let disagree: u64;
        // SAFETY: pure register bitwise operations on `u64` inputs with no memory side effects.
        unsafe {
            core::arch::asm!(
                "and {t0}, {ap}, {bp}",
                "and {t1}, {an}, {bn}",
                "orr {ag}, {t0}, {t1}",
                "and {t0}, {ap}, {bn}",
                "and {t1}, {an}, {bp}",
                "orr {dg}, {t0}, {t1}",
                ap = in(reg) a_pos,
                an = in(reg) a_neg,
                bp = in(reg) b_pos,
                bn = in(reg) b_neg,
                t0 = out(reg) _,
                t1 = out(reg) _,
                ag = out(reg) agree,
                dg = out(reg) disagree,
                options(pure, nomem, nostack)
            );
        }
        let ag_words = [agree, 0u64];
        let dg_words = [disagree, 0u64];
        // SAFETY: both `[u64; 2]` arrays hold 16 initialized bytes for `vld1q_u64`.
        unsafe {
            let ag_bytes = vreinterpretq_u8_u64(vld1q_u64(ag_words.as_ptr()));
            let dg_bytes = vreinterpretq_u8_u64(vld1q_u64(dg_words.as_ptr()));
            let ag_cnt = vaddvq_u8(vcntq_u8(ag_bytes)) as i32;
            let dg_cnt = vaddvq_u8(vcntq_u8(dg_bytes)) as i32;
            ag_cnt - dg_cnt
        }
    }
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        trit_dot64_scalar(a_pos, a_neg, b_pos, b_neg)
    }
}

/// Parity-enforced balanced-ternary 64-trit dot product; rejects overlapping `pos & neg`.
#[inline]
pub fn trit_dot64_checked(a_pos: u64, a_neg: u64, b_pos: u64, b_neg: u64) -> Result<i32, &'static str> {
    if !check_parity_interlock(a_pos, a_neg) || !check_parity_interlock(b_pos, b_neg) {
        return Err("ParityInterlockViolation");
    }
    Ok(trit_dot64_asm(a_pos, a_neg, b_pos, b_neg))
}

/// Scalar complex ternary dot product (`𝒯_ℂ`, 4-plane `spherepopfold` contraction).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn complex_trit_dot64_scalar(
    ar_pos: u64,
    ar_neg: u64,
    ai_pos: u64,
    ai_neg: u64,
    br_pos: u64,
    br_neg: u64,
    bi_pos: u64,
    bi_neg: u64,
) -> Result<(i32, i32), &'static str> {
    if !check_complex_parity_interlock(ar_pos, ar_neg, ai_pos, ai_neg)
        || !check_complex_parity_interlock(br_pos, br_neg, bi_pos, bi_neg)
    {
        return Err("ParityInterlockViolation");
    }
    let re = trit_dot64_scalar(ar_pos, ar_neg, br_pos, br_neg)
        - trit_dot64_scalar(ai_pos, ai_neg, bi_pos, bi_neg);
    let im = trit_dot64_scalar(ar_pos, ar_neg, bi_pos, bi_neg)
        + trit_dot64_scalar(ai_pos, ai_neg, br_pos, br_neg);
    Ok((re, im))
}

/// ARM64 `asm!` + NEON complex ternary dot product (`𝒯_ℂ`, 4-plane `spherepopfold` contraction).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn complex_trit_dot64_asm(
    ar_pos: u64,
    ar_neg: u64,
    ai_pos: u64,
    ai_neg: u64,
    br_pos: u64,
    br_neg: u64,
    bi_pos: u64,
    bi_neg: u64,
) -> Result<(i32, i32), &'static str> {
    if !check_complex_parity_interlock(ar_pos, ar_neg, ai_pos, ai_neg)
        || !check_complex_parity_interlock(br_pos, br_neg, bi_pos, bi_neg)
    {
        return Err("ParityInterlockViolation");
    }
    let re = trit_dot64_asm(ar_pos, ar_neg, br_pos, br_neg)
        - trit_dot64_asm(ai_pos, ai_neg, bi_pos, bi_neg);
    let im = trit_dot64_asm(ar_pos, ar_neg, bi_pos, bi_neg)
        + trit_dot64_asm(ai_pos, ai_neg, br_pos, br_neg);
    Ok((re, im))
}

/// Scalar contraction of a 64-trit weight plane against a 64-lane `i16` activation pod.
#[inline]
pub fn contract64_trit_i16_scalar(pos: u64, neg: u64, act: &[i16; 64]) -> i32 {
    let mut acc = 0i32;
    let mut i = 0usize;
    while i < 64 {
        let mask = 1u64 << i;
        let v = i32::from(act[i]);
        if (pos & mask) != 0 {
            acc += v;
        } else if (neg & mask) != 0 {
            acc -= v;
        }
        i += 1;
    }
    acc
}

/// Multiplier-free ARM64 NEON contraction (`vandq_s16` + `vpadalq_s16`) over 64 `i16` lanes.
#[inline]
pub fn contract64_trit_i16_neon(pos: u64, neg: u64, act: &[i16; 64]) -> i32 {
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        use core::arch::aarch64::{
            vaddvq_s32, vandq_s16, vandq_u16, vcgtq_u16, vdupq_n_s32, vdupq_n_u16, vld1q_s16,
            vld1q_u16, vpadalq_s16, vreinterpretq_s16_u16, vsubq_s32,
        };
        const LANE_BITS: [u16; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
        // SAFETY: `LANE_BITS` has 8 initialized `u16` lanes and `act` has 64 initialized `i16`
        // lanes; every `vld1q_s16` reads `8` lanes inside `[0, 64)`. Separate `acc_pos`/`acc_neg`
        // widen via `vpadalq_s16` without multiplies and without overflow across full `i16::MIN..=i16::MAX`.
        unsafe {
            let lane_bits = vld1q_u16(LANE_BITS.as_ptr());
            let zero = vdupq_n_u16(0);
            let mut acc_pos = vdupq_n_s32(0);
            let mut acc_neg = vdupq_n_s32(0);
            let mut chunk = 0usize;
            while chunk < 8 {
                let shift = chunk * 8;
                let pos_mask = vreinterpretq_s16_u16(vcgtq_u16(
                    vandq_u16(vdupq_n_u16((pos >> shift) as u16), lane_bits),
                    zero,
                ));
                let neg_mask = vreinterpretq_s16_u16(vcgtq_u16(
                    vandq_u16(vdupq_n_u16((neg >> shift) as u16), lane_bits),
                    zero,
                ));
                let activations = vld1q_s16(act.as_ptr().add(shift));
                acc_pos = vpadalq_s16(acc_pos, vandq_s16(activations, pos_mask));
                acc_neg = vpadalq_s16(acc_neg, vandq_s16(activations, neg_mask));
                chunk += 1;
            }
            vaddvq_s32(vsubq_s32(acc_pos, acc_neg))
        }
    }
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        contract64_trit_i16_scalar(pos, neg, act)
    }
}

/// Fixed-point Q16.16 `mem8` `64×64` damped wave lattice constants (`c²=0.18, γ=0.004`).
pub const WAVE_CLAMP: i32 = 200_000_000;
const MEM8_COEFF_CUR: i32 = 130_810; // 2*Q16_ONE - GAMMA_Q16
const MEM8_COEFF_PREV: i32 = 65_274; // Q16_ONE - GAMMA_Q16
const MEM8_C2_COEFF: i32 = 11_796;

#[inline]
fn mem8_cell_scalar(cur: &[i32], prev: &[i32], x: usize, y: usize, dim: usize) -> i32 {
    let idx = y * dim + x;
    let c = cur[idx].clamp(-WAVE_CLAMP, WAVE_CLAMP);
    let p = prev[idx].clamp(-WAVE_CLAMP, WAVE_CLAMP);
    let left = if x > 0 {
        cur[idx - 1].clamp(-WAVE_CLAMP, WAVE_CLAMP)
    } else {
        0
    };
    let right = if x + 1 < dim {
        cur[idx + 1].clamp(-WAVE_CLAMP, WAVE_CLAMP)
    } else {
        0
    };
    let up = if y > 0 {
        cur[idx - dim].clamp(-WAVE_CLAMP, WAVE_CLAMP)
    } else {
        0
    };
    let down = if y + 1 < dim {
        cur[idx + dim].clamp(-WAVE_CLAMP, WAVE_CLAMP)
    } else {
        0
    };
    let lap = left + right + up + down - 4 * c;
    let num = i64::from(c) * i64::from(MEM8_COEFF_CUR)
        - i64::from(p) * i64::from(MEM8_COEFF_PREV)
        + i64::from(lap) * i64::from(MEM8_C2_COEFF);
    (num >> 16).clamp(-i64::from(WAVE_CLAMP), i64::from(WAVE_CLAMP)) as i32
}

/// Scalar Q16.16 damped wave update for one row of `mem8` (`64×64` mandala).
pub fn mem8_step_row_scalar(cur: &[i32], prev: &[i32], row: usize, dim: usize, out_row: &mut [i32]) {
    if dim == 0 || row >= dim || out_row.len() < dim {
        return;
    }
    for (x, slot) in out_row.iter_mut().take(dim).enumerate() {
        *slot = mem8_cell_scalar(cur, prev, x, row, dim);
    }
}

/// 4-wide ARM64 NEON Q16.16 wave row update bit-identical to `mem8_step_row_scalar`.
pub fn mem8_step_row_neon(cur: &[i32], prev: &[i32], row: usize, dim: usize, out_row: &mut [i32]) {
    if dim == 0 || row >= dim || out_row.len() < dim {
        return;
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        use core::arch::aarch64::{
            vaddq_s32, vcombine_s32, vdupq_n_s32, vget_high_s32, vget_low_s32, vld1q_s32,
            vmaxq_s32, vminq_s32, vmlal_n_s32, vmlsl_n_s32, vmull_n_s32, vshlq_n_s32, vshrn_n_s64,
            vst1q_s32, vsubq_s32,
        };
        if dim < 6 {
            mem8_step_row_scalar(cur, prev, row, dim, out_row);
            return;
        }
        out_row[0] = mem8_cell_scalar(cur, prev, 0, row, dim);
        let row_base = row * dim;
        let has_up = row > 0;
        let has_down = row + 1 < dim;
        let mut x = 1usize;
        // SAFETY: `x >= 1` and `x + 4 < dim` keeps `left` (`row_base + x - 1`),
        // `right` (`row_base + x + 1`), `up`, `down`, `cur`, `prev`, and `out_row[x..x+4]` in-bounds.
        unsafe {
            let min_v = vdupq_n_s32(-WAVE_CLAMP);
            let max_v = vdupq_n_s32(WAVE_CLAMP);
            let zero_v = vdupq_n_s32(0);
            while x + 4 < dim {
                let idx = row_base + x;
                let c = vmaxq_s32(vminq_s32(vld1q_s32(cur.as_ptr().add(idx)), max_v), min_v);
                let p = vmaxq_s32(vminq_s32(vld1q_s32(prev.as_ptr().add(idx)), max_v), min_v);
                let l = vmaxq_s32(
                    vminq_s32(vld1q_s32(cur.as_ptr().add(idx - 1)), max_v),
                    min_v,
                );
                let r = vmaxq_s32(
                    vminq_s32(vld1q_s32(cur.as_ptr().add(idx + 1)), max_v),
                    min_v,
                );
                let u = if has_up {
                    vmaxq_s32(
                        vminq_s32(vld1q_s32(cur.as_ptr().add(idx - dim)), max_v),
                        min_v,
                    )
                } else {
                    zero_v
                };
                let d = if has_down {
                    vmaxq_s32(
                        vminq_s32(vld1q_s32(cur.as_ptr().add(idx + dim)), max_v),
                        min_v,
                    )
                } else {
                    zero_v
                };
                let sum4 = vaddq_s32(vaddq_s32(l, r), vaddq_s32(u, d));
                let lap = vsubq_s32(sum4, vshlq_n_s32::<2>(c));

                let mut lo = vmull_n_s32(vget_low_s32(c), MEM8_COEFF_CUR);
                lo = vmlsl_n_s32(lo, vget_low_s32(p), MEM8_COEFF_PREV);
                lo = vmlal_n_s32(lo, vget_low_s32(lap), MEM8_C2_COEFF);

                let mut hi = vmull_n_s32(vget_high_s32(c), MEM8_COEFF_CUR);
                hi = vmlsl_n_s32(hi, vget_high_s32(p), MEM8_COEFF_PREV);
                hi = vmlal_n_s32(hi, vget_high_s32(lap), MEM8_C2_COEFF);

                let res = vcombine_s32(vshrn_n_s64::<16>(lo), vshrn_n_s64::<16>(hi));
                let clamped = vmaxq_s32(vminq_s32(res, max_v), min_v);
                vst1q_s32(out_row.as_mut_ptr().add(x), clamped);
                x += 4;
            }
        }
        while x < dim {
            out_row[x] = mem8_cell_scalar(cur, prev, x, row, dim);
            x += 1;
        }
    }
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        mem8_step_row_scalar(cur, prev, row, dim, out_row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn splitmix(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn clean_plane(seed: &mut u64) -> (u64, u64) {
        let raw_p = splitmix(seed);
        let raw_n = splitmix(seed) & !raw_p;
        (raw_p, raw_n)
    }

    #[test]
    fn asm_and_neon_match_scalar_over_1000_vectors() {
        let mut seed = 0x5F74_5302_BDDB_B7DEu64;
        for _ in 0..1000 {
            let (ap, an) = clean_plane(&mut seed);
            let (bp, bn) = clean_plane(&mut seed);
            assert_eq!(trit_dot64_asm(ap, an, bp, bn), trit_dot64_scalar(ap, an, bp, bn));

            let mut act = [0i16; 64];
            for slot in &mut act {
                *slot = (splitmix(&mut seed) as i16).clamp(-16_000, 16_000);
            }
            assert_eq!(
                contract64_trit_i16_neon(ap, an, &act),
                contract64_trit_i16_scalar(ap, an, &act)
            );

            let (arp, arn) = (ap, an);
            let (aip, ain) = clean_plane(&mut seed);
            let (brp, brn) = (bp, bn);
            let (bip, bin) = clean_plane(&mut seed);
            assert_eq!(
                complex_trit_dot64_asm(arp, arn, aip, ain, brp, brn, bip, bin),
                complex_trit_dot64_scalar(arp, arn, aip, ain, brp, brn, bip, bin)
            );
        }
        // Extreme i16::MIN / i16::MAX bounds must stay overflow-free in multiplier-free NEON.
        let extreme = [i16::MIN; 64];
        assert_eq!(
            contract64_trit_i16_neon(u64::MAX, 0, &extreme),
            contract64_trit_i16_scalar(u64::MAX, 0, &extreme)
        );
        assert_eq!(
            contract64_trit_i16_neon(0, u64::MAX, &extreme),
            contract64_trit_i16_scalar(0, u64::MAX, &extreme)
        );
        // Hardware ParityInterlockViolation must trigger on overlapping (+1, -1) bits.
        assert_eq!(trit_dot64_checked(1, 1, 0, 0), Err("ParityInterlockViolation"));
        assert!(complex_trit_dot64_asm(0, 0, 4, 4, 0, 0, 0, 0).is_err());
    }

    #[test]
    fn dyadic_bitshift_asm_collapses_at_64_bits() {
        let x = 0xB504_F333_F9DE_6484u64;
        assert_eq!(dyadic_bitshift_asm(x, 0), x);
        assert_eq!(dyadic_bitshift_asm(x, 1), x << 1);
        assert_eq!(dyadic_bitshift_asm(x, 63), x << 63);
        assert_eq!(dyadic_bitshift_asm(x, 64), 0);
        assert_eq!(dyadic_bitshift_asm(x, 128), 0);
    }

    #[test]
    fn cntvct_is_monotonic_on_aarch64() {
        let a = read_cntvct();
        let b = read_cntvct();
        assert!(b >= a);
    }

    #[test]
    fn b3_seal_asm_matches_scalar_over_1000_vectors() {
        let mut seed = ZENO_BASIS;
        for step in 0..1000usize {
            let len = (step % 48) + 1;
            let mut buf = Vec::with_capacity(len);
            for _ in 0..len {
                buf.push((splitmix(&mut seed) & 0xFF) as u8);
            }
            assert_eq!(fold_b3_seal_asm(&buf), fold_b3_seal_scalar(&buf));
        }

        let (h, trits) = fold_b3_seal_asm(b"ANDROID_AGY:{<3,<3,<3}+1|am_michael");
        assert_eq!((h, trits), fold_b3_seal_scalar(b"ANDROID_AGY:{<3,<3,<3}+1|am_michael"));
        assert_eq!(
            (h, trits),
            fold_b3_seal_parts_asm(&[b"ANDROID_AGY:{<3,<3,<3}+1|", b"am_michael"])
        );
        assert_eq!(fold_b3_seal_asm(&[]), fold_b3_seal_scalar(&[]));
        assert!(trits.iter().all(|&b| matches!(b, b'0' | b'1' | b'T')));
    }

    #[test]
    fn mem8_neon_row_matches_scalar_bit_for_bit() {
        const DIM: usize = 64;
        let mut seed = ZENO_BASIS ^ 0x4D38_4131;
        let mut cur = vec![0i32; DIM * DIM];
        let mut prev = vec![0i32; DIM * DIM];
        for i in 0..cur.len() {
            let v1 = (splitmix(&mut seed) as i32).clamp(-WAVE_CLAMP, WAVE_CLAMP);
            let v2 = (splitmix(&mut seed) as i32).clamp(-WAVE_CLAMP, WAVE_CLAMP);
            cur[i] = v1;
            prev[i] = v2;
        }
        cur[0] = WAVE_CLAMP;
        prev[0] = -WAVE_CLAMP;
        cur[64 * 32 + 32] = -WAVE_CLAMP;

        let mut out_neon = [0i32; DIM];
        let mut out_scalar = [0i32; DIM];
        for row in 0..DIM {
            mem8_step_row_neon(&cur, &prev, row, DIM, &mut out_neon);
            mem8_step_row_scalar(&cur, &prev, row, DIM, &mut out_scalar);
            assert_eq!(out_neon, out_scalar, "row {row} diverged");
        }
    }

    #[test]
    fn fpq64_interlock_asm_matches_scalar_and_scans_records() {
        let mut seed = ZENO_BASIS ^ 0x6670_7136;
        for _ in 0..1000 {
            let mut w = splitmix(&mut seed);
            // Half of the vectors force valid non-0b11 top 20 bits and non-zero q_den.
            if (seed & 1) == 0 {
                let mut clean_top = 0u64;
                for slot in 0..10u32 {
                    let trit = (splitmix(&mut seed) % 3) & 0x3;
                    let enc = match trit {
                        1 => 0b01,
                        2 => 0b10,
                        _ => 0b00,
                    };
                    clean_top |= enc << (slot * 2);
                }
                let pq = (w & 0x0FFF_FFFF_FFFF) | 1;
                w = (clean_top << 44) | pq;
            }
            assert_eq!(check_fpq64_interlock_asm(w), check_fpq64_interlock_scalar(w));
        }

        // Explicit 0b11 violation and zero-denominator rejection.
        let bad_trit = (0b11u64 << 44) | 1;
        assert!(!check_fpq64_interlock_asm(bad_trit));
        let zero_den = 0b01u64 << 44;
        assert!(!check_fpq64_interlock_asm(zero_den));

        let mut rec = [0u8; 64];
        rec[0..8].copy_from_slice(&0x55u64.to_le_bytes());
        rec[8..16].copy_from_slice(&0x0Au64.to_le_bytes());
        rec[16..24].copy_from_slice(&0x55u64.to_le_bytes());
        rec[24..32].copy_from_slice(&0x0Au64.to_le_bytes());
        let good_fpq = (0b01u64 << 44) | (3u64 << 20) | 2u64;
        rec[32..40].copy_from_slice(&good_fpq.to_le_bytes());
        let (cnt, dot) = scan_baremetal_fpq64_records_asm(&rec).unwrap();
        assert_eq!((cnt, dot), (1, 6));
    }
}
