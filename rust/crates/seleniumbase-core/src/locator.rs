#[derive(Debug, Clone, PartialEq)]
pub enum Locator {
    Css(String),
    XPath(String),
    Id(String),
    LinkText(String),
}

impl Locator {
    pub fn as_selector_str(&self) -> &str {
        match self {
            Locator::Css(s) | Locator::XPath(s) | Locator::Id(s) | Locator::LinkText(s) => s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locator_css_stores_selector() {
        let loc = Locator::Css("#button".to_string());
        assert_eq!(loc.as_selector_str(), "#button");
    }

    #[test]
    fn locator_xpath_stores_selector() {
        let loc = Locator::XPath("//div[@id='main']".to_string());
        assert_eq!(loc.as_selector_str(), "//div[@id='main']");
    }

    #[test]
    fn locator_variants_are_distinct() {
        assert_ne!(
            Locator::Css("a".to_string()),
            Locator::XPath("a".to_string())
        );
    }
}
