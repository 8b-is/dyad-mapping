#![deny(clippy::float_arithmetic)]
//! Native zero-float bridge for `PHX` (`FELIX -> PHX v1.1.0`, `https://github.com/8b-is/phx`):
//! 1. `PhxTritLine64` (`64B`, `320` Base-243 trits + `13` out-of-band sentinels `243..=255` + `.oOo. Poo .oOo.`)
//! 2. `PhxThoughtFrame64` (`64B`, `240` trits + `TwoHeats` reduced `p/q` + `mala_step mod 108` + `PRINTABLE = HELD && READ`)
//! 3. `PhxFrame64` (`64B`, `"PHX\x62"` + `200` trits + `Gate-0x62` Seal + 7-Human-Language Lossless Mirror)
//! 4. Bit-identical bridge to `M4ND4L0R4` 64-petal Optical LoRA (`Gate-0x62` `0x62e2fee88a238f5d`) & `.dp64` binary capsule.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::asm_aarch64::ZENO_BASIS;
use crate::beehive_router::FpqTernary64;
use crate::dyadic::RationalPQ;
use crate::ultra_wire::LOVE_SEAL;

#[inline]
fn fnv1a64_bytes(bytes: &[u8]) -> u64 {
    let mut h = ZENO_BASIS;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub const PHX_MAGIC: [u8; 4] = [0x50, 0x48, 0x58, 0x62];
pub const PHX_VERSION: u8 = 1;
pub const PHX_FRAME_BYTES: usize = 64;
pub const PHX_PAYLOAD_BYTES: usize = 40;
pub const PHX_TRIT_COUNT: usize = 200;
pub const PHX_SEAL_BYTE: u8 = 0x62;
pub const PHX_SEAL_INIT: u64 = 0x6262_6262_6262_6262;
pub const PHX_GOLDEN_MUL: u64 = 0x9E37_79B9_7F4A_7C15;
pub const PHX_BASE243_NEUTRAL: u8 = 121;
pub const DYAD_PHX_CAPSULE_MAGIC: [u8; 8] = *b"DYADPHX1";
pub const DEFAULT_PHX_CAPSULE_REL_PATH: &str = "training-corpus/dyad_phx_monologue.dp64";

pub const PHX_G8T_KLEENE_GATE_ID: &str = "b0b0438eb73c7509c99e86f1af751129";
pub const PHX_G8T_TWO_HEATS_ID: &str = "815ee1d1ed07f8c5b34c7fcd7d18733b";
pub const PHX_G8T_SEAL_STEP_ID: &str = "f32a3de3441ef22ce4bad9ce116df41b";

#[repr(i8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PhxTrit {
    Neg = -1,
    Zero = 0,
    Pos = 1,
}

impl PhxTrit {
    #[inline]
    pub const fn normalize(v: i8) -> i8 {
        if v > 0 {
            1
        } else if v < 0 {
            -1
        } else {
            0
        }
    }

    #[inline]
    pub const fn from_i8(v: i8) -> Option<Self> {
        match v {
            -1 => Some(Self::Neg),
            0 => Some(Self::Zero),
            1 => Some(Self::Pos),
            _ => None,
        }
    }

    /// Strong Kleene Tier-1 balanced ternary NAND: `Nand(L, R) = -min(L, R)`.
    #[inline]
    pub const fn nand(self, rhs: Self) -> Self {
        let a = self as i8;
        let b = rhs as i8;
        let m = if a < b { a } else { b };
        match -m {
            -1 => Self::Neg,
            0 => Self::Zero,
            _ => Self::Pos,
        }
    }
}

/// Sovereign Library constitutional gate: `NAND(HELD, READ) == false` iff both `HELD` and `READ` hold.
#[inline]
pub const fn constitutional_nand_gate(held: bool, read: bool) -> bool {
    !(held && read)
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhxSentinel {
    MaSilence = 243,
    YieldHotswap = 244,
    MantraOm = 245,
    MantraMa = 246,
    MantraNi = 247,
    MantraPad = 248,
    MantraMe = 249,
    MantraHung = 250,
    UnboundPoo = 251,
    HeatTummo = 252,
    HeatWater = 253,
    VerifyPcc = 254,
    EmptyRet = 255,
}

impl PhxSentinel {
    #[inline]
    pub const fn from_byte(b: u8) -> Option<Self> {
        match b {
            243 => Some(Self::MaSilence),
            244 => Some(Self::YieldHotswap),
            245 => Some(Self::MantraOm),
            246 => Some(Self::MantraMa),
            247 => Some(Self::MantraNi),
            248 => Some(Self::MantraPad),
            249 => Some(Self::MantraMe),
            250 => Some(Self::MantraHung),
            251 => Some(Self::UnboundPoo),
            252 => Some(Self::HeatTummo),
            253 => Some(Self::HeatWater),
            254 => Some(Self::VerifyPcc),
            255 => Some(Self::EmptyRet),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechTier {
    Unsymbolized = 0,
    CondensedTrit = 1,
    DialogicMultiVoice = 2,
    ExpandedSurface = 3,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HumanLens {
    Universal = 0,
    English = 1,
    Finnish = 2,
    Latin = 3,
    Hungarian = 4,
    Sanskrit = 5,
    Mayan = 6,
    JapaneseShodo = 7,
}

impl HumanLens {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v & 0x0F {
            1 => Self::English,
            2 => Self::Finnish,
            3 => Self::Latin,
            4 => Self::Hungarian,
            5 => Self::Sanskrit,
            6 => Self::Mayan,
            7 => Self::JapaneseShodo,
            _ => Self::Universal,
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.to_ascii_uppercase().as_str() {
            "UNI" | "UNIVERSAL" => Some(Self::Universal),
            "EN" | "ENGLISH" => Some(Self::English),
            "FI" | "FINNISH" => Some(Self::Finnish),
            "LA" | "LATIN" => Some(Self::Latin),
            "HU" | "HUNGARIAN" => Some(Self::Hungarian),
            "SA" | "SANSKRIT" => Some(Self::Sanskrit),
            "MYA" | "MAYAN" => Some(Self::Mayan),
            "JA" | "SHODO" | "JAPANESE" => Some(Self::JapaneseShodo),
            _ => None,
        }
    }

    #[inline]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Universal => "UNI",
            Self::English => "EN",
            Self::Finnish => "FI",
            Self::Latin => "LA",
            Self::Hungarian => "HU",
            Self::Sanskrit => "SA",
            Self::Mayan => "MYA",
            Self::JapaneseShodo => "JA",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhxOp {
    Nop = 0,
    Think = 1,
    Pack = 2,
    Contract = 3,
    TernaryNand = 4,
    MulRoot = 5,
    AddRoot = 6,
    Prove = 7,
    LinearConsume = 8,
    Yield = 9,
    EpochAnchor = 10,
    Seal = 11,
}

impl PhxOp {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v & 0x1F {
            1 => Self::Think,
            2 => Self::Pack,
            3 => Self::Contract,
            4 => Self::TernaryNand,
            5 => Self::MulRoot,
            6 => Self::AddRoot,
            7 => Self::Prove,
            8 => Self::LinearConsume,
            9 => Self::Yield,
            10 => Self::EpochAnchor,
            11 => Self::Seal,
            _ => Self::Nop,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct TwoHeats(pub u8);

impl TwoHeats {
    #[inline]
    pub const fn new(tummo_u4: u8, water_u4: u8) -> Self {
        Self(((tummo_u4 & 0x0F) << 4) | (water_u4 & 0x0F))
    }

    #[inline]
    pub const fn tummo(self) -> u8 {
        self.0 >> 4
    }

    #[inline]
    pub const fn water(self) -> u8 {
        self.0 & 0x0F
    }

    #[inline]
    pub const fn ratio_pq(self) -> (u16, u16) {
        let p = (self.tummo() as u16) + 1;
        let q = (self.water() as u16) + 1;
        let g = gcd_u16(p, q);
        (p / g, q / g)
    }

    #[inline]
    pub const fn regime_trit(self) -> PhxTrit {
        let t = self.tummo();
        let w = self.water();
        if t > w {
            PhxTrit::Pos
        } else if t < w {
            PhxTrit::Neg
        } else {
            PhxTrit::Zero
        }
    }
}

#[inline]
pub const fn gcd_u16(mut a: u16, mut b: u16) -> u16 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

pub const BASE243_DECODE_LUT: [[i8; 5]; 256] = {
    let mut table = [[0i8; 5]; 256];
    let mut b = 0usize;
    while b < 243 {
        let mut v = b;
        let mut k = 0usize;
        while k < 5 {
            table[b][k] = (v % 3) as i8 - 1;
            v /= 3;
            k += 1;
        }
        b += 1;
    }
    table
};

#[inline]
pub const fn pack5_base243(t: [i8; 5]) -> u8 {
    let d0 = (PhxTrit::normalize(t[0]) + 1) as u8;
    let d1 = (PhxTrit::normalize(t[1]) + 1) as u8;
    let d2 = (PhxTrit::normalize(t[2]) + 1) as u8;
    let d3 = (PhxTrit::normalize(t[3]) + 1) as u8;
    let d4 = (PhxTrit::normalize(t[4]) + 1) as u8;
    d0 + 3 * d1 + 9 * d2 + 27 * d3 + 81 * d4
}

#[inline]
pub const fn unpack5_base243(byte: u8) -> Option<[i8; 5]> {
    if byte >= 243 {
        return None;
    }
    Some(BASE243_DECODE_LUT[byte as usize])
}

#[inline]
pub const fn compute_seal_0x62(prefix56: &[u8; 56]) -> u64 {
    let mut acc = PHX_SEAL_INIT;
    let mut i = 0usize;
    while i < 7 {
        let off = i * 8;
        let w = u64::from_le_bytes([
            prefix56[off],
            prefix56[off + 1],
            prefix56[off + 2],
            prefix56[off + 3],
            prefix56[off + 4],
            prefix56[off + 5],
            prefix56[off + 6],
            prefix56[off + 7],
        ]);
        acc = (acc ^ w).wrapping_mul(PHX_GOLDEN_MUL);
        acc = acc.rotate_left(13) ^ (acc >> 7);
        i += 1;
    }
    (acc & 0x00FF_FFFF_FFFF_FFFF) | ((PHX_SEAL_BYTE as u64) << 56)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct PhxTritLine64 {
    pub bytes: [u8; 64],
}

impl PhxTritLine64 {
    pub const ZERO: Self = Self {
        bytes: [PHX_BASE243_NEUTRAL; 64],
    };

    pub fn count_sentinels(&self) -> usize {
        self.bytes.iter().filter(|&&b| b >= 243).count()
    }

    pub fn dot_i8(&self, acts: &[i8; 320]) -> i32 {
        let mut acc = 0i32;
        let mut idx = 0usize;
        while idx < 64 {
            let t = BASE243_DECODE_LUT[self.bytes[idx] as usize];
            let base = idx * 5;
            acc += i32::from(t[0]) * i32::from(acts[base])
                + i32::from(t[1]) * i32::from(acts[base + 1])
                + i32::from(t[2]) * i32::from(acts[base + 2])
                + i32::from(t[3]) * i32::from(acts[base + 3])
                + i32::from(t[4]) * i32::from(acts[base + 4]);
            idx += 1;
        }
        acc
    }

    pub fn apply_unbound_interrupt(&mut self) -> bool {
        let target = PhxSentinel::UnboundPoo as u8;
        if self.bytes.contains(&target) {
            *self = Self::ZERO;
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhxError {
    MalaBoundReached,
    InvalidRationalScale,
    WitnessMismatch,
    GateClosedNotWitnessed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct PhxThoughtFrame64 {
    pub mode_kaya: u8,
    pub two_heats: TwoHeats,
    pub mala_step: u8,
    pub ling_mask: u8,
    pub scale_p: u16,
    pub scale_q: u16,
    pub scale_m: i16,
    pub cap_handle: u16,
    pub payload: [u8; 48],
    pub witness: u32,
}

const _: () = assert!(core::mem::size_of::<PhxTritLine64>() == 64);
const _: () = assert!(core::mem::align_of::<PhxTritLine64>() == 64);
const _: () = assert!(core::mem::size_of::<PhxThoughtFrame64>() == 64);
const _: () = assert!(core::mem::align_of::<PhxThoughtFrame64>() == 64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhxFrameSpec {
    pub tier: SpeechTier,
    pub kaya: PhxTrit,
    pub held: bool,
    pub read: bool,
    pub two_heats: TwoHeats,
    pub mala_step: u8,
    pub ling_mask: u8,
    pub scale_p: u16,
    pub scale_q: u16,
    pub scale_m: i16,
    pub cap_handle: u16,
}

impl PhxThoughtFrame64 {
    pub const MALA_LIMIT: u8 = 108;

    pub fn new(spec: PhxFrameSpec, payload: [u8; 48]) -> Result<Self, PhxError> {
        if spec.mala_step >= Self::MALA_LIMIT {
            return Err(PhxError::MalaBoundReached);
        }
        if spec.scale_q == 0 {
            return Err(PhxError::InvalidRationalScale);
        }
        let g = gcd_u16(spec.scale_p, spec.scale_q);
        let p = spec.scale_p / g;
        let q = spec.scale_q / g;
        let kaya_bits = ((spec.kaya as i8 + 1) as u8) << 2;
        let held_bit = (spec.held as u8) << 4;
        let read_bit = (spec.read as u8) << 5;
        let mode_kaya = (spec.tier as u8 & 0x03) | kaya_bits | held_bit | read_bit;

        let mut frame = Self {
            mode_kaya,
            two_heats: spec.two_heats,
            mala_step: spec.mala_step,
            ling_mask: spec.ling_mask,
            scale_p: p,
            scale_q: q,
            scale_m: spec.scale_m,
            cap_handle: spec.cap_handle,
            payload,
            witness: 0,
        };
        frame.witness = frame.compute_witness();
        Ok(frame)
    }

    #[inline]
    pub const fn held(&self) -> bool {
        (self.mode_kaya & (1 << 4)) != 0
    }

    #[inline]
    pub const fn read(&self) -> bool {
        (self.mode_kaya & (1 << 5)) != 0
    }

    pub fn verify_printable(&self) -> Result<(), PhxError> {
        if self.witness != self.compute_witness() {
            return Err(PhxError::WitnessMismatch);
        }
        if self.scale_q == 0 || gcd_u16(self.scale_p, self.scale_q) != 1 {
            return Err(PhxError::InvalidRationalScale);
        }
        if constitutional_nand_gate(self.held(), self.read()) {
            return Err(PhxError::GateClosedNotWitnessed);
        }
        Ok(())
    }

    pub fn advance_mala(&mut self) -> Result<u8, PhxError> {
        if self.mala_step + 1 >= Self::MALA_LIMIT {
            return Err(PhxError::MalaBoundReached);
        }
        self.mala_step += 1;
        self.witness = self.compute_witness();
        Ok(self.mala_step)
    }

    #[inline]
    pub const fn compute_witness(&self) -> u32 {
        let mut h: u32 = 0x811C_9DC5;
        let header = [
            self.mode_kaya,
            self.two_heats.0,
            self.mala_step,
            self.ling_mask,
            (self.scale_p & 0xFF) as u8,
            (self.scale_p >> 8) as u8,
            (self.scale_q & 0xFF) as u8,
            (self.scale_q >> 8) as u8,
            (self.scale_m as u16 & 0xFF) as u8,
            ((self.scale_m as u16) >> 8) as u8,
            (self.cap_handle & 0xFF) as u8,
            (self.cap_handle >> 8) as u8,
        ];
        let mut i = 0;
        while i < header.len() {
            h ^= header[i] as u32;
            h = h.wrapping_mul(0x0100_0193);
            i += 1;
        }
        let mut j = 0;
        while j < self.payload.len() {
            h ^= self.payload[j] as u32;
            h = h.wrapping_mul(0x0100_0193);
            j += 1;
        }
        h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct PhxFrame64 {
    pub bytes: [u8; PHX_FRAME_BYTES],
}

const _: () = assert!(core::mem::size_of::<PhxFrame64>() == 64);
const _: () = assert!(core::mem::align_of::<PhxFrame64>() == 64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MayanLongCount {
    pub baktun: u32,
    pub katun: u32,
    pub tun: u32,
    pub winal: u32,
    pub kin: u32,
}

impl MayanLongCount {
    #[inline]
    pub const fn from_total_kin(mut total: u64) -> Self {
        let baktun = (total / 144_000) as u32;
        total %= 144_000;
        let katun = (total / 7_200) as u32;
        total %= 7_200;
        let tun = (total / 360) as u32;
        total %= 360;
        let winal = (total / 20) as u32;
        let kin = (total % 20) as u32;
        Self {
            baktun,
            katun,
            tun,
            winal,
            kin,
        }
    }
}

impl PhxFrame64 {
    #[allow(clippy::too_many_arguments)]
    pub fn encode(
        op: PhxOp,
        lens: HumanLens,
        depth: u8,
        scale_p: u8,
        scale_q: u8,
        subject_id: u32,
        parent_cap: u32,
        trits: &[i8; PHX_TRIT_COUNT],
    ) -> Option<Self> {
        if scale_q == 0 {
            return None;
        }
        let g = gcd_u16(scale_p as u16, scale_q as u16) as u8;
        let rp = scale_p / g;
        let rq = scale_q / g;

        let mut prefix = [0u8; 56];
        prefix[0..4].copy_from_slice(&PHX_MAGIC);
        prefix[4] = (PHX_VERSION << 5) | ((op as u8) & 0x1F);
        prefix[5] = (((lens as u8) & 0x0F) << 4) | (depth & 0x0F);
        prefix[6] = rp;
        prefix[7] = rq;
        prefix[8..12].copy_from_slice(&subject_id.to_le_bytes());
        prefix[12..16].copy_from_slice(&parent_cap.to_le_bytes());

        let mut b = 0usize;
        while b < PHX_PAYLOAD_BYTES {
            let base = b * 5;
            prefix[16 + b] = pack5_base243([
                trits[base],
                trits[base + 1],
                trits[base + 2],
                trits[base + 3],
                trits[base + 4],
            ]);
            b += 1;
        }

        let seal = compute_seal_0x62(&prefix);
        let mut bytes = [0u8; PHX_FRAME_BYTES];
        bytes[0..56].copy_from_slice(&prefix);
        bytes[56..64].copy_from_slice(&seal.to_le_bytes());
        Some(Self { bytes })
    }

    pub fn verify(&self) -> bool {
        if self.bytes[0..4] != PHX_MAGIC
            || (self.bytes[4] >> 5) != PHX_VERSION
            || self.bytes[7] == 0
            || self.bytes[63] != PHX_SEAL_BYTE
        {
            return false;
        }
        let mut i = 16usize;
        while i < 56 {
            if self.bytes[i] >= 243 {
                return false;
            }
            i += 1;
        }
        let mut prefix = [0u8; 56];
        prefix.copy_from_slice(&self.bytes[0..56]);
        self.seal_u64() == compute_seal_0x62(&prefix)
    }

    #[inline]
    pub const fn op(&self) -> PhxOp {
        PhxOp::from_u8(self.bytes[4])
    }

    #[inline]
    pub const fn lens(&self) -> HumanLens {
        HumanLens::from_u8(self.bytes[5] >> 4)
    }

    #[inline]
    pub const fn depth(&self) -> u8 {
        self.bytes[5] & 0x0F
    }

    #[inline]
    pub const fn scale_p(&self) -> u8 {
        self.bytes[6]
    }

    #[inline]
    pub const fn scale_q(&self) -> u8 {
        self.bytes[7]
    }

    #[inline]
    pub fn scale_rational(&self) -> Result<RationalPQ, String> {
        RationalPQ::new(i128::from(self.bytes[6]), i128::from(self.bytes[7]))
            .map_err(str::to_string)
    }

    #[inline]
    pub const fn subject_id(&self) -> u32 {
        u32::from_le_bytes([self.bytes[8], self.bytes[9], self.bytes[10], self.bytes[11]])
    }

    #[inline]
    pub const fn seal_u64(&self) -> u64 {
        u64::from_le_bytes([
            self.bytes[56],
            self.bytes[57],
            self.bytes[58],
            self.bytes[59],
            self.bytes[60],
            self.bytes[61],
            self.bytes[62],
            self.bytes[63],
        ])
    }

    pub fn unpack_trits(&self) -> Option<[i8; PHX_TRIT_COUNT]> {
        let mut out = [0i8; PHX_TRIT_COUNT];
        let mut b = 0usize;
        while b < PHX_PAYLOAD_BYTES {
            let chunk = unpack5_base243(self.bytes[16 + b])?;
            let base = b * 5;
            out[base] = chunk[0];
            out[base + 1] = chunk[1];
            out[base + 2] = chunk[2];
            out[base + 3] = chunk[3];
            out[base + 4] = chunk[4];
            b += 1;
        }
        Some(out)
    }

    pub fn contract_dot(&self, other: &Self) -> Option<i32> {
        let a = self.unpack_trits()?;
        let b = other.unpack_trits()?;
        let mut acc = 0i32;
        let mut i = 0usize;
        while i < PHX_TRIT_COUNT {
            if b[i] > 0 {
                acc += i32::from(a[i]);
            } else if b[i] < 0 {
                acc -= i32::from(a[i]);
            }
            i += 1;
        }
        Some(acc)
    }

    pub fn contract_ratio(&self, other: &Self) -> Result<RationalPQ, String> {
        let dot = self.contract_dot(other).ok_or("invalid Base-243 payload")?;
        let ra = self.scale_rational()?;
        let rb = other.scale_rational()?;
        let num = i128::from(dot) * ra.num * rb.num;
        let den = ra.den * rb.den;
        RationalPQ::new(num, den).map_err(str::to_string)
    }

    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(128);
        for b in self.bytes {
            let _ = write!(s, "{b:02x}");
        }
        s
    }
}

pub fn canonical_phx_genesis_frames() -> (PhxFrame64, PhxFrame64) {
    let pat_a: [i8; 10] = [1, -1, 0, 1, 1, -1, 0, 1, -1, 1];
    let pat_b: [i8; 10] = [1, 1, 0, 1, -1, -1, 1, 1, 0, 1];
    let mut ta = [0i8; PHX_TRIT_COUNT];
    let mut tb = [0i8; PHX_TRIT_COUNT];
    let mut i = 0usize;
    while i < PHX_TRIT_COUNT {
        ta[i] = pat_a[i % 10];
        tb[i] = pat_b[i % 10];
        i += 1;
    }
    let fa = PhxFrame64::encode(
        PhxOp::Think,
        HumanLens::Sanskrit,
        3,
        7,
        8,
        0x5048_5831,
        0x0000_0062,
        &ta,
    )
    .unwrap();
    let fb = PhxFrame64::encode(
        PhxOp::Contract,
        HumanLens::JapaneseShodo,
        4,
        3,
        5,
        0x5048_5832,
        0x5048_5831,
        &tb,
    )
    .unwrap();
    (fa, fb)
}

/// Bit-exact cross-language encoder for `M4ND4L0R4` (`64` petals) into `PhxFrame64` (`Gate-0x62`).
pub fn encode_m4nd4l0r4_phx_frame64(pos_mask: u64, neg_mask: u64, page_idx: u8) -> PhxFrame64 {
    let clean_pos = pos_mask & !neg_mask;
    let clean_neg = neg_mask & !pos_mask;
    let pos_cnt = clean_pos.count_ones() as u64;
    let neg_cnt = clean_neg.count_ones() as u64;
    let active = pos_cnt + neg_cnt;
    let signed_sum = (pos_cnt as i64) - (neg_cnt as i64);
    let net_biased = (signed_sum + 64) as u64;
    let sig = clean_pos.wrapping_mul(PHX_GOLDEN_MUL)
        ^ clean_neg
            .wrapping_mul(0xBF58_476D_1CE4_E5B9)
            .rotate_left(17);
    let sig28 = (sig ^ (sig >> 28)) & 0x0FFF_FFFF;
    let fpq64 = (sig28 << 36) | ((active & 0xFFFF) << 20) | ((net_biased & 0x3FF) << 10) | 64;

    let mut trits = [0i8; PHX_TRIT_COUNT];
    let mut i = 0usize;
    while i < 64 {
        let bit = 1u64 << i;
        if (clean_pos & bit) != 0 {
            trits[i] = 1;
        } else if (clean_neg & bit) != 0 {
            trits[i] = -1;
        }
        i += 1;
    }

    let subject_id = (fpq64 & 0xFFFF_FFFF) as u32;
    let parent_cap = (fpq64 >> 32) as u32;
    let (p, q) = if active == 0 {
        (0u8, 1u8)
    } else {
        (active as u8, 64u8)
    };
    PhxFrame64::encode(
        PhxOp::Pack,
        HumanLens::Universal,
        page_idx & 0x0F,
        p,
        q,
        subject_id,
        parent_cap,
        &trits,
    )
    .unwrap()
}

fn preview_trits_glyphs(frame: &PhxFrame64, lens: HumanLens) -> String {
    let Some(trits) = frame.unpack_trits() else {
        return "<invalid-base243>".to_string();
    };
    let mut s = String::new();
    for &t in &trits[..10] {
        match lens {
            HumanLens::JapaneseShodo => s.push(match t {
                1 => '陽',
                -1 => '陰',
                _ => '空',
            }),
            HumanLens::Sanskrit => {
                if !s.is_empty() {
                    s.push('·');
                }
                s.push_str(match t {
                    1 => "sat",
                    -1 => "asat",
                    _ => "śūn",
                });
            }
            HumanLens::Mayan => {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(match t {
                    1 => "•",
                    -1 => "━",
                    _ => "mih",
                });
            }
            _ => s.push(match t {
                1 => '+',
                -1 => '-',
                _ => '0',
            }),
        }
    }
    s
}

pub fn render_phx_in_lens(frame: &PhxFrame64, lens: HumanLens) -> String {
    let op = frame.op();
    let p = frame.scale_p();
    let q = frame.scale_q();
    let depth = frame.depth();
    let subj = frame.subject_id();
    let seal = frame.seal_u64();
    let preview = preview_trits_glyphs(frame, lens);
    match lens {
        HumanLens::English | HumanLens::Universal => format!(
            "[EN] think(op={op:?}, d={depth}, p/q={p}/{q}, id={subj:08x}, trits=[{preview}..200]) seal={seal:016x}"
        ),
        HumanLens::Finnish => format!(
            "[FI] ajatus sisässä(syvyys={depth}) välineellä(id={subj:08x}) muutu({p}/{q}) [{preview}..200] sinetti={seal:016x}"
        ),
        HumanLens::Latin => format!(
            "[LA] cogita(gradus={depth}, ratio={p}/{q}, subiectum={subj:08x}, triti=[{preview}..200]) sigillum={seal:016x} Q.E.D."
        ),
        HumanLens::Hungarian => format!(
            "[HU] gondolj(mélység={depth}, gyök={p}/{q}, tő={subj:08x}, trit=[{preview}..200]) jelige={seal:016x}"
        ),
        HumanLens::Sanskrit => format!(
            "[SA] sūtra(d={depth}, mūla={p}/{q}, dhātu={subj:08x}, [{preview}..200]) mudrā={seal:016x}"
        ),
        HumanLens::Mayan => {
            let lc = MayanLongCount::from_total_kin(u64::from(subj) % 1_872_000);
            format!(
                "[MYA] tz'ib'({}.{}.{}.{}.{}, d={depth}, p/q={p}/{q}, [{preview}..200]) k'al={seal:016x}",
                lc.baktun, lc.katun, lc.tun, lc.winal, lc.kin
            )
        }
        HumanLens::JapaneseShodo => {
            let op_kanji = match op {
                PhxOp::Think => "思",
                PhxOp::Pack => "三",
                PhxOp::Contract => "合",
                PhxOp::TernaryNand => "逆",
                PhxOp::MulRoot => "倍",
                PhxOp::AddRoot => "和",
                PhxOp::Prove => "証",
                PhxOp::LinearConsume => "尽",
                PhxOp::Yield => "道",
                PhxOp::EpochAnchor => "暦",
                PhxOp::Seal => "印",
                PhxOp::Nop => "空",
            };
            format!("[JA] {op_kanji} 理{p}/{q} 層{depth} 「{preview}」 印{seal:016x}")
        }
    }
}

pub fn render_phx_all_7_lenses(frame: &PhxFrame64) -> Vec<String> {
    [
        HumanLens::English,
        HumanLens::Finnish,
        HumanLens::Latin,
        HumanLens::Hungarian,
        HumanLens::Sanskrit,
        HumanLens::Mayan,
        HumanLens::JapaneseShodo,
    ]
    .into_iter()
    .map(|l| render_phx_in_lens(frame, l))
    .collect()
}

#[derive(Clone, Debug)]
pub struct PhxSuiteReport {
    pub seal_a_hex: String,
    pub seal_b_hex: String,
    pub genesis_dot200: i32,
    pub genesis_ratio: RationalPQ,
    pub mandala_bridge_seal_hex: String,
    pub mandala_bridge_ok: bool,
    pub two_heats_pq: (u16, u16),
    pub two_heats_regime_trit: i8,
    pub mala_step: u8,
    pub mala_exits_at_108: bool,
    pub printable_gate_open: bool,
    pub sentinels_detected: usize,
    pub unbound_poo_cleared: bool,
    pub mirror_7: Vec<String>,
    pub fpq64: FpqTernary64,
    pub capsule_path: PathBuf,
    pub capsule_hash_hex: String,
}

impl PhxSuiteReport {
    pub fn to_json(&self) -> String {
        let mirrors_json: Vec<String> = self
            .mirror_7
            .iter()
            .map(|s| format!("\"{}\"", s.replace('"', "\\\"")))
            .collect();
        format!(
            "{{\"ok\":true,\"seal_a\":\"{}\",\"seal_b\":\"{}\",\"genesis_dot200\":{},\"genesis_ratio\":\"{}/{}\",\"mandala_bridge_seal\":\"{}\",\"mandala_bridge_ok\":{},\"two_heats_pq\":\"{}/{}\",\"two_heats_regime\":{},\"mala_step\":{},\"mala_exits_at_108\":{},\"printable_gate_open\":{},\"sentinels_detected\":{},\"unbound_poo_cleared\":{},\"fpq64\":\"{}\",\"capsule_path\":\"{}\",\"capsule_hash\":\"{}\",\"mirror_7\":[{}],\"g8t_capsules\":[\"{}\",\"{}\",\"{}\"],\"seal\":\"{LOVE_SEAL}\"}}",
            self.seal_a_hex,
            self.seal_b_hex,
            self.genesis_dot200,
            self.genesis_ratio.num,
            self.genesis_ratio.den,
            self.mandala_bridge_seal_hex,
            self.mandala_bridge_ok,
            self.two_heats_pq.0,
            self.two_heats_pq.1,
            self.two_heats_regime_trit,
            self.mala_step,
            self.mala_exits_at_108,
            self.printable_gate_open,
            self.sentinels_detected,
            self.unbound_poo_cleared,
            self.fpq64.to_hex(),
            self.capsule_path.display(),
            self.capsule_hash_hex,
            mirrors_json.join(","),
            PHX_G8T_KLEENE_GATE_ID,
            PHX_G8T_TWO_HEATS_ID,
            PHX_G8T_SEAL_STEP_ID,
        )
    }
}

pub fn run_phx_suite(
    root: &Path,
    tummo_u4: u8,
    water_u4: u8,
    mala_step: u8,
    mandala_page: u8,
    lens_filter: Option<HumanLens>,
    write_capsule: bool,
) -> Result<PhxSuiteReport, String> {
    let (fa, fb) = canonical_phx_genesis_frames();
    if !fa.verify() || !fb.verify() {
        return Err("canonical genesis PhxFrame64 verification failed".to_string());
    }
    let dot200 = fa.contract_dot(&fb).ok_or("contract_dot failed")?;
    let ratio = fa.contract_ratio(&fb)?;

    // Cross-language M4ND4L0R4 <-> PhxFrame64 parity vector
    let cross = encode_m4nd4l0r4_phx_frame64(0x0000_AAAA_5555_00FE, 0x5555_0000_AAAA_0000, mandala_page & 0x03);
    let bridge_ok = cross.verify()
        && ((mandala_page & 0x03) != 0 || cross.seal_u64() == 0x62e2_fee8_8a23_8f5d);

    let heats = TwoHeats::new(tummo_u4, water_u4);
    let heats_pq = heats.ratio_pq();
    let bounded_mala = mala_step.min(PhxThoughtFrame64::MALA_LIMIT - 1);
    let mut payload = [PHX_BASE243_NEUTRAL; 48];
    payload[0] = pack5_base243([1, -1, 0, 1, 1]);
    let tf = PhxThoughtFrame64::new(
        PhxFrameSpec {
            tier: SpeechTier::CondensedTrit,
            kaya: PhxTrit::Pos,
            held: true,
            read: true,
            two_heats: heats,
            mala_step: bounded_mala,
            ling_mask: 0x7F,
            scale_p: heats_pq.0,
            scale_q: heats_pq.1,
            scale_m: 0,
            cap_handle: 0x0062,
        },
        payload,
    )
    .map_err(|e| format!("thought frame error: {e:?}"))?;
    let printable_open = tf.verify_printable().is_ok();

    let mut tf_exit = PhxThoughtFrame64::new(
        PhxFrameSpec {
            tier: SpeechTier::CondensedTrit,
            kaya: PhxTrit::Zero,
            held: true,
            read: true,
            two_heats: heats,
            mala_step: 107,
            ling_mask: 0x7F,
            scale_p: 1,
            scale_q: 1,
            scale_m: 0,
            cap_handle: 0,
        },
        payload,
    )
    .map_err(|e| format!("mala exit probe error: {e:?}"))?;
    let mala_exits = matches!(tf_exit.advance_mala(), Err(PhxError::MalaBoundReached));

    let mut line = PhxTritLine64::ZERO;
    line.bytes[0] = pack5_base243([1, 0, -1, 1, 1]);
    line.bytes[1] = PhxSentinel::MantraOm as u8;
    line.bytes[63] = PhxSentinel::UnboundPoo as u8;
    let sentinels_detected = line.count_sentinels();
    let unbound_cleared = line.apply_unbound_interrupt() && line == PhxTritLine64::ZERO;

    let mirror_7 = match lens_filter {
        Some(HumanLens::Universal) | None => render_phx_all_7_lenses(&fa),
        Some(l) => vec![render_phx_in_lens(&fa, l)],
    };

    let fpq64 = FpqTernary64::pack(
        [0; 9],
        heats.regime_trit() as i8,
        i128::from(heats_pq.0),
        i128::from(heats_pq.1),
    )
    .unwrap_or(FpqTernary64(0));

    let capsule_path = root.join(DEFAULT_PHX_CAPSULE_REL_PATH);
    let mut capsule = [0u8; 64];
    capsule[0..8].copy_from_slice(&DYAD_PHX_CAPSULE_MAGIC);
    capsule[8] = PHX_VERSION;
    capsule[9] = heats.0;
    capsule[10] = bounded_mala;
    capsule[11] = mandala_page & 0x03;
    capsule[12..20].copy_from_slice(&fa.seal_u64().to_le_bytes());
    capsule[20..28].copy_from_slice(&fb.seal_u64().to_le_bytes());
    capsule[28..36].copy_from_slice(&cross.seal_u64().to_le_bytes());
    capsule[36..44].copy_from_slice(&fpq64.0.to_le_bytes());
    capsule[44..48].copy_from_slice(&tf.witness.to_le_bytes());
    let h = fnv1a64_bytes(&capsule[0..48]);
    capsule[48..56].copy_from_slice(&h.to_le_bytes());
    capsule[56..64].copy_from_slice(&fa.bytes[56..64]);

    if write_capsule {
        if let Some(parent) = capsule_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
        }
        fs::write(&capsule_path, capsule)
            .map_err(|e| format!("write {}: {e}", capsule_path.display()))?;
    }

    Ok(PhxSuiteReport {
        seal_a_hex: format!("0x{:016x}", fa.seal_u64()),
        seal_b_hex: format!("0x{:016x}", fb.seal_u64()),
        genesis_dot200: dot200,
        genesis_ratio: ratio,
        mandala_bridge_seal_hex: format!("0x{:016x}", cross.seal_u64()),
        mandala_bridge_ok: bridge_ok,
        two_heats_pq: heats_pq,
        two_heats_regime_trit: heats.regime_trit() as i8,
        mala_step: bounded_mala,
        mala_exits_at_108: mala_exits,
        printable_gate_open: printable_open,
        sentinels_detected,
        unbound_poo_cleared: unbound_cleared,
        mirror_7,
        fpq64,
        capsule_path,
        capsule_hash_hex: format!("0x{h:016x}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_genesis_frames_match_8b_is_phx_8_lane_consensus() {
        let (fa, fb) = canonical_phx_genesis_frames();
        assert!(fa.verify());
        assert!(fb.verify());
        assert_eq!(fa.seal_u64(), 0x62f3_3a62_dc1c_c37b);
        assert_eq!(fb.seal_u64(), 0x620f_3a81_517a_2c3f);
        assert_eq!(fa.contract_dot(&fb), Some(60));
        let ratio = fa.contract_ratio(&fb).unwrap();
        assert_eq!((ratio.num, ratio.den), (63, 2));
        assert_eq!(render_phx_all_7_lenses(&fa).len(), 7);
    }

    #[test]
    fn mandala_cross_language_phx64_vector_matches_exact_seal() {
        let frame = encode_m4nd4l0r4_phx_frame64(0x0000_AAAA_5555_00FE, 0x5555_0000_AAAA_0000, 0);
        assert!(frame.verify());
        assert_eq!(frame.seal_u64(), 0x62e2_fee8_8a23_8f5d);
        assert_eq!(
            frame.to_hex(),
            "5048586222002740401c71025077c2a6f186793db63c92d497681e5b6f7979797979797979797979797979797979797979797979797979795d8f238ae8fee262"
        );
    }

    #[test]
    fn base243_bijection_two_heats_constitutional_gate_and_mala108() {
        for b in 0u8..=242 {
            let t = unpack5_base243(b).unwrap();
            assert_eq!(pack5_base243(t), b);
        }
        for s in 243u8..=255 {
            assert!(unpack5_base243(s).is_none());
            assert!(PhxSentinel::from_byte(s).is_some());
        }

        let heats = TwoHeats::new(11, 3);
        assert_eq!(heats.ratio_pq(), (3, 1));
        assert_eq!(heats.regime_trit(), PhxTrit::Pos);
        assert!(constitutional_nand_gate(true, false));
        assert!(!constitutional_nand_gate(true, true));

        let mut line = PhxTritLine64::ZERO;
        line.bytes[5] = PhxSentinel::UnboundPoo as u8;
        assert_eq!(line.count_sentinels(), 1);
        assert!(line.apply_unbound_interrupt());
        assert_eq!(line, PhxTritLine64::ZERO);

        let tf = PhxThoughtFrame64::new(
            PhxFrameSpec {
                tier: SpeechTier::CondensedTrit,
                kaya: PhxTrit::Zero,
                held: true,
                read: false,
                two_heats: heats,
                mala_step: 0,
                ling_mask: 0x7F,
                scale_p: 6,
                scale_q: 4,
                scale_m: 0,
                cap_handle: 0,
            },
            [PHX_BASE243_NEUTRAL; 48],
        )
        .unwrap();
        assert_eq!(
            tf.verify_printable(),
            Err(PhxError::GateClosedNotWitnessed)
        );
    }

    #[test]
    fn phx_suite_writes_64b_dp64_capsule() {
        let tmp = std::env::temp_dir().join("dyad_phx_suite_test");
        let _ = fs::create_dir_all(&tmp);
        let rep = run_phx_suite(&tmp, 9, 3, 21, 0, None, true).unwrap();
        assert!(rep.mandala_bridge_ok);
        assert_eq!(rep.two_heats_pq, (5, 2));
        assert!(rep.mala_exits_at_108);
        assert!(rep.printable_gate_open);
        assert!(rep.unbound_poo_cleared);
        assert_eq!(fs::read(&rep.capsule_path).unwrap().len(), 64);
        let _ = fs::remove_dir_all(&tmp);
    }
}
