//! "This wasn't me" links that put an account's previous email address back after a change.
//!
//! A link carries a random 48-character token naming a cache entry that lives 7 days, so the token
//! is the secret and a link works once. While a link is outstanding, its address is held, so
//! whoever changed the email can't register a new account on it and block the restore.
//!
//! Each account keeps an index of its links. `issue` and `revoke_from` read and rewrite it, so
//! callers run them under the user's row lock; the database cache joins that transaction.

use laravel::cache;
use laravel::str;
use laravel::time::ToSpan;
use laravel::url;
use serde::{Deserialize, Serialize};

use crate::http::handlers::email_restores;
use crate::http::handlers::password_reset_links::reset_url;

pub const LIFETIME_DAYS: i64 = 7;
/// While an email change can still be undone, two-factor settings stay as they are: otherwise
/// whoever changed the email could enrol their own authenticator, which a restore doesn't remove.
pub const TWO_FACTOR_BLOCKED: &str = "error.two_factor_restore_pending";

#[derive(Clone, Serialize, Deserialize)]
pub struct EmailRestore {
    pub user_id: i64,
    pub old_email: String,
    /// Milliseconds since the epoch, ordering the links of one account.
    pub issued_at: i64,
}

/// Stores a restore of `old_email` and returns its link. Call it under the user's row lock, in the
/// transaction that changes the email, so a rollback discards the link with the change.
pub async fn issue(user_id: i64, old_email: &str) -> laravel::Result<String> {
    let token = str::random(48);
    let restore = EmailRestore {
        user_id,
        old_email: old_email.to_owned(),
        issued_at: laravel::now().timestamp().as_millisecond(),
    };

    cache::put(&restore_key(&token), &restore, LIFETIME_DAYS.days()).await?;
    cache::put(&hold_key(old_email), user_id, LIFETIME_DAYS.days()).await?;

    let mut tokens = cache::get::<Vec<String>>(&index_key(user_id))
        .await?
        .unwrap_or_default();
    tokens.push(token.clone());
    cache::put(&index_key(user_id), tokens, LIFETIME_DAYS.days()).await?;

    link(&token)
}

/// `APP_URL` and the restore page's path, never the request's host: the client controls the
/// `Host` header, and a link pointing elsewhere would hand the token to whoever runs that host.
fn link(token: &str) -> laravel::Result<String> {
    let route = url::route(email_restores::show, token)?;

    reset_url(&laravel::config().app.url, &route).ok_or_else(|| laravel::Error::msg("the restore route has no path"))
}

/// Whether the account still has a link that can undo an email change.
pub async fn has_outstanding(user_id: i64) -> laravel::Result<bool> {
    for token in cache::get::<Vec<String>>(&index_key(user_id))
        .await?
        .unwrap_or_default()
    {
        if find(&token).await?.is_some() {
            return Ok(true);
        }
    }

    Ok(false)
}

pub async fn find(token: &str) -> laravel::Result<Option<EmailRestore>> {
    cache::get(&restore_key(token)).await
}

/// Takes the restore out of the cache; only the one request whose delete removed it gets it.
pub async fn consume(token: &str) -> laravel::Result<Option<EmailRestore>> {
    let Some(restore) = find(token).await? else {
        return Ok(None);
    };

    Ok(cache::forget(&restore_key(token)).await?.then_some(restore))
}

/// Ends the links issued at or after `restored`, which describe changes the restore undid. Older
/// links stay: a later change can't cancel the link that undoes an earlier one. An address stays
/// held while any remaining link still restores it. Call it under the user's row lock.
pub async fn revoke_from(restored: &EmailRestore) -> laravel::Result<()> {
    let tokens = cache::get::<Vec<String>>(&index_key(restored.user_id))
        .await?
        .unwrap_or_default();
    let mut kept = Vec::new();
    let mut kept_addresses = Vec::new();
    let mut released = vec![restored.old_email.clone()];

    for token in tokens {
        match find(&token).await? {
            Some(restore) if restore.issued_at < restored.issued_at => {
                kept_addresses.push(restore.old_email);
                kept.push(token);
            }
            Some(restore) => {
                cache::forget(&restore_key(&token)).await?;
                released.push(restore.old_email);
            }
            None => {}
        }
    }

    for email in released.iter().filter(|email| !kept_addresses.contains(email)) {
        cache::forget(&hold_key(email)).await?;
    }

    store_index(restored.user_id, kept).await
}

/// Drops used and expired links from the account's index, so it lists only live ones. Call it
/// under the user's row lock, after a link was used without undoing anything.
pub async fn prune(user_id: i64) -> laravel::Result<()> {
    let mut live = Vec::new();

    for token in cache::get::<Vec<String>>(&index_key(user_id))
        .await?
        .unwrap_or_default()
    {
        if find(&token).await?.is_some() {
            live.push(token);
        }
    }

    store_index(user_id, live).await
}

/// After `restore` was used but couldn't be applied: drops it from the index and releases its
/// address, unless another live link still restores that address. Call it under the user's row lock.
pub async fn abandon(restore: &EmailRestore) -> laravel::Result<()> {
    prune(restore.user_id).await?;

    for token in cache::get::<Vec<String>>(&index_key(restore.user_id))
        .await?
        .unwrap_or_default()
    {
        if find(&token)
            .await?
            .is_some_and(|live| live.old_email == restore.old_email)
        {
            return Ok(());
        }
    }

    cache::forget(&hold_key(&restore.old_email)).await?;

    Ok(())
}

async fn store_index(user_id: i64, tokens: Vec<String>) -> laravel::Result<()> {
    if tokens.is_empty() {
        cache::forget(&index_key(user_id)).await?;
    } else {
        cache::put(&index_key(user_id), tokens, LIFETIME_DAYS.days()).await?;
    }

    Ok(())
}

/// Whether an outstanding restore holds `email` for an account other than `user_id`.
pub async fn is_held(email: &str, user_id: Option<i64>) -> laravel::Result<bool> {
    Ok(cache::get::<i64>(&hold_key(email))
        .await?
        .is_some_and(|holder| Some(holder) != user_id))
}

fn restore_key(token: &str) -> String {
    format!("email-restore:{token}")
}

fn hold_key(email: &str) -> String {
    format!("email-restore-hold:{}", email.to_lowercase())
}

fn index_key(user_id: i64) -> String {
    format!("email-restores:{user_id}")
}
