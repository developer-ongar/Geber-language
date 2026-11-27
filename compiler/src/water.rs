//! Configurable water-quality screening. Limits must come from the caller's
//! chosen jurisdiction, method, and units; this module embeds no legal limits.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limit { pub minimum: Option<f64>, pub maximum: Option<f64> }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status { WithinConfiguredLimits, BelowMinimum, AboveMaximum, NoConfiguredLimit }
#[derive(Debug, Clone, PartialEq)]
pub struct Finding { pub parameter: String, pub value: f64, pub status: Status }

pub fn assess(parameter: &str, value: f64, limit: Option<Limit>) -> Result<Finding, String> {
    if parameter.trim().is_empty() { return Err("parameter name cannot be empty".into()); }
    if !value.is_finite() { return Err("water measurement must be finite".into()); }
    if let Some(l) = limit {
        if l.minimum.is_some_and(|x| !x.is_finite()) || l.maximum.is_some_and(|x| !x.is_finite()) { return Err("configured limits must be finite".into()); }
        if let (Some(min), Some(max)) = (l.minimum, l.maximum) { if min > max { return Err("minimum limit cannot exceed maximum limit".into()); } }
        let status = if l.minimum.is_some_and(|x| value < x) { Status::BelowMinimum }
            else if l.maximum.is_some_and(|x| value > x) { Status::AboveMaximum }
            else { Status::WithinConfiguredLimits };
        Ok(Finding { parameter: parameter.to_string(), value, status })
    } else {
        Ok(Finding { parameter: parameter.to_string(), value, status: Status::NoConfiguredLimit })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn screens_against_user_supplied_limits() {
        let limit = Limit { minimum: Some(6.5), maximum: Some(8.5) };
        assert_eq!(assess("pH", 7.2, Some(limit)).unwrap().status, Status::WithinConfiguredLimits);
        assert_eq!(assess("pH", 9.0, Some(limit)).unwrap().status, Status::AboveMaximum);
        assert_eq!(assess("pH", 4.0, Some(limit)).unwrap().status, Status::BelowMinimum);
    }
    #[test] fn missing_limits_are_not_misreported_as_pass() {
        assert_eq!(assess("lead", 0.01, None).unwrap().status, Status::NoConfiguredLimit);
    }
}
