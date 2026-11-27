//! Typed solution calculations. Base units: mol, L, g, and g/mol.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmountMol(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeL(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConcentrationMolPerL(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MassG(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MolarMassGPerMol(pub f64);

fn positive(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() && value > 0.0 { Ok(()) } else { Err(format!("{label} must be finite and greater than zero")) }
}

pub fn amount_from_mass(mass: MassG, molar_mass: MolarMassGPerMol) -> Result<AmountMol, String> {
    positive(mass.0, "mass")?; positive(molar_mass.0, "molar mass")?;
    let result = mass.0 / molar_mass.0;
    if !result.is_finite() { return Err("amount calculation overflow".into()); }
    Ok(AmountMol(result))
}

pub fn concentration(amount: AmountMol, volume: VolumeL) -> Result<ConcentrationMolPerL, String> {
    positive(amount.0, "amount")?; positive(volume.0, "volume")?;
    let result = amount.0 / volume.0;
    if !result.is_finite() { return Err("concentration calculation overflow".into()); }
    Ok(ConcentrationMolPerL(result))
}

/// Dilute an aliquot using conservation of solute: C1 * V1 = C2 * V2.
pub fn dilute(source: ConcentrationMolPerL, aliquot: VolumeL, final_volume: VolumeL) -> Result<ConcentrationMolPerL, String> {
    positive(source.0, "source concentration")?; positive(aliquot.0, "aliquot volume")?; positive(final_volume.0, "final volume")?;
    if final_volume.0 < aliquot.0 { return Err("final volume cannot be smaller than the aliquot".into()); }
    let result = source.0 * aliquot.0 / final_volume.0;
    if !result.is_finite() { return Err("dilution calculation overflow".into()); }
    Ok(ConcentrationMolPerL(result))
}

pub fn aliquot_for_target(source: ConcentrationMolPerL, target: ConcentrationMolPerL, final_volume: VolumeL) -> Result<VolumeL, String> {
    positive(source.0, "source concentration")?; positive(target.0, "target concentration")?; positive(final_volume.0, "final volume")?;
    if target.0 > source.0 { return Err("target concentration cannot exceed source concentration for dilution".into()); }
    let result = target.0 * final_volume.0 / source.0;
    if !result.is_finite() { return Err("aliquot calculation overflow".into()); }
    Ok(VolumeL(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn calculates_concentration_and_dilution() {
        assert!((concentration(AmountMol(0.5), VolumeL(2.0)).unwrap().0 - 0.25).abs() < 1e-12);
        assert!((dilute(ConcentrationMolPerL(2.0), VolumeL(0.1), VolumeL(1.0)).unwrap().0 - 0.2).abs() < 1e-12);
        assert!((aliquot_for_target(ConcentrationMolPerL(2.0), ConcentrationMolPerL(0.2), VolumeL(1.0)).unwrap().0 - 0.1).abs() < 1e-12);
    }
    #[test] fn rejects_invalid_solution_inputs() {
        assert!(concentration(AmountMol(1.0), VolumeL(0.0)).is_err());
        assert!(dilute(ConcentrationMolPerL(1.0), VolumeL(2.0), VolumeL(1.0)).is_err());
        assert!(aliquot_for_target(ConcentrationMolPerL(1.0), ConcentrationMolPerL(2.0), VolumeL(1.0)).is_err());
    }
}
