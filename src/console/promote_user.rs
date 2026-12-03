use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::{Role, User};

/// Promote a user to admin...
#[command("user:promote")]
async fn promote_user(
    /// The email address of the user to promote.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = email.to_lowercase();

    let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? else {
        console.error(format!("No user has the email address `{email}`."));

        return Ok(1);
    };

    update!(user { role: Role::Admin }).await?;

    console.success(format!("`{email}` is now an admin."));

    Ok(0)
}
