//! Explicit first-order batch kinetics and Arrhenius temperature dependence.
//! These models do not claim to describe arbitrary reaction mechanisms.

const GAS_CONSTANT_J_PER_MOL_K: f64 = 8.314_462_618_153_24;

pub fn arrhenius_rate(pre_exponential_per_s: f64, activation_energy_j_per_mol: f64, temperature_k: f64) -> Result<f64, String> {
    if !pre_exponential_per_s.is_finite() || pre_exponential_per_s <= 0.0 { return Err("pre-exponential factor must be positive and finite".into()); }
    if !activation_energy_j_per_mol.is_finite() || activation_energy_j_per_mol < 0.0 { return Err("activation energy must be non-negative and finite".into()); }
    if !temperature_k.is_finite() || temperature_k <= 0.0 { return Err("temperature must be in kelvin and greater than zero".into()); }
    Ok(pre_exponential_per_s * (-activation_energy_j_per_mol / (GAS_CONSTANT_J_PER_MOL_K * temperature_k)).exp())
}

pub fn first_order_concentration(initial: f64, rate_constant_per_s: f64, time_s: f64) -> Result<f64, String> {
    if !initial.is_finite() || initial < 0.0 { return Err("initial concentration must be non-negative and finite".into()); }
    if !rate_constant_per_s.is_finite() || rate_constant_per_s < 0.0 { return Err("rate constant must be non-negative and finite".into()); }
    if !time_s.is_finite() || time_s < 0.0 { return Err("time must be non-negative and finite".into()); }
    Ok(initial * (-rate_constant_per_s * time_s).exp())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn models_first_order_decay_and_temperature() {
        assert!((first_order_concentration(1.0, 0.5, 2.0).unwrap() - (-1.0f64).exp()).abs() < 1e-12);
        assert!((arrhenius_rate(100.0, 0.0, 298.15).unwrap() - 100.0).abs() < 1e-12);
        assert!(arrhenius_rate(1.0, 1000.0, 0.0).is_err());
    }
}
