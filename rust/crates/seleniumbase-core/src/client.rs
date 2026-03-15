use crate::error::SbError;
use crate::locator::Locator;
use async_trait::async_trait;

#[async_trait]
pub trait WebDriverClient: Send + Sync {
    async fn navigate(&self, url: &str) -> Result<(), SbError>;
    async fn element_exists(&self, locator: &Locator) -> Result<bool, SbError>;
    async fn click_element(&self, locator: &Locator) -> Result<(), SbError>;
    async fn type_into_element(&self, locator: &Locator, text: &str) -> Result<(), SbError>;
    async fn element_text(&self, locator: &Locator) -> Result<String, SbError>;
    async fn close_session(&self) -> Result<(), SbError>;
}

// --- MockClient for unit tests ---

#[cfg(test)]
pub mod mock {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// Configurable mock for unit testing wait/retry logic.
    /// Each method has its own error queue — no cross-method delegation.
    #[allow(dead_code)]
    pub struct MockClient {
        /// Per-method, per-selector queued errors (FIFO). Empty queue = Ok response.
        pub click_errors: Mutex<HashMap<String, Vec<SbError>>>,
        pub type_errors: Mutex<HashMap<String, Vec<SbError>>>,
        pub text_responses: Mutex<HashMap<String, Vec<String>>>,
        /// Recorded calls for assertions in tests.
        pub click_calls: Mutex<Vec<String>>,
        pub type_calls: Mutex<Vec<(String, String)>>,
        pub navigate_calls: Mutex<Vec<String>>,
    }

    impl Default for MockClient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl MockClient {
        pub fn new() -> Self {
            MockClient {
                click_errors: Mutex::new(HashMap::new()),
                type_errors: Mutex::new(HashMap::new()),
                text_responses: Mutex::new(HashMap::new()),
                click_calls: Mutex::new(Vec::new()),
                type_calls: Mutex::new(Vec::new()),
                navigate_calls: Mutex::new(Vec::new()),
            }
        }

        /// Queue a retriable error for click_element on the given selector.
        /// Uses SbError::MockRetriable (cfg(test) variant) — is_retriable() returns true.
        pub fn queue_click_retriable(&self, selector: &str) {
            self.click_errors
                .lock()
                .unwrap()
                .entry(selector.to_string())
                .or_default()
                .push(SbError::MockRetriable);
        }

        /// Queue a fixed text response for element_text on the given selector.
        pub fn queue_text(&self, selector: &str, text: &str) {
            self.text_responses
                .lock()
                .unwrap()
                .entry(selector.to_string())
                .or_default()
                .push(text.to_string());
        }
    }

    fn dequeue_error(
        map: &Mutex<HashMap<String, Vec<SbError>>>,
        selector: &str,
    ) -> Option<SbError> {
        let mut guard = map.lock().unwrap();
        guard.get_mut(selector)?.drain(..1).next()
    }

    #[async_trait]
    impl WebDriverClient for MockClient {
        async fn navigate(&self, url: &str) -> Result<(), SbError> {
            self.navigate_calls.lock().unwrap().push(url.to_string());
            Ok(())
        }

        async fn element_exists(&self, _locator: &Locator) -> Result<bool, SbError> {
            Ok(true)
        }

        async fn click_element(&self, locator: &Locator) -> Result<(), SbError> {
            let selector = locator.as_selector_str();
            if let Some(err) = dequeue_error(&self.click_errors, selector) {
                return Err(err);
            }
            self.click_calls.lock().unwrap().push(selector.to_string());
            Ok(())
        }

        async fn type_into_element(&self, locator: &Locator, text: &str) -> Result<(), SbError> {
            let selector = locator.as_selector_str();
            if let Some(err) = dequeue_error(&self.type_errors, selector) {
                return Err(err);
            }
            self.type_calls
                .lock()
                .unwrap()
                .push((selector.to_string(), text.to_string()));
            Ok(())
        }

        async fn element_text(&self, locator: &Locator) -> Result<String, SbError> {
            let selector = locator.as_selector_str();
            let mut guard = self.text_responses.lock().unwrap();
            if let Some(queue) = guard.get_mut(selector)
                && let Some(text) = queue.drain(..1).next()
            {
                return Ok(text);
            }
            Ok("mock text".to_string())
        }

        async fn close_session(&self) -> Result<(), SbError> {
            Ok(())
        }
    }
}
