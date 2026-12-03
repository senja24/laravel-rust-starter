use laravel::config::Config;
use laravel::db::{self, col, values};
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use webauthn_rs::prelude::{CreationChallengeResponse, Url, Webauthn, WebauthnBuilder};

use crate::models::Passkey;
use crate::support::{now_seconds, safe_path};

pub const REGISTRATION: &str = "passkey.register";
pub const LOGIN: &str = "passkey.login";
pub const STATE_TTL: i64 = 300;
pub const MAX_PER_USER: u64 = 10;
pub const FAILED: &str = "error.passkey_failed";
pub const EXISTS: &str = "error.passkey_exists";
pub const LIMIT: &str = "error.passkey_limit";
pub const NAME_INVALID: &str = "error.passkey_name";
pub const NAME_MAX: usize = 100;

const BASE64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

// The container shares one `Webauthn` across requests, so it must stay `Send + Sync`.
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Webauthn>();
};

/// The relying party for `APP_URL`: its host is the RP id and its scheme, host and port the only
/// accepted origin, so the browser must use exactly that URL.
pub fn webauthn(config: &Config) -> laravel::Result<Webauthn> {
    let app_url = Url::parse(&config.app.url)?;
    let rp_id = app_url
        .host_str()
        .ok_or_else(|| laravel::Error::msg("APP_URL has no host"))?;
    let origin = Url::parse(&app_url.origin().ascii_serialization())?;

    Ok(WebauthnBuilder::new(rp_id, &origin)?
        .rp_name(&config.app.name)
        .build()?)
}

#[derive(Serialize, Deserialize)]
struct Pending<T> {
    state: T,
    expires_at: i64,
}

pub fn put_state(session: &Session, key: &str, state: impl Serialize) {
    session.put(
        key,
        Pending {
            state,
            expires_at: now_seconds() + STATE_TTL,
        },
    );
}

/// Takes the ceremony state out of the session, so a challenge is answered at most once even
/// when the answer fails...
pub fn pull_state<T: DeserializeOwned>(session: &Session, key: &str) -> Option<T> {
    let pending = session.pull::<Pending<T>>(key);
    session.forget(key);

    pending
        .filter(|pending| pending.expires_at > now_seconds())
        .map(|pending| pending.state)
}

/// The browser only accepts usernameless sign-in with discoverable credentials, which
/// `start_passkey_registration` doesn't request, so the options are patched before sending.
pub fn require_resident_key(options: &CreationChallengeResponse) -> laravel::Result<Value> {
    let mut options = serde_json::to_value(options)?;
    let selection = options
        .pointer_mut("/publicKey/authenticatorSelection")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| laravel::Error::msg("registration options have no authenticatorSelection"))?;

    selection.insert("residentKey".to_owned(), json!("required"));
    selection.insert("requireResidentKey".to_owned(), json!(true));

    Ok(options)
}

/// The user's stable WebAuthn user handle, created on first use. The conditional update keeps
/// two concurrent requests from minting different handles.
pub async fn user_handle(user_id: i64) -> laravel::Result<Uuid> {
    db::table("users")
        .filter(col("id").eq(user_id))
        .filter(col("passkey_user_handle").is_null())
        .update(values! { passkey_user_handle: str::uuid() })
        .await?;

    db::table("users")
        .filter(col("id").eq(user_id))
        .value::<Option<Uuid>>("passkey_user_handle")
        .await?
        .flatten()
        .ok_or_else(|| laravel::Error::msg("the user has no passkey user handle"))
}

pub async fn owner_of_handle(handle: Uuid) -> laravel::Result<Option<i64>> {
    db::table("users")
        .filter(col("passkey_user_handle").eq(handle))
        .value("id")
        .await
}

pub async fn count(user_id: i64) -> laravel::Result<u64> {
    Passkey::query().filter(Passkey::user_id.eq(user_id)).count().await
}

pub async fn credential_ids(user_id: i64) -> laravel::Result<Vec<Vec<u8>>> {
    Ok(Passkey::query()
        .filter(Passkey::user_id.eq(user_id))
        .pluck(Passkey::credential_id)
        .await?
        .iter()
        .filter_map(|id| decode_id(id))
        .collect())
}

/// What the settings page may show: never the credential or its id.
pub async fn list(user_id: i64) -> laravel::Result<Vec<Value>> {
    Ok(Passkey::query()
        .filter(Passkey::user_id.eq(user_id))
        .order_by(Passkey::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|passkey| {
            json!({
                "id": passkey.id,
                "name": passkey.name,
                "created_at": passkey.created_at,
                "last_used_at": passkey.last_used_at,
            })
        })
        .collect())
}

/// The intended page as a same-site path, when the absolute URL `Redirect::intended` would use
/// belongs to this origin...
pub fn intended_path(intended: &str, origin: &str) -> Option<String> {
    intended.strip_prefix(origin).and_then(safe_path).map(str::to_owned)
}

/// Unpadded base64url, the encoding WebAuthn JSON uses for credential ids.
pub fn encode_id(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0u32, |group, (i, byte)| group | u32::from(*byte) << (16 - 8 * i));

        for i in 0..=chunk.len() {
            encoded.push(char::from(BASE64URL[(group >> (18 - 6 * i) & 63) as usize]));
        }
    }

    encoded
}

pub fn decode_id(encoded: &str) -> Option<Vec<u8>> {
    if encoded.len() % 4 == 1 {
        return None;
    }

    let mut bytes = Vec::with_capacity(encoded.len() * 3 / 4);

    for chunk in encoded.as_bytes().chunks(4) {
        let mut group = 0u32;

        for (i, symbol) in chunk.iter().enumerate() {
            let value = BASE64URL.iter().position(|candidate| candidate == symbol)?;
            group |= (value as u32) << (18 - 6 * i);
        }

        for i in 0..chunk.len() - 1 {
            bytes.push((group >> (16 - 8 * i)) as u8);
        }
    }

    Some(bytes)
}
