pub mod email_restores;
pub mod html;
pub mod passkeys;
pub mod session_store;
pub mod two_factor;

pub fn now_seconds() -> i64 {
    laravel::now().timestamp().as_second()
}

/// Only same-site relative paths, so a stored path can never redirect to another host. Browsers
/// read `/%2F` and `/%5C` like `//`, and a control character can split a header.
pub fn safe_path(path: &str) -> Option<&str> {
    let rest = path.strip_prefix('/')?;
    let encoded_slash = rest
        .get(..3)
        .is_some_and(|start| start.eq_ignore_ascii_case("%2f") || start.eq_ignore_ascii_case("%5c"));

    (!rest.starts_with('/') && !encoded_slash && !path.contains('\\') && !path.chars().any(char::is_control))
        .then_some(path)
}
