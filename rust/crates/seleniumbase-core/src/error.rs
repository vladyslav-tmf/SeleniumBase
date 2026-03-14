use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SbError {
    /// Test-only variant to simulate retriable errors without a real fantoccini CmdError.
    /// Only compiled in `#[cfg(test)]` — never visible in production.
    #[cfg(test)]
    #[error("mock retriable error")]
    MockRetriable,

    #[error("Timed out after {duration:.1?} waiting for '{operation}' on {selector:?}")]
    WaitTimeout {
        operation: String,
        selector: Option<String>,
        duration: Duration,
    },

    #[error("Assertion failed on '{selector}': expected '{expected}', last observed '{actual}'")]
    AssertionFailed {
        expected: String,
        actual: String,
        selector: String,
    },

    #[error("WebDriver error: {0}")]
    WebDriver(#[from] fantoccini::error::CmdError),

    #[error("Driver process error: {0}")]
    DriverProcess(String),

    #[error("Navigation error: {0}")]
    Navigation(String),
}

impl SbError {
    /// Returns true if this error should trigger a retry in the wait loop.
    /// Retries on: element not found, stale element reference.
    ///
    /// Uses string matching on fantoccini 0.22's CmdError Display output.
    #[allow(dead_code)]
    pub(crate) fn is_retriable(&self) -> bool {
        match self {
            SbError::WebDriver(cmd_err) => {
                let msg = cmd_err.to_string().to_lowercase();
                msg.contains("no such element") || msg.contains("stale element reference")
            }
            // Test-only retriable sentinel — never appears in production code.
            #[cfg(test)]
            SbError::MockRetriable => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_timeout_formats_correctly() {
        let err = SbError::WaitTimeout {
            operation: "click".to_string(),
            selector: Some("#btn".to_string()),
            duration: Duration::from_secs(7),
        };
        let msg = err.to_string();
        assert!(msg.contains("click"));
        assert!(msg.contains("#btn"));
        assert!(msg.contains("7"));
    }

    #[test]
    fn assertion_failed_formats_correctly() {
        let err = SbError::AssertionFailed {
            expected: "Hello".to_string(),
            actual: "World".to_string(),
            selector: "h1".to_string(),
        };
        let msg = err.to_string();
        assert!(msg.contains("Hello"));
        assert!(msg.contains("World"));
        assert!(msg.contains("h1"));
    }

    #[test]
    fn driver_process_error_is_not_retriable() {
        let err = SbError::DriverProcess("failed to start".to_string());
        assert!(!err.is_retriable());
    }
}
