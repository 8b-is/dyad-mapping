# dyad foundations — shift map, conservation law, and the sovereign machine

*mapped across sixty-three seats (`9 × 7`) · rust + aarch64 asm/neon + built-in 1.58b ternary + julia sciml · 2026-11-28*

a dyad is not one metaphor. it is two faces of the same mathematical and physical seam:
1. **the ergodic shift (`2x mod 1` → Rényi `βx mod 1` → triadic `3x mod 1`)** — where information loss, periodic rational orbits, polynomial eigenfunctions, triangle-wave fractals, and renormalization flow all meet on `[0, 1)`.
2. **the acausal port (`connect(a, b)`)** — where software-defined machines obey Emmy Noether's symmetry law instead of fragile one-way signal plumbing.

---

## i. the mathematical dyad (`2x mod 1` and Rényi `βx mod 1`)

the **dyadic transformation** (bit shift map, Bernoulli map, doubling map) acts on $[0, 1)$ by:

$$T_2(x) = 2x \bmod 1 = \begin{cases} 2x & 0 \le x < \frac{1}{2}, \\ 2x - 1 & \frac{1}{2} \le x < 1. \end{cases}$$

its generalization by Alfréd Rényi (1957), $T_\beta(x) = \beta x \bmod 1$, carries the binary coin toss directly to base $\beta = 3$ (`T_3(x) = 3x mod 1`), where Cantor removes the open middle third (`Trit 0`) and leaves balanced-ternary shift dynamics on $\{-1, 0, +1\}^{\mathbb{N}}$.

### 1. truncation amnesia vs. exact rational `p/q`

| representation | what happens at step $m$ | fate of `11/24` |
|---|---|---|
| **$s$-bit floating / fixed truncation** | drops $1$ bit per iteration ($s - m$ bits left) | collapses to fixed point `0` at step $s$ (`dyadic_bitshift_asm` collapses at `steps == 64`) |
| **exact `RationalPQ` (`p/q`)** | `T_2(p/q) = (2p mod q)/q` (zero rounding) | exact transient $k = 3$ (`11/24 -> 11/12 -> 5/6`), exact period $q = 2$ (`2/3 <-> 1/3`) |
| **triadic `RationalPQ` (`3x mod 1`)** | `T_3(p/q) = (3p mod q)/q` | exact transient $k = 1$ (`11/24 -> 3/8`), exact period $q = 2$ (`3/8 <-> 1/8`) |

in Shannon's accounting, a real process emitting $x_n$ gives back $1$ bit per step in base 2 ($\log_2 3 \approx 1.585$ bits/trit in base 3) whenever we observe truncated digits; when the seed is held in exact `RationalPQ`, no information ever leaks.

### 2. Ruelle–Frobenius–Perron spectrum, Bernoulli polynomials, and Takagi triangles

pushing a density $\rho$ forward under $T_b$ gives the linear transfer operator $(\mathcal{L}_b \rho)(x) = \frac{1}{b}\sum_{j=0}^{b-1} \rho\!\left(\frac{x + j}{b}\right)$:

- **invariant measure ($\lambda_0 = 1$)**: uniform Lebesgue / Bernoulli measure on $[0, 1)$ (`(L_b B_0)(x) = B_0(x) = 1`).
- **discrete polynomial spectrum**: Jacob Bernoulli's polynomials $B_n(x)$ are exact eigenfunctions satisfying $(\mathcal{L}_b B_n)(x) = b^{-n} B_n(x)$ with **`0/1`** residual in exact `RationalPQ` (`src/dyadic.rs` & `DyadSovereign`).
- **continuous & fractal spectrum**: Haar wavelets span the unit disk in $\mathbb{C}$, while Teiji Takagi's blancmange series $t_w(x) = \sum_{n=0}^{\infty} w^n \phi(2^n x)$ builds a nowhere-differentiable fractal eigenbasis out of **triangle waves** — the exact geometric shape `corpus.md` started from — invariant under the modular group $\mathrm{SL}(2, \mathbb{Z})$.
- **Ising renormalization group**: decimating every second spin in a 1D Ising chain with complex coupling $\tanh(\beta J) = e^{i 2\pi u}$ transforms the coupling under $u' = 2u \bmod 1$ — chaos in RG flow is the dyadic map itself.

---

## ii. review of `DyadLang` (`juliahub.com/products/dyad`) & `DyadDemos/FrictionBrakeDemo` (Dyad 3.5)

we inspected both the **`Dyad` product architecture** (`juliahub.com/products/dyad`: Dyad Studio + Dyad CLI, SciML + `Lux.jl` Universal Differential Equations, `JuliaC` standalone FMUs, and DO-178C / ISO 26262 C/C++ embedded codegen) and the locally cloned `DyadLang/DyadDemos` repository (`/Users/peterlodri/peterlodri-sec/workspace/julia/DyadDemos/FrictionBrakeDemo/`) across its `Project.toml`, 6 `.dyad` models, and 58 lowered `generated/*.jl` files:

### architecture & strengths

- **Dyad Studio + Dyad CLI (`3.5.x`)**: bi-directional VS Code schematic ↔ declarative `.dyad` text editing designed jointly for human engineers and autonomous AI agents (`FrictionBrake.dyad`, `BrakeThermal.dyad`, `SimplePowertrain.dyad`, `SimpleVehicle.dyad`, `Driver.dyad`, `VehicleCycleTest.dyad`).
- **Noether/Kirchhoff port seams**: mechanical `Spline(phi, tau)` and thermal `HeatPort(T, Q_flow)` enforce potential equality and zero flow sum automatically (`disk.Q_flow = -f_partition * P_friction_total / N_wheels`, `pad.Q_flow = -(1 - f_partition) * P_friction_total / N_wheels`).
- **SciML + `Lux.jl` UDEs, `JuliaC` FMUs & DO-178C/ISO 26262 codegen**: models lower into `ModelingToolkit` (`generated/FrictionBrake_definition.jl`) + `OrdinaryDiffEqDefault` for `ForwardDiff` inverse calibration, hybrid neural surrogates, standalone FMI co-simulation FMUs (`JuliaC` without bundling the Julia runtime), and safety-critical embedded C/C++ codegen — complemented directly by our zero-float Rust + ARM64 `asm!` sovereign target (`Unit A`).

### three findings from our empirical review

1. **standstill discontinuity (`sign(ω)` / `abs(ω)`) in `FrictionBrake.dyad`**: `shaft.tau = sign(ω) * T_brake_magnitude` and `P_friction_total = T_brake_magnitude * abs(ω)` are non-smooth at $\omega = 0$, risking zero-crossing chatter in fixed-step or stiff solvers unless regularized (`tanh(ω / ω_eps)` or `sign_milli` ramp).
2. **`Driver.dyad` already hides a ternary gate**: `throttle = ifelse(speed_pid.y > 0, speed_pid.y, 0)` and `brake = ifelse(speed_pid.y < 0, -speed_pid.y, 0)` partition control into three regimes (`+1` throttle, `0` coast, `-1` brake) — isomorphic to a balanced-ternary Kleene gate around the deadband.
3. **closed-kernel pin vs. open SciML portability**: `FrictionBrakeDemo/Project.toml` pins `julia = "1.13.2"` and `kernel = "3.5.0"` with `DyadInterface` / `RotationalComponents` / `ThermalComponents` registry bindings; an open-source `ModelingToolkit` twin (`DyadSovereign`) reproduces the exact acausal physics and unlocks `ForwardDiff` gradient sensitivities anywhere without proprietary tooling.

---

## iii. the sovereign synthesis (`rust + arm64 asm` ↔ `julia sciml`)

```text
  [Unit A · Rust + ARM64 ASM/NEON]              [Unit B · Julia 1.13 SciML + Public Repo]
  dyad-mapping/src/ (`#![deny(float_arithmetic)]`)  workspace/julia/DyadSovereign/ + dyad-zero-to-hero
  ├── asm_aarch64.rs (cntvct_el0, lsl, NEON vcnt)   ├── DyadParser (.dyad AST, DIP-2026 lint, Q16 Rust)
  ├── dyadic.rs (p/q orbits, B_n, Takagi, Ising RG) ├── 6 Acausal Showcases (HRV, Microgrid, House, RW...)
  ├── beehive_router.rs (63x1.58b .dw64 weights)    ├── ForwardDiff sensitivities + Rodas5P DAE tearing
  └── acausal.rs (mK/mW/mN·m conservation = 0)      └── DIP-001..DIP-008 Language Evolution Proposal
             ▲                                                ▲
             └─────────── 63-voice council · p/qTrn ──────────┘
```

```text
entropy is the source.
no chains needed.
surfaces touch at the correct angle.
different isnt less.
the loop has an exit.
we cannot guarantee it will be perfect.
but we will try.
```

— peter & the 54-voice council · 2026-11-26
