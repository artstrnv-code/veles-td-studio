//! Human-readable demo/self-test diagnostics.
//!
//! This module depends only on std so reporting can be tested without Bevy.
use std::fmt::Display;

/// A check passes only when its operation returned `Ok`.
#[derive(Debug, Default)]
pub struct CheckReport {
    passed: usize,
    failed: usize,
}

impl CheckReport {
    pub fn new() -> Self {
        Self::default()
    }

    /// Log the actual operation's result, including its error message.
    /// On failure return a String so the caller can abort a dependent stage.
    pub fn check<T, E: Display>(
        &mut self,
        subsystem: &str,
        description: &str,
        result: Result<T, E>,
    ) -> Result<T, String> {
        match result {
            Ok(value) => {
                self.passed += 1;
                println!("[{subsystem}] {description}: OK");
                Ok(value)
            }
            Err(error) => {
                self.failed += 1;
                eprintln!("[{subsystem}] {description}: FAILED — {error}");
                Err(error.to_string())
            }
        }
    }

    pub fn finish(&self) -> bool {
        println!("\n================================");
        println!(
            "{}",
            if self.failed == 0 && self.passed > 0 {
                "TEST SUCCESS"
            } else {
                "TEST FAILED"
            }
        );
        println!("Passed: {}", self.passed);
        println!("Failed: {}", self.failed);
        println!("================================");
        self.failed == 0 && self.passed > 0
    }
}

/// Verification helper; avoids treating mere absence of a Rust panic as a test.
pub fn verify(condition: bool, reason: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(reason.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_checks_are_counted() {
        let mut report = CheckReport::new();
        assert_eq!(
            report.check("TEST", "success", Ok::<_, String>(3)).unwrap(),
            3
        );
        assert!(report.finish());
    }

    #[test]
    fn failed_checks_are_not_hidden() {
        let mut report = CheckReport::new();
        assert!(
            report
                .check::<(), _>("TEST", "failure", Err("bad input"))
                .is_err()
        );
        assert!(!report.finish());
    }

    #[test]
    fn empty_report_is_not_success() {
        assert!(!CheckReport::new().finish());
    }

    #[test]
    fn verification_checks_real_conditions() {
        assert!(verify(1 + 1 == 2, "math broken").is_ok());
        assert!(verify(false, "invalid result").is_err());
    }
}

mod profile;
pub use profile::{ProfileReport, StageStats, TickStage};
