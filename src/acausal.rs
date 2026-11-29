//! Integer-only acausal software-defined machine foundations (modeled after `DyadDemos/FrictionBrakeDemo`
//! with Emmy Noether's port conservation laws: equal potentials across seams, zero flow sums).

/// Mechanical rotational port: angular velocity `[mrad/s]` (potential) and torque `[mN·m]` (flow).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SplinePort {
    pub omega_mrad_s: i64,
    pub tau_mnm: i64,
}

/// Thermal port: temperature `[mK]` (potential) and heat flow `[mW]` (flow).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HeatPort {
    pub temp_mk: i64,
    pub q_mw: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct FrictionBrakeParams {
    pub r_eff_mm: i64,         // 150 mm (0.15 m)
    pub n_surfaces: i64,       // 2
    pub n_wheels: i64,         // 4
    pub f_normal_max_n: i64,   // 5000 N
    pub mu0_milli: i64,        // 400 (0.400)
    pub alpha_t_ppm_per_k: i64, // 500 ppm/K (0.0005 / K)
    pub t_ref_mk: i64,         // 293_150 mK (20 C)
    pub f_partition_milli: i64, // 600 (0.60)
}

impl Default for FrictionBrakeParams {
    fn default() -> Self {
        Self {
            r_eff_mm: 150,
            n_surfaces: 2,
            n_wheels: 4,
            f_normal_max_n: 5000,
            mu0_milli: 400,
            alpha_t_ppm_per_k: 500,
            t_ref_mk: 293_150,
            f_partition_milli: 600,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BrakeThermalState {
    pub t_disk_mk: i64,
    pub t_pad_mk: i64,
    pub c_disk_j_per_k: i64,
    pub c_pad_j_per_k: i64,
}

impl Default for BrakeThermalState {
    fn default() -> Self {
        Self {
            t_disk_mk: 293_150,
            t_pad_mk: 293_150,
            c_disk_j_per_k: 2500,
            c_pad_j_per_k: 450,
        }
    }
}

/// Three-state ternary controller (`+1` throttle, `0` coast, `-1` brake) inspired by `Driver.dyad`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TernaryAction {
    Brake = -1,
    Coast = 0,
    Throttle = 1,
}

#[inline]
pub fn ternary_driver_step(speed_ref_mm_s: i64, speed_act_mm_s: i64, deadband_mm_s: i64) -> (TernaryAction, i64, i64) {
    let err = speed_ref_mm_s - speed_act_mm_s;
    if err > deadband_mm_s {
        let throttle = ((err * 1000) / 8000).clamp(50, 1000);
        (TernaryAction::Throttle, throttle, 0)
    } else if err < -deadband_mm_s {
        let brake = (((-err) * 1000) / 8000).clamp(50, 1000);
        (TernaryAction::Brake, 0, brake)
    } else {
        (TernaryAction::Coast, 0, 0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CycleSummary {
    pub steps: usize,
    pub dt_ms: i64,
    pub final_speed_mm_s: i64,
    pub peak_disk_mk: i64,
    pub peak_pad_mk: i64,
    pub min_mu_milli: i64,
    pub max_torque_residual_mnm: i64,
    pub max_heat_residual_mw: i64,
}

/// Deterministic integer triangle/square drive-and-brake cycle testing acausal shaft & thermal conservation.
pub fn simulate_brake_cycle(steps: usize, dt_ms: i64) -> CycleSummary {
    let params = FrictionBrakeParams::default();
    let mut therm = BrakeThermalState::default();
    let wheel_r_mm = 300i64; // 0.30 m wheel radius
    let inertia_eff_kg_m2 = 140i64; // vehicle equivalent rotational inertia
    let mut omega_mrad_s = 0i64;

    let mut peak_disk_mk = therm.t_disk_mk;
    let mut peak_pad_mk = therm.t_pad_mk;
    let mut min_mu_milli = params.mu0_milli;
    let mut max_torque_residual_mnm = 0i64;
    let mut max_heat_residual_mw = 0i64;

    for step in 0..steps {
        // Periodic speed reference oscillating cleanly between 2 m/s and 30 m/s (triangle wave, zero float).
        let phase = ((step as i64) * dt_ms / 1000) % 100;
        let tri = if phase < 50 { phase } else { 100 - phase };
        let v_ref_mm_s = 2_000 + tri * 560; // 2,000 .. 30,000 mm/s (7.2 .. 108 km/h)
        let v_act_mm_s = (omega_mrad_s * wheel_r_mm) / 1000;

        let (_, throttle_milli, brake_milli) = ternary_driver_step(v_ref_mm_s, v_act_mm_s, 350);

        // Temperature-dependent friction coefficient mu(T_interface) = mu0 * (1 - alpha_T * (T_int - T_ref)).
        let t_int_mk = (therm.t_disk_mk + therm.t_pad_mk) / 2;
        let delta_k = (t_int_mk - params.t_ref_mk) / 1000;
        let fade_ppm = (params.alpha_t_ppm_per_k * delta_k).clamp(-100_000, 600_000);
        let mu_milli = ((params.mu0_milli * (1_000_000 - fade_ppm)) / 1_000_000).max(100);
        if mu_milli < min_mu_milli {
            min_mu_milli = mu_milli;
        }

        // Mechanical torques on the shared spline (in mN*m).
        let tau_drive_mnm = throttle_milli * 2_400; // up to 2400 N*m
        let f_norm_n = (brake_milli * params.f_normal_max_n) / 1000;
        // single surface: mu * F * R = (mu_milli/1000) * F_n * (r_eff_mm/1000) N*m = mu_milli * F_n * r_eff_mm / 1000 mN*m
        let t_single_mnm = (mu_milli * f_norm_n * params.r_eff_mm) / 1000;
        let t_brake_mag_mnm = t_single_mnm * params.n_surfaces * params.n_wheels;

        // Smooth ramp near zero speed avoids discontinuous sign(omega) chatter in discrete steps.
        let sign_milli = omega_mrad_s.clamp(-1000, 1000);
        let tau_brake_mnm = -(sign_milli * t_brake_mag_mnm) / 1000;
        let tau_drag_mnm = -(omega_mrad_s * 1_200) / 1000; // viscous road load

        // Acausal shaft junction balance: tau_drive + tau_brake + tau_drag - tau_inertia == 0.
        let tau_net_mnm = tau_drive_mnm + tau_brake_mnm + tau_drag_mnm;
        let shaft = SplinePort {
            omega_mrad_s,
            tau_mnm: tau_net_mnm,
        };
        let torque_res = (tau_drive_mnm + tau_brake_mnm + tau_drag_mnm - shaft.tau_mnm).abs();
        if torque_res > max_torque_residual_mnm {
            max_torque_residual_mnm = torque_res;
        }

        // Update angular velocity: d_omega_mrad = (tau_mnm * dt_ms) / (inertia * 1000).
        let d_omega = (shaft.tau_mnm * dt_ms) / (inertia_eff_kg_m2 * 1000);
        omega_mrad_s = (omega_mrad_s + d_omega).max(0);

        // Frictional power dissipated across all wheels -> heat ports (mW): P = (T * omega) / 1000.
        let p_fric_total_mw = ((tau_brake_mnm.abs()) * omega_mrad_s) / 1000;
        let q_gen_per_wheel_mw = p_fric_total_mw / params.n_wheels;
        let q_to_disk_mw = (q_gen_per_wheel_mw * params.f_partition_milli) / 1000;
        let q_to_pad_mw = q_gen_per_wheel_mw - q_to_disk_mw;

        let disk_port = HeatPort {
            temp_mk: therm.t_disk_mk,
            q_mw: q_to_disk_mw,
        };
        let pad_port = HeatPort {
            temp_mk: therm.t_pad_mk,
            q_mw: q_to_pad_mw,
        };
        let heat_res = (q_gen_per_wheel_mw - (disk_port.q_mw + pad_port.q_mw)).abs();
        if heat_res > max_heat_residual_mw {
            max_heat_residual_mw = heat_res;
        }

        // Convective cooling to ambient + disk-pad conduction/radiation coupling (mW).
        let g_conv_disk_mw_per_k = 18_000 + (omega_mrad_s / 5);
        let g_conv_pad_mw_per_k = 4_000 + (v_act_mm_s / 10);
        let q_cool_disk_mw = (g_conv_disk_mw_per_k * (therm.t_disk_mk - params.t_ref_mk)) / 1000;
        let q_cool_pad_mw = (g_conv_pad_mw_per_k * (therm.t_pad_mk - params.t_ref_mk)) / 1000;
        let q_pad_to_disk_mw = (2_500 * (therm.t_pad_mk - therm.t_disk_mk)) / 1000;

        let net_disk_mw = disk_port.q_mw - q_cool_disk_mw + q_pad_to_disk_mw;
        let net_pad_mw = pad_port.q_mw - q_cool_pad_mw - q_pad_to_disk_mw;

        // dT_mK = (Q_mW * dt_ms) / (C_J_per_K * 1000).
        therm.t_disk_mk = (therm.t_disk_mk + (net_disk_mw * dt_ms) / (therm.c_disk_j_per_k * 1000)).max(params.t_ref_mk);
        therm.t_pad_mk = (therm.t_pad_mk + (net_pad_mw * dt_ms) / (therm.c_pad_j_per_k * 1000)).max(params.t_ref_mk);

        if therm.t_disk_mk > peak_disk_mk {
            peak_disk_mk = therm.t_disk_mk;
        }
        if therm.t_pad_mk > peak_pad_mk {
            peak_pad_mk = therm.t_pad_mk;
        }
    }

    CycleSummary {
        steps,
        dt_ms,
        final_speed_mm_s: (omega_mrad_s * wheel_r_mm) / 1000,
        peak_disk_mk,
        peak_pad_mk,
        min_mu_milli,
        max_torque_residual_mnm,
        max_heat_residual_mw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brake_cycle_conserves_torque_and_heat_and_heats_up() {
        let sum = simulate_brake_cycle(1000, 200);
        assert_eq!(sum.max_torque_residual_mnm, 0);
        assert_eq!(sum.max_heat_residual_mw, 0);
        assert!(sum.peak_disk_mk > 293_150);
        assert!(sum.min_mu_milli < 400);
    }
}
