//! Exact rational `p/q` arithmetic, dyadic (`2x mod 1`) & Rényi (`βx mod 1`) shift maps,
//! Ruelle–Frobenius–Perron Bernoulli eigenfunctions, Takagi triangle-wave fractals, and 1D Ising RG.

use core::cmp::Ordering;
use core::fmt;

/// Canonical reduced exact rational `num / den` (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RationalPQ {
    pub num: i128,
    pub den: i128,
}

impl RationalPQ {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };

    pub fn new(num: i128, den: i128) -> Result<Self, &'static str> {
        if den == 0 {
            return Err("division by zero in RationalPQ");
        }
        let (n, d) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd_i128(n.abs(), d);
        Ok(Self {
            num: n / g,
            den: d / g,
        })
    }

    #[inline]
    pub const fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, &'static str> {
        let n = self
            .num
            .checked_mul(rhs.den)
            .and_then(|a| rhs.num.checked_mul(self.den).and_then(|b| a.checked_add(b)))
            .ok_or("RationalPQ addition overflow")?;
        let d = self
            .den
            .checked_mul(rhs.den)
            .ok_or("RationalPQ denominator overflow")?;
        Self::new(n, d)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, &'static str> {
        self.checked_add(Self {
            num: -rhs.num,
            den: rhs.den,
        })
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, &'static str> {
        let g1 = gcd_i128(self.num.abs(), rhs.den);
        let g2 = gcd_i128(rhs.num.abs(), self.den);
        let n = (self.num / g1)
            .checked_mul(rhs.num / g2)
            .ok_or("RationalPQ multiplication overflow")?;
        let d = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or("RationalPQ denominator overflow")?;
        Self::new(n, d)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, &'static str> {
        if rhs.num == 0 {
            return Err("RationalPQ divide by zero");
        }
        self.checked_mul(Self::new(rhs.den, rhs.num)?)
    }

    pub fn pow_u32(self, mut exp: u32) -> Result<Self, &'static str> {
        let mut base = self;
        let mut acc = Self::ONE;
        while exp > 0 {
            if (exp & 1) == 1 {
                acc = acc.checked_mul(base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.checked_mul(base)?;
            }
        }
        Ok(acc)
    }

    /// Fractional part in `[0, 1)`.
    pub fn rem_unit(self) -> Self {
        let r = self.num.rem_euclid(self.den);
        Self {
            num: r,
            den: self.den,
        }
    }
}

impl Ord for RationalPQ {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.num == other.num && self.den == other.den {
            return Ordering::Equal;
        }
        let g = gcd_i128(self.den, other.den);
        let d_other = other.den / g;
        let d_self = self.den / g;
        if let (Some(lhs), Some(rhs)) = (self.num.checked_mul(d_other), other.num.checked_mul(d_self)) {
            return lhs.cmp(&rhs);
        }
        // Overflow-safe exact comparison via floor + recursive continued-fraction tail.
        let mut a_num = self.num;
        let mut a_den = self.den;
        let mut b_num = other.num;
        let mut b_den = other.den;
        let mut flip = false;
        loop {
            let qa = a_num.div_euclid(a_den);
            let qb = b_num.div_euclid(b_den);
            if qa != qb {
                return if flip { qb.cmp(&qa) } else { qa.cmp(&qb) };
            }
            let ra = a_num.rem_euclid(a_den);
            let rb = b_num.rem_euclid(b_den);
            if ra == 0 && rb == 0 {
                return Ordering::Equal;
            }
            if ra == 0 {
                return if flip { Ordering::Greater } else { Ordering::Less };
            }
            if rb == 0 {
                return if flip { Ordering::Less } else { Ordering::Greater };
            }
            a_num = a_den;
            a_den = ra;
            b_num = b_den;
            b_den = rb;
            flip = !flip;
        }
    }
}

impl PartialOrd for RationalPQ {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for RationalPQ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

#[inline]
const fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

/// Parses `"p/q"` or integer `"p"` into a canonical `RationalPQ`.
pub fn parse_rational(spec: &str) -> Result<RationalPQ, String> {
    let trimmed = spec.trim();
    if let Some((a, b)) = trimmed.split_once('/') {
        let num: i128 = a.trim().parse().map_err(|e| format!("bad numerator: {e}"))?;
        let den: i128 = b
            .trim()
            .parse()
            .map_err(|e| format!("bad denominator: {e}"))?;
        RationalPQ::new(num, den).map_err(|e| e.to_string())
    } else {
        let num: i128 = trimmed
            .parse()
            .map_err(|e| format!("bad rational '{trimmed}': {e}"))?;
        Ok(RationalPQ::from_int(num))
    }
}

/// Rényi integer-base shift `T_b(x) = (b * x) mod 1` on `[0, 1)`.
pub fn beta_shift(x: RationalPQ, base: u32) -> Result<(u32, RationalPQ), &'static str> {
    if base < 2 {
        return Err("beta_shift base must be >= 2");
    }
    let b = i128::from(base);
    let unit = x.rem_unit();
    let scaled = unit.num.checked_mul(b).ok_or("beta_shift overflow")?;
    let digit = (scaled / unit.den) as u32;
    let rem = scaled.rem_euclid(unit.den);
    Ok((digit, RationalPQ::new(rem, unit.den)?))
}

#[derive(Clone, Debug)]
pub struct OrbitReport {
    pub x0: RationalPQ,
    pub base: u32,
    pub orbit: Vec<RationalPQ>,
    pub digits: Vec<u32>,
    pub transient_k: Option<usize>,
    pub period_q: Option<usize>,
    pub truncated_53: Vec<u64>,
}

/// Computes the exact rational orbit of `T_b(x) = b*x mod 1`, detects exact transient `k` &
/// period `q`, and contrasts against a `53`-bit truncated shift losing `1` bit per step.
pub fn analyze_orbit(x0: RationalPQ, base: u32, max_steps: usize) -> Result<OrbitReport, &'static str> {
    let mut cur = x0.rem_unit();
    let mut orbit = vec![cur];
    let mut digits = Vec::new();
    let mut transient_k = None;
    let mut period_q = None;

    for _ in 0..max_steps {
        let (d, next) = beta_shift(cur, base)?;
        digits.push(d);
        if let Some(pos) = orbit.iter().position(|&prev| prev == next) {
            if transient_k.is_none() {
                transient_k = Some(pos);
                period_q = Some(orbit.len() - pos);
            }
            orbit.push(next);
            if period_q.is_some() && orbit.len() >= max_steps.min(pos + 6) {
                break;
            }
        } else {
            orbit.push(next);
        }
        cur = next;
    }

    // Compare against 53-bit truncated shift (`s = 53`), losing log2(base) bits per step.
    let mask53 = (1u64 << 53) - 1;
    let mut trunc = (((x0.rem_unit().num as u128) << 53) / (x0.rem_unit().den as u128)) as u64;
    let mut truncated_53 = vec![trunc];
    for _ in 0..max_steps {
        trunc = ((u128::from(trunc) * u128::from(base)) as u64) & mask53;
        truncated_53.push(trunc);
    }

    Ok(OrbitReport {
        x0: x0.rem_unit(),
        base,
        orbit,
        digits,
        transient_k,
        period_q,
        truncated_53,
    })
}

/// Evaluates the Bernoulli polynomial `B_n(x)` for `n in 0..=4` in exact `RationalPQ`.
pub fn bernoulli_poly(n: usize, x: RationalPQ) -> Result<RationalPQ, &'static str> {
    let half = RationalPQ::new(1, 2)?;
    let sixth = RationalPQ::new(1, 6)?;
    let thirtieth = RationalPQ::new(1, 30)?;
    let three_halves = RationalPQ::new(3, 2)?;
    let two = RationalPQ::from_int(2);
    match n {
        0 => Ok(RationalPQ::ONE),
        1 => x.checked_sub(half),
        2 => {
            let x2 = x.checked_mul(x)?;
            x2.checked_sub(x)?.checked_add(sixth)
        }
        3 => {
            let x2 = x.checked_mul(x)?;
            let x3 = x2.checked_mul(x)?;
            let t2 = three_halves.checked_mul(x2)?;
            let t1 = half.checked_mul(x)?;
            x3.checked_sub(t2)?.checked_add(t1)
        }
        4 => {
            let x2 = x.checked_mul(x)?;
            let x3 = x2.checked_mul(x)?;
            let x4 = x3.checked_mul(x)?;
            let t3 = two.checked_mul(x3)?;
            x4.checked_sub(t3)?.checked_add(x2)?.checked_sub(thirtieth)
        }
        _ => Err("bernoulli_poly supports degree 0..=4"),
    }
}

/// Verifies the Ruelle–Frobenius–Perron eigenfunction law `(L_b B_n)(x) == b^{-n} B_n(x)`.
/// Returns `(lhs, rhs, residual = lhs - rhs)`.
pub fn verify_frobenius_perron_bernoulli(
    base: u32,
    degree: usize,
    x: RationalPQ,
) -> Result<(RationalPQ, RationalPQ, RationalPQ), &'static str> {
    if base < 2 {
        return Err("frobenius-perron base must be >= 2");
    }
    let b = RationalPQ::from_int(i128::from(base));
    let mut sum = RationalPQ::ZERO;
    for j in 0..base {
        let arg = x.checked_add(RationalPQ::from_int(i128::from(j)))?.checked_div(b)?;
        sum = sum.checked_add(bernoulli_poly(degree, arg)?)?;
    }
    let lhs = sum.checked_div(b)?;
    let eigenvalue = RationalPQ::new(1, i128::from(base).pow(degree as u32))?;
    let rhs = eigenvalue.checked_mul(bernoulli_poly(degree, x)?)?;
    let res = lhs.checked_sub(rhs)?;
    Ok((lhs, rhs, res))
}

/// Distance-to-nearest-integer triangle wave `phi(x) = min(x mod 1, 1 - (x mod 1))` in `[0, 1/2]`.
pub fn triangle_wave(x: RationalPQ) -> Result<RationalPQ, &'static str> {
    let frac = x.rem_unit();
    let comp = RationalPQ::ONE.checked_sub(frac)?;
    Ok(if frac <= comp { frac } else { comp })
}

/// Exact rational partial sum of Takagi's blancmange fractal in linear `O(depth)` time:
/// `T_w(x) = sum_{n=0..=depth} w^n * phi(2^n * x)`.
pub fn takagi_partial(x: RationalPQ, w: RationalPQ, depth: u32) -> Result<RationalPQ, &'static str> {
    let mut acc = RationalPQ::ZERO;
    let mut scale_x = x;
    let mut w_pow = RationalPQ::ONE;
    let two = RationalPQ::from_int(2);
    for _ in 0..=depth {
        let term = w_pow.checked_mul(triangle_wave(scale_x)?)?;
        acc = acc.checked_add(term)?;
        w_pow = w_pow.checked_mul(w)?;
        scale_x = scale_x.checked_mul(two)?;
    }
    Ok(acc)
}

/// 1D Ising renormalization-group decimation parameter step `u' = 2u mod 1`.
pub fn ising_rg_step(u: RationalPQ) -> Result<RationalPQ, &'static str> {
    Ok(beta_shift(u, 2)?.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_of_11_over_24_has_transient_3_and_period_2() {
        let x0 = RationalPQ::new(11, 24).unwrap();
        let rep = analyze_orbit(x0, 2, 10).unwrap();
        assert_eq!(rep.transient_k, Some(3));
        assert_eq!(rep.period_q, Some(2));
        assert_eq!(rep.orbit[0], RationalPQ::new(11, 24).unwrap());
        assert_eq!(rep.orbit[1], RationalPQ::new(11, 12).unwrap());
        assert_eq!(rep.orbit[2], RationalPQ::new(5, 6).unwrap());
        assert_eq!(rep.orbit[3], RationalPQ::new(2, 3).unwrap());
        assert_eq!(rep.orbit[4], RationalPQ::new(1, 3).unwrap());
        assert_eq!(rep.orbit[5], RationalPQ::new(2, 3).unwrap());
    }

    #[test]
    fn triadic_orbit_of_11_over_24_is_exact() {
        let x0 = RationalPQ::new(11, 24).unwrap();
        let rep = analyze_orbit(x0, 3, 10).unwrap();
        // 11/24 -> 3/8 -> 1/8 -> 3/8 (transient 1, period 2)
        assert_eq!(rep.transient_k, Some(1));
        assert_eq!(rep.period_q, Some(2));
        assert_eq!(rep.orbit[1], RationalPQ::new(3, 8).unwrap());
        assert_eq!(rep.orbit[2], RationalPQ::new(1, 8).unwrap());
        assert_eq!(rep.orbit[3], RationalPQ::new(3, 8).unwrap());
    }

    #[test]
    fn frobenius_perron_bernoulli_eigenfunctions_are_exact_zero() {
        let x = RationalPQ::new(5, 17).unwrap();
        for base in [2u32, 3u32] {
            for deg in 0..=4 {
                let (_, _, res) = verify_frobenius_perron_bernoulli(base, deg, x).unwrap();
                assert_eq!(res, RationalPQ::ZERO, "failed at base={base}, deg={deg}");
            }
        }
    }

    #[test]
    fn takagi_and_53bit_truncation_behave_as_expected() {
        let half = RationalPQ::new(1, 2).unwrap();
        let t = takagi_partial(half, half, 4).unwrap();
        assert_eq!(t, RationalPQ::new(1, 2).unwrap());

        let rep = analyze_orbit(RationalPQ::new(11, 24).unwrap(), 2, 54).unwrap();
        assert_eq!(*rep.truncated_53.last().unwrap(), 0);
    }
}
