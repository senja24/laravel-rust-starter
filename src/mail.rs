use std::fmt;

use laravel::mail::{self, Address, Mailable, Message};
use laravel::time::Dates;
use laravel::view::{data, view};

use crate::models::Language;

/// The reset link email in the account's stored language. The mail is queued, and the worker has
/// no request, so the language travels inside the mailable.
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

/// A link that acts without a login, such as the restore link, so a logged event never shows it.
#[derive(Clone)]
pub struct SecretUrl(pub String);

impl fmt::Debug for SecretUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("[redacted]")
    }
}

#[derive(Clone, Debug)]
pub enum SecurityEvent {
    PasskeyAdded(String),
    PasskeyRemoved(String),
    /// The passkeys, by name, that the reset removed; empty when the account had none.
    PasswordReset {
        removed_passkeys: Vec<String>,
    },
    PasswordChanged,
    /// Sent to the previous address, with the new one masked.
    EmailChanged {
        masked_email: String,
        restore_url: SecretUrl,
    },
    /// Sent to the address a restore link put back, naming (masked) the address it replaced.
    EmailRestored {
        masked_email: String,
    },
    /// Sent to the address a restore link removed, naming (masked) the address put back.
    EmailRestoredElsewhere {
        masked_email: String,
    },
    TwoFactorEnabled {
        passkeys: u64,
    },
    TwoFactorDisabled,
    RecoveryCodesRegenerated,
    SecondFactorFailures,
}

impl SecurityEvent {
    /// A stable name for logs and templates.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::PasskeyAdded(_) => "passkey_added",
            Self::PasskeyRemoved(_) => "passkey_removed",
            Self::PasswordReset { .. } => "password_reset",
            Self::PasswordChanged => "password_changed",
            Self::EmailChanged { .. } => "email_changed",
            Self::EmailRestored { .. } => "email_restored",
            Self::EmailRestoredElsewhere { .. } => "email_restored_elsewhere",
            Self::TwoFactorEnabled { .. } => "two_factor_enabled",
            Self::TwoFactorDisabled => "two_factor_disabled",
            Self::RecoveryCodesRegenerated => "recovery_codes_regenerated",
            Self::SecondFactorFailures => "second_factor_failures",
        }
    }

    fn subject(&self, language: Language) -> &'static str {
        match (self, language) {
            (Self::PasskeyAdded(_), Language::En) => "A passkey was added to your account",
            (Self::PasskeyRemoved(_), Language::En) => "A passkey was removed from your account",
            (Self::PasswordReset { .. }, Language::En) => "Your password was reset",
            (Self::PasswordChanged, Language::En) => "Your password was changed",
            (Self::EmailChanged { .. }, Language::En) => "The email address of your account was changed",
            (Self::EmailRestored { .. }, Language::En) => "Your email address was restored",
            (Self::EmailRestoredElsewhere { .. }, Language::En) => "This address was removed from an account",
            (Self::TwoFactorEnabled { .. }, Language::En) => "Two-factor authentication was turned on",
            (Self::TwoFactorDisabled, Language::En) => "Two-factor authentication was turned off",
            (Self::RecoveryCodesRegenerated, Language::En) => "New recovery codes were created",
            (Self::SecondFactorFailures, Language::En) => "Several wrong sign-in codes were entered",
            (Self::PasskeyAdded(_), Language::Id) => "Kunci sandi baru ditambahkan ke akun Anda",
            (Self::PasskeyRemoved(_), Language::Id) => "Kunci sandi dihapus dari akun Anda",
            (Self::PasswordReset { .. }, Language::Id) => "Kata sandi Anda diatur ulang",
            (Self::PasswordChanged, Language::Id) => "Kata sandi Anda diubah",
            (Self::EmailChanged { .. }, Language::Id) => "Alamat email akun Anda diubah",
            (Self::EmailRestored { .. }, Language::Id) => "Alamat email Anda dikembalikan",
            (Self::EmailRestoredElsewhere { .. }, Language::Id) => "Alamat ini dilepas dari sebuah akun",
            (Self::TwoFactorEnabled { .. }, Language::Id) => "Autentikasi dua faktor diaktifkan",
            (Self::TwoFactorDisabled, Language::Id) => "Autentikasi dua faktor dinonaktifkan",
            (Self::RecoveryCodesRegenerated, Language::Id) => "Kode pemulihan baru dibuat",
            (Self::SecondFactorFailures, Language::Id) => "Beberapa kode masuk yang salah dimasukkan",
        }
    }
}

/// Tells the owner about a change to how the account signs in, or a sign of an attack on it, so a
/// change made by someone else doesn't go unnoticed. It carries names, a masked address, a time
/// and links only, never a credential.
#[derive(Clone, Debug)]
pub struct SecurityNotice {
    pub event: SecurityEvent,
    pub occurred_at: String,
    pub security_url: String,
    pub language: Language,
}

impl SecurityNotice {
    pub fn new(event: SecurityEvent, language: Language) -> Self {
        Self {
            event,
            occurred_at: laravel::now().format("%Y-%m-%d %H:%M UTC"),
            security_url: format!("{}/settings/security", laravel::config().app.url.trim_end_matches('/')),
            language,
        }
    }
}

impl Mailable for SecurityNotice {
    fn build(&self) -> laravel::Result<Message> {
        let template = match self.language {
            Language::En => "mail.security-notice-en",
            Language::Id => "mail.security-notice-id",
        };
        let (name, names, passkeys, masked_email, restore_url) = match &self.event {
            SecurityEvent::PasskeyAdded(name) | SecurityEvent::PasskeyRemoved(name) => {
                (name.as_str(), &[][..], 0, "", "")
            }
            SecurityEvent::PasswordReset { removed_passkeys } => ("", removed_passkeys.as_slice(), 0, "", ""),
            SecurityEvent::EmailChanged {
                masked_email,
                restore_url,
            } => ("", &[][..], 0, masked_email.as_str(), restore_url.0.as_str()),
            SecurityEvent::EmailRestored { masked_email } | SecurityEvent::EmailRestoredElsewhere { masked_email } => {
                ("", &[][..], 0, masked_email.as_str(), "")
            }
            SecurityEvent::TwoFactorEnabled { passkeys } => ("", &[][..], *passkeys, "", ""),
            _ => ("", &[][..], 0, "", ""),
        };
        let kind = self.event.kind();

        Ok(Message::new().subject(self.event.subject(self.language)).view(view(
            template,
            data! {
                kind,
                name,
                names,
                passkeys,
                masked_email,
                restore_url,
                occurred_at => self.occurred_at,
                url => self.security_url,
            },
        )))
    }
}

/// `jane@example.com` as `j***@example.com`: enough for the owner to recognise, not enough to
/// hand an attacker's address to whoever reads the old inbox.
pub fn mask_email(email: &str) -> String {
    let (local, domain) = email.rsplit_once('@').unwrap_or((email, ""));
    let first: String = local.chars().take(1).collect();

    format!("{first}***@{domain}")
}

/// Queued mail is pushed once the transaction commits, so a failed push comes back as an
/// `AfterCommitError` while the change itself stays saved. The change already happened, so the
/// request carries on and the missing notice is logged for an operator.
pub fn tolerate_unsent_notice<T>(
    result: laravel::Result<T>,
    kind: &'static str,
    user_id: i64,
) -> laravel::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.is::<laravel::db::AfterCommitError>() => {
            tracing::error!(user.id = user_id, event = kind, "Security notice could not be queued");

            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// For account recovery: a notice that fails to render or queue is logged instead of undoing the
/// recovery around it. The savepoint discards only the notice.
pub async fn queue_notice_best_effort(to: Address, notice: SecurityNotice, user_id: i64) {
    let kind = notice.event.kind();
    let queued = laravel::db::transaction(async |_| mail::to(to).queue(notice).await).await;

    if queued.is_err() {
        tracing::error!(user.id = user_id, event = kind, "Security notice could not be queued");
    }
}

/// The language the user picked in the UI, Indonesian unless the locale cookie says English.
pub fn language_of(request: &laravel::prelude::Request) -> Language {
    match request.cookie("locale").as_deref() {
        Some("en") => Language::En,
        _ => Language::Id,
    }
}
