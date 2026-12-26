//! `EmailTemplateContent`.
//!
//! Upstream: async-aws/ses src/ValueObject/EmailTemplateContent.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `EmailTemplateContent`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmailTemplateContent {
    /// `Subject`.
    pub subject: Option<String>,
    /// `Text`.
    pub text: Option<String>,
    /// `Html`.
    pub html: Option<String>,
}

impl EmailTemplateContent {
    /// `getHtml()`.
    #[must_use]
    pub fn get_html(&self) -> Option<&str> {
        self.html.as_deref()
    }

    /// `getSubject()`.
    #[must_use]
    pub fn get_subject(&self) -> Option<&str> {
        self.subject.as_deref()
    }

    /// `getText()`.
    #[must_use]
    pub fn get_text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.subject {
            body.insert(Key::from("Subject"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.text {
            body.insert(Key::from("Text"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.html {
            body.insert(Key::from("Html"), Value::from(value.as_str()));
        }
        body
    }
}
