use laravel::context;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::support::session_store::{LAZY, NO_COOKIE};

/// Marks a public read-only route so a guest's session is stored only once it holds something.
#[middleware]
pub async fn lazy_session(request: Request, next: Next) -> Response {
    context::add_hidden(LAZY, true);

    next.run(request).await
}

/// Runs before the session starts. A request that sends no session cookie at all can't have a
/// stored session, so the store skips its lookup; any cookie, valid or not, takes the normal path.
#[middleware]
pub async fn note_session_cookie(request: Request, next: Next) -> Response {
    if request.cookie(&laravel::config().session.cookie).is_none() {
        context::add_hidden(NO_COOKIE, true);
    }

    next.run(request).await
}
