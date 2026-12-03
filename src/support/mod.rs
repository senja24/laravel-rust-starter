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

/// The text without control, format, bidirectional, line or paragraph separator, filler, variation
/// selector, tag and annotation characters, which can reorder, hide, fake or break up what a reader
/// sees, such as a name in an admin list or a notice email.
pub fn visible_text(raw: &str) -> String {
    raw.chars().filter(|c| !is_hidden(*c)).collect()
}

fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{034F}'
                | '\u{115F}'
                | '\u{1160}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
                | '\u{E0100}'..='\u{E01EF}'
        )
}

/// A person's name as stored: visible characters only, trimmed. `None` when nothing is left, which
/// callers report as a missing name.
pub fn clean_person_name(raw: &str) -> Option<String> {
    let name = visible_text(raw).trim().to_owned();

    (!name.is_empty()).then_some(name)
}
