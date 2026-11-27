//! Elemental conservation balancer for neutral formula equations with one
//! independent set of stoichiometric coefficients.

use std::collections::{BTreeMap, BTreeSet};
use crate::chemistry::Formula;

#[derive(Debug, Clone, PartialEq)]
pub struct Reaction { pub reactants: Vec<Formula>, pub products: Vec<Formula> }
#[derive(Debug, Clone, PartialEq)]
pub struct BalancedReaction { pub reaction: Reaction, pub coefficients: Vec<u64> }

impl Reaction {
    pub fn parse(source: &str) -> Result<Self, String> {
        let (left, right) = source.split_once("->").ok_or("reaction must contain '->'")?;
        if right.contains("->") { return Err("reaction must contain exactly one '->'".into()); }
        let reactants = parse_side(left)?; let products = parse_side(right)?;
        Ok(Self { reactants, products })
    }

    pub fn balance(&self) -> Result<BalancedReaction, String> {
        let compounds: Vec<&Formula> = self.reactants.iter().chain(self.products.iter()).collect();
        let mut symbols = BTreeSet::new();
        for formula in &compounds { symbols.extend(formula.atoms.keys().cloned()); }
        if symbols.is_empty() { return Err("reaction contains no atoms".into()); }
        let split = self.reactants.len();
        let mut matrix: Vec<Vec<f64>> = symbols.iter().map(|symbol| compounds.iter().enumerate().map(|(i, f)| {
            let n = f.atoms.get(symbol).copied().unwrap_or(0) as f64;
            if i < split { -n } else { n }
        }).collect()).collect();
        let columns = compounds.len();
        let mut pivot_cols = Vec::new(); let mut pivot_row = 0;
        for col in 0..columns {
            let candidate = (pivot_row..matrix.len()).find(|&r| matrix[r][col].abs() > 1e-10);
            let Some(found) = candidate else { continue };
            matrix.swap(pivot_row, found);
            let divisor = matrix[pivot_row][col];
            for c in col..columns { matrix[pivot_row][c] /= divisor; }
            let pivot = matrix[pivot_row].clone();
            for r in 0..matrix.len() {
                if r == pivot_row { continue; }
                let factor = matrix[r][col];
                for c in col..columns { matrix[r][c] -= factor * pivot[c]; }
            }
            pivot_cols.push(col); pivot_row += 1;
            if pivot_row == matrix.len() { break; }
        }
        let free: Vec<usize> = (0..columns).filter(|c| !pivot_cols.contains(c)).collect();
        if free.len() != 1 { return Err("reaction is underdetermined or has no unique coefficient ratio".into()); }
        let free_col = free[0];
        let mut solution = vec![0.0; columns]; solution[free_col] = 1.0;
        for (row, &col) in pivot_cols.iter().enumerate() { solution[col] = -matrix[row][free_col]; }
        if solution.iter().all(|x| *x < -1e-10) { for x in &mut solution { *x = -*x; } }
        if solution.iter().any(|x| !x.is_finite() || *x <= 1e-10) { return Err("no solution with positive coefficients; check reaction species".into()); }
        let integer = rational_integer_vector(&solution)?;
        verify_balance(&compounds, split, &symbols, &integer)?;
        Ok(BalancedReaction { reaction: self.clone(), coefficients: integer })
    }
}

fn parse_side(text: &str) -> Result<Vec<Formula>, String> {
    let mut result = Vec::new();
    for item in text.split('+') {
        let item = item.trim();
        if item.is_empty() { return Err("reaction has an empty species".into()); }
        let formula_start = item.find(|c: char| c.is_ascii_uppercase()).ok_or("species must start with an element symbol")?;
        let formula = item[formula_start..].trim();
        let prefix = item[..formula_start].trim();
        if !prefix.is_empty() {
            if prefix.parse::<u64>().is_ok() { return Err("do not specify coefficients when asking Geber to balance a reaction".into()); }
            return Err(format!("unexpected text before species formula: {prefix}"));
        }
        result.push(Formula::parse(formula)?);
    }
    if result.is_empty() { return Err("reaction side cannot be empty".into()); }
    Ok(result)
}

fn rational_integer_vector(values: &[f64]) -> Result<Vec<u64>, String> {
    for scale in 1u64..=100_000 {
        let rounded: Vec<f64> = values.iter().map(|v| (v * scale as f64).round()).collect();
        if values.iter().zip(&rounded).all(|(v, r)| (*v * scale as f64 - r).abs() < 1e-7) {
            let ints: Vec<u64> = rounded.iter().map(|v| *v as u64).collect();
            if ints.iter().any(|v| *v == 0) { continue; }
            let divisor = ints.iter().copied().reduce(gcd).unwrap_or(1);
            return Ok(ints.into_iter().map(|v| v / divisor).collect());
        }
    }
    Err("stoichiometric coefficient denominator exceeds implementation limit".into())
}
fn gcd(mut a: u64, mut b: u64) -> u64 { while b != 0 { let r = a % b; a = b; b = r; } a }

fn verify_balance(compounds: &[&Formula], split: usize, symbols: &BTreeSet<String>, coefficients: &[u64]) -> Result<(), String> {
    for symbol in symbols {
        let mut left = 0u128; let mut right = 0u128;
        for (i, formula) in compounds.iter().enumerate() {
            let count = u128::from(formula.atoms.get(symbol).copied().unwrap_or(0));
            let contribution = count * u128::from(coefficients[i]);
            if i < split { left += contribution; } else { right += contribution; }
        }
        if left != right { return Err("numerical solution failed exact atom conservation; coefficients were not emitted".into()); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn balances_common_reactions() {
        assert_eq!(Reaction::parse("H2 + O2 -> H2O").unwrap().balance().unwrap().coefficients, vec![2, 1, 2]);
        assert_eq!(Reaction::parse("Fe + O2 -> Fe2O3").unwrap().balance().unwrap().coefficients, vec![4, 3, 2]);
        assert_eq!(Reaction::parse("Al + HCl -> AlCl3 + H2").unwrap().balance().unwrap().coefficients, vec![2, 6, 2, 3]);
    }
    #[test] fn rejects_invalid_or_underdetermined_reactions() {
        assert!(Reaction::parse("H2 + -> H2O").is_err());
        assert!(Reaction::parse("H2 -> H2 + O2").unwrap().balance().is_err());
        assert!(Reaction::parse("2 H2 + O2 -> H2O").is_err());
    }
}
