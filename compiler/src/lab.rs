//! Small statistical summaries for replicate laboratory measurements.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary { pub count: usize, pub mean: f64, pub sample_std_dev: f64, pub standard_error: f64 }

pub fn summarize(values: &[f64]) -> Result<Summary, String> {
    if values.len() < 2 { return Err("at least two replicate measurements are required".into()); }
    if values.iter().any(|v| !v.is_finite()) { return Err("measurements must all be finite numbers".into()); }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    if !mean.is_finite() { return Err("measurement mean overflow".into()); }
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0);
    if !variance.is_finite() { return Err("measurement variance overflow".into()); }
    let sample_std_dev = variance.sqrt();
    Ok(Summary { count: values.len(), mean, sample_std_dev, standard_error: sample_std_dev / n.sqrt() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn summarizes_replicates_with_sample_standard_deviation() {
        let s = summarize(&[1.0, 2.0, 3.0]).unwrap();
        assert_eq!(s.count, 3); assert!((s.mean - 2.0).abs() < 1e-12);
        assert!((s.sample_std_dev - 1.0).abs() < 1e-12);
        assert!((s.standard_error - 1.0 / 3.0f64.sqrt()).abs() < 1e-12);
    }
    #[test] fn rejects_insufficient_or_nonfinite_data() {
        assert!(summarize(&[1.0]).is_err()); assert!(summarize(&[1.0, f64::NAN]).is_err());
    }
}
