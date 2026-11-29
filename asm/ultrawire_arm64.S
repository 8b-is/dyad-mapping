// Sovereign bare-metal AArch64 (A64) wire kernels for dyad-mapping / ultrawire v1.9.0.
// Zero floats, zero stack allocations, position-independent leaf functions.

    .text
    .align 2

// x0 = uw_fold_b3_update_a64(x0=h_init, x1=ptr, x2=len, x3=fnv_prime)
    .globl _uw_fold_b3_update_a64
_uw_fold_b3_update_a64:
    cbz     x2, 2f
1:
    ldrb    w4, [x1], #1
    eor     x0, x0, x4
    mul     x0, x0, x3
    subs    x2, x2, #1
    b.ne    1b
2:
    ret

// void uw_ws_xor_mask_a64(x0=ptr, x1=len, w2=mask_le_u32)
    .globl _uw_ws_xor_mask_a64
_uw_ws_xor_mask_a64:
    cbz     x1, 2f
1:
    ldrb    w3, [x0]
    and     w4, w2, #0xff
    eor     w3, w3, w4
    strb    w3, [x0], #1
    ror     w2, w2, #8
    subs    x1, x1, #1
    b.ne    1b
2:
    ret

// x0 = uw_pcm16_abs_sum_a64(x0=pcm_le_ptr, x1=sample_count)
    .globl _uw_pcm16_abs_sum_a64
_uw_pcm16_abs_sum_a64:
    mov     x3, #0
    cbz     x1, 2f
1:
    ldrsh   x4, [x0], #2
    cmp     x4, #0
    cneg    x4, x4, mi
    add     x3, x3, x4
    subs    x1, x1, #1
    b.ne    1b
2:
    mov     x0, x3
    ret

// x0 = uw_fpq64_interlock_a64(x0=word, x1=0x55555, x2=0xFFFFF)
    .globl _uw_fpq64_interlock_a64
_uw_fpq64_interlock_a64:
    lsr     x3, x0, #44
    lsr     x4, x3, #1
    and     x3, x3, x4
    and     x3, x3, x1
    and     x5, x0, x2
    cmp     x3, #0
    cset    w0, eq
    cmp     x5, #0
    cset    w6, ne
    and     w0, w0, w6
    ret
