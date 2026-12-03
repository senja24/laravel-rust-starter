use std::fmt;

use laravel::mail::{Mailable, Message};
use laravel::view::{data, view};

use crate::models::Language;

/// The reset link email in the language the user had picked when asking for it. The mail is
/// queued, and the worker has no request cookie, so the language travels inside the mailable.
#[derive(Clone)]
pub struct ResetPasswordLink {
    pub url: String,
    pub language: Language,
}

/// The URL carries the reset token, so a logged mailable must not show it.
impl fmt::Debug for ResetPasswordLink {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResetPasswordLink")
            .field("url", &"[redacted]")
            .field("language", &self.language)
            .finish()
    }
}

impl Mailable for ResetPasswordLink {
    fn build(&self) -> laravel::Result<Message> {
        let minutes = 60;
        let (subject, template) = match self.language {
            Language::En => ("Reset your password", "mail.reset-password-en"),
            Language::Id => ("Atur ulang kata sandi Anda", "mail.reset-password-id"),
        };

        Ok(Message::new()
            .subject(subject)
            .view(view(template, data! { url => self.url, minutes })))
    }
}
