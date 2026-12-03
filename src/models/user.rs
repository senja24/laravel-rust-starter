use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Language, Passkey, Post};
use crate::support::visible_text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Editor,
    Writer,
    Member,
}

impl Role {
    pub fn can_access_admin(self) -> bool {
        matches!(self, Role::Admin | Role::Editor | Role::Writer)
    }

    pub fn can_write_posts(self) -> bool {
        matches!(self, Role::Admin | Role::Editor | Role::Writer)
    }

    pub fn can_edit_any_post(self) -> bool {
        matches!(self, Role::Admin | Role::Editor)
    }

    /// Roles that cannot edit any post are limited to the posts they wrote themselves.
    pub fn sees_only_own_posts(self) -> bool {
        !self.can_edit_any_post()
    }

    pub fn can_publish(self) -> bool {
        matches!(self, Role::Admin | Role::Editor)
    }

    pub fn can_manage_taxonomy(self) -> bool {
        matches!(self, Role::Admin | Role::Editor)
    }

    pub fn can_manage_users(self) -> bool {
        matches!(self, Role::Admin)
    }

    pub fn can(self) -> Can {
        Can {
            access_admin: self.can_access_admin(),
            write_posts: self.can_write_posts(),
            edit_any_post: self.can_edit_any_post(),
            publish: self.can_publish(),
            manage_taxonomy: self.can_manage_taxonomy(),
            manage_users: self.can_manage_users(),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Can {
    pub access_admin: bool,
    pub write_posts: bool,
    pub edit_any_post: bool,
    pub publish: bool,
    pub manage_taxonomy: bool,
    pub manage_users: bool,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: Role,
    /// The language the user last picked, used for mail sent to them whoever triggered it.
    #[default]
    pub locale: Language,
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<Encrypted<Vec<String>>>,
    #[serde(skip)]
    pub two_factor_confirmed_at: Option<Timestamp>,
    #[serde(skip)]
    pub two_factor_last_used_step: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,

    #[has_many]
    pub passkeys: HasMany<Passkey>,
}

impl User {
    /// Enabled means confirmed: a pending, unconfirmed secret must never trigger the login challenge.
    pub fn has_two_factor(&self) -> bool {
        self.two_factor_confirmed_at.is_some()
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(visible_text(&user.name))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role.can_manage_users()
    }

    pub fn update(user: &User, target: &User) -> bool {
        user.role.can_manage_users() && user.id != target.id
    }

    pub fn delete(user: &User, target: &User) -> bool {
        user.role.can_manage_users() && user.id != target.id
    }

    /// Admins reset another user's two-factor and passkeys after confirming who they are out of
    /// band; their own go through their security settings.
    pub fn reset_two_factor(user: &User, target: &User) -> bool {
        user.role.can_manage_users() && user.id != target.id
    }
}

#[factory(User)]
pub struct UserFactory;

pub const TWO_FACTOR_TEST_SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

pub const TWO_FACTOR_TEST_RECOVERY_CODES: [&str; 8] = [
    "abcde-12345",
    "fghij-67890",
    "klmno-13579",
    "pqrst-24680",
    "uvwxy-11223",
    "zabcd-44556",
    "efghi-77889",
    "jklmn-99001",
];

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.role(Role::Editor))
    }

    pub fn writer(self) -> Self {
        self.state(|user, _| user.role(Role::Writer))
    }

    pub fn with_two_factor(self) -> Self {
        self.state(|user, _| {
            user.two_factor_secret(TWO_FACTOR_TEST_SECRET)
                .two_factor_recovery_codes(TWO_FACTOR_TEST_RECOVERY_CODES.map(String::from).to_vec())
                .two_factor_confirmed_at(laravel::now())
        })
    }
}
