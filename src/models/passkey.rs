use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::User;

/// A registered WebAuthn credential. `credential` holds the serialized webauthn-rs `Passkey`
/// (public key and counter); it stays a plain JSON value so listing and deleting rows never
/// depends on it deserializing.
#[model]
pub struct Passkey {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub credential_id: String,
    #[serde(skip)]
    pub credential: serde_json::Value,
    #[default]
    pub sign_count: i64,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Passkey)]
pub struct PasskeyFactory;

impl PasskeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Passkey> {
        let credential = json!({ "placeholder": true });

        create!(Passkey {
            user: User::factory(),
            name: fake.word(),
            credential_id: fake.unique().alphanumeric(22),
            credential,
        })
    }
}
