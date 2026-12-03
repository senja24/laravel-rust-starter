use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

use crate::support::{now_seconds, safe_path};

pub const CONFIRMED_AT: &str = "auth.password_confirmed_at";
pub const INTENDED: &str = "confirm.intended";
pub const PASSWORD_CONFIRM_TTL: i64 = 900;

#[middleware]
pub async fn password_confirmed(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    let confirmed_at = session.get::<i64>(CONFIRMED_AT);

    if confirmed_at.is_some_and(|at| {
        now_seconds()
            .checked_sub(at)
            .is_some_and(|age| (0..=PASSWORD_CONFIRM_TTL).contains(&age))
    }) {
        return Ok(next.run(request).await);
    }

    let accepts_json = request
        .acceptable_types()
        .iter()
        .any(|kind| kind.contains("/json") || kind.contains("+json"));

    if request.header("x-inertia").is_none() && accepts_json {
        return Err(laravel::abort(423));
    }

    if request.method() == Method::GET {
        session.put(INTENDED, request.path());

        return Ok(Redirect::to("/confirm-password").into_response());
    }

    let previous = request
        .header("referer")
        .and_then(|referer| referer.strip_prefix(request.origin().as_str()))
        .and_then(safe_path);

    match previous {
        Some(path) => session.put(INTENDED, path),
        None => session.forget(INTENDED),
    }

    Ok(Redirect::to("/confirm-password").status(303).into_response())
}
