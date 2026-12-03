use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

#[middleware]
pub async fn ensure_admin_area(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let allowed = auth.user().await?.is_some_and(|user| user.role.can_access_admin());

    laravel::abort_if(!allowed, 403)?;

    Ok(next.run(request).await)
}
