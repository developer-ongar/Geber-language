use std::collections::BTreeMap;

/// Parsed atom counts for a chemical formula using all 118 element symbols.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Formula {
    pub source: String,
    pub atoms: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IsotopeMass { pub mass_number: u16, pub atomic_mass_u: f64 }

impl Formula {
    pub fn parse(source: &str) -> Result<Self, String> {
        if source.is_empty() { return Err("chemical formula is empty".into()); }
        if !source.is_ascii() { return Err("formula must use ASCII element symbols and digits".into()); }
        let mut parser = FormulaParser { chars: source.chars().collect(), at: 0 };
        let atoms = parser.group(false)?;
        if parser.at != parser.chars.len() { return Err(format!("unexpected character at formula position {}", parser.at + 1)); }
        if atoms.is_empty() { return Err("chemical formula has no atoms".into()); }
        Ok(Self { source: source.to_string(), atoms })
    }

    pub fn molar_mass(&self) -> Result<f64, String> {
        self.atoms.iter().try_fold(0.0, |sum, (symbol, count)| {
            let atomic_weight = element(symbol).and_then(|e| e.weight)
                .ok_or_else(|| format!("CIAAW does not publish a standard atomic weight for {symbol}; select an isotope mass explicitly"))?;
            Ok(sum + atomic_weight * f64::from(*count))
        })
    }

    /// Calculate using one explicitly selected isotope for each element whose
    /// standard atomic weight is not available. Masses are relative isotope
    /// masses in u; their numerical values convert to g/mol at this precision.
    pub fn molar_mass_with_isotopes(&self, isotopes: &BTreeMap<String, IsotopeMass>) -> Result<f64, String> {
        self.atoms.iter().try_fold(0.0, |sum, (symbol, count)| {
            let e = element(symbol).ok_or_else(|| format!("unknown element {symbol}"))?;
            let mass = if let Some(isotope) = isotopes.get(symbol) {
                if isotope.mass_number == 0 || !isotope.atomic_mass_u.is_finite() || isotope.atomic_mass_u <= 0.0 {
                    return Err(format!("invalid isotope mass for {symbol}"));
                }
                isotope.atomic_mass_u
            } else { e.weight.ok_or_else(|| format!("select an isotope for {symbol}"))? };
            Ok(sum + mass * f64::from(*count))
        })
    }
}

struct FormulaParser { chars: Vec<char>, at: usize }

impl FormulaParser {
    fn group(&mut self, nested: bool) -> Result<BTreeMap<String, u32>, String> {
        let mut atoms = BTreeMap::new();
        let mut saw_atom = false;
        while self.at < self.chars.len() {
            match self.chars[self.at] {
                ')' if nested => { self.at += 1; return if saw_atom { Ok(atoms) } else { Err("empty parenthesized group".into()) }; }
                ')' => return Err(format!("unmatched ')' at formula position {}", self.at + 1)),
                '(' => {
                    self.at += 1;
                    let group = self.group(true)?;
                    let multiplier = self.number()?;
                    merge_scaled(&mut atoms, group, multiplier)?;
                    saw_atom = true;
                }
                c if c.is_ascii_uppercase() => {
                    let mut symbol = String::from(c);
                    self.at += 1;
                    if self.at < self.chars.len() && self.chars[self.at].is_ascii_lowercase() {
                        symbol.push(self.chars[self.at]); self.at += 1;
                    }
                    if element(&symbol).is_none() { return Err(format!("unknown element symbol '{symbol}'")); }
                    let count = self.number()?;
                    merge_scaled(&mut atoms, [(symbol, 1)].into(), count)?;
                    saw_atom = true;
                }
                c if c.is_ascii_digit() => return Err(format!("unexpected number at formula position {}", self.at + 1)),
                c => return Err(format!("unexpected character '{c}' in formula")),
            }
        }
        if nested { return Err("unclosed '(' in chemical formula".into()); }
        Ok(atoms)
    }

    fn number(&mut self) -> Result<u32, String> {
        let start = self.at;
        let mut value = 0u32;
        while self.at < self.chars.len() && self.chars[self.at].is_ascii_digit() {
            value = value.checked_mul(10).and_then(|v| v.checked_add(self.chars[self.at].to_digit(10).unwrap()))
                .ok_or_else(|| "subscript is too large".to_string())?;
            self.at += 1;
        }
        if start == self.at { return Ok(1); }
        if value == 0 { return Err("subscripts must be positive".into()); }
        Ok(value)
    }
}

fn merge_scaled(target: &mut BTreeMap<String, u32>, source: BTreeMap<String, u32>, multiplier: u32) -> Result<(), String> {
    for (symbol, count) in source {
        let add = count.checked_mul(multiplier).ok_or_else(|| "atom count overflow".to_string())?;
        let entry = target.entry(symbol).or_insert(0);
        *entry = entry.checked_add(add).ok_or_else(|| "atom count overflow".to_string())?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub struct Element { pub atomic_number: u8, pub symbol: &'static str, pub weight: Option<f64>, pub uncertainty: Option<f64> }

/// CIAAW 2024 abridged standard atomic weights. A dash means no standard
/// atomic weight is defined; isotope-specific calculations must be explicit.
pub fn element(symbol: &str) -> Option<Element> {
    include_str!("../data/elements.csv").lines().skip(1).find_map(|line| {
        let mut cells = line.split(',');
        let z: u8 = cells.next()?.parse().ok()?;
        let sym = cells.next()?;
        let weight: Option<f64> = cells.next()?.parse().ok();
        let uncertainty: Option<f64> = cells.next()?.parse().ok();
        (sym == symbol).then_some(Element { atomic_number: z, symbol: sym, weight, uncertainty })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(actual: f64, expected: f64) { assert!((actual - expected).abs() < 0.002, "{actual} != {expected}"); }

    #[test] fn parses_nested_groups_and_counts() {
        let f = Formula::parse("Al2(SO4)3").unwrap();
        assert_eq!(f.atoms["Al"], 2); assert_eq!(f.atoms["S"], 3); assert_eq!(f.atoms["O"], 12);
    }
    #[test] fn computes_common_molar_masses() {
        close(Formula::parse("H2O").unwrap().molar_mass().unwrap(), 18.015);
        close(Formula::parse("CO2").unwrap().molar_mass().unwrap(), 44.009);
        close(Formula::parse("NaCl").unwrap().molar_mass().unwrap(), 58.44);
        close(Formula::parse("H2SO4").unwrap().molar_mass().unwrap(), 98.072);
        close(Formula::parse("Ca(OH)2").unwrap().molar_mass().unwrap(), 74.092);
        close(Formula::parse("Al2(SO4)3").unwrap().molar_mass().unwrap(), 342.132);
    }
    #[test] fn rejects_malformed_formulas() {
        for formula in ["", "()", "H0", "2H2O", "H(OH", "H2)", "Xx2", "H2 O"] {
            assert!(Formula::parse(formula).is_err(), "accepted {formula}");
        }
    }
    #[test] fn catches_subscript_overflow() {
        assert!(Formula::parse("H999999999999999999999").is_err());
    }
    #[test] fn recognizes_all_118_elements_and_preserves_missing_standard_weights() {
        let symbols: Vec<_> = include_str!("../data/elements.csv").lines().skip(1).collect();
        assert_eq!(symbols.len(), 118);
        let unique: std::collections::BTreeSet<_> = symbols.iter().map(|line| line.split(',').nth(1).unwrap()).collect();
        assert_eq!(unique.len(), 118);
        assert_eq!(element("Og").unwrap().atomic_number, 118);
        assert_eq!(Formula::parse("Og").unwrap().atoms["Og"], 1);
        assert!(Formula::parse("Og").unwrap().molar_mass().is_err());
        assert!(element("H").unwrap().weight.is_some());
    }
    #[test] fn radioactive_elements_require_explicit_isotope_mass() {
        let og = Formula::parse("Og").unwrap();
        let isotopes = [("Og".to_string(), IsotopeMass { mass_number: 294, atomic_mass_u: 294.0 })].into();
        assert!((og.molar_mass_with_isotopes(&isotopes).unwrap() - 294.0).abs() < 1e-12);
    }
    #[test] fn explicit_isotope_can_override_a_standard_weight() {
        let hydrogen = Formula::parse("H2").unwrap();
        let isotope = [("H".to_string(), IsotopeMass { mass_number: 2, atomic_mass_u: 2.014_101_778 })].into();
        assert!((hydrogen.molar_mass_with_isotopes(&isotope).unwrap() - 4.028_203_556).abs() < 1e-9);
    }
}
