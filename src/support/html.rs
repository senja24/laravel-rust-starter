use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use ammonia::{Builder, UrlRelative};

// Builder::empty() only clears `tags`; every other default (attributes, schemes, relative URLs) is reset here...
static SANITIZER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::empty();
    builder
        .tags(HashSet::from([
            "p",
            "h2",
            "h3",
            "h4",
            "strong",
            "em",
            "u",
            "s",
            "ul",
            "ol",
            "li",
            "blockquote",
            "code",
            "pre",
            "a",
            "hr",
            "br",
        ]))
        .clean_content_tags(HashSet::from(["script", "style"]))
        .tag_attributes(HashMap::from([("a", HashSet::from(["href"]))]))
        .generic_attributes(HashSet::new())
        .url_schemes(HashSet::from(["http", "https", "mailto"]))
        .url_relative(UrlRelative::Deny)
        .link_rel(Some("noopener noreferrer nofollow"));
    builder
});

pub fn sanitize(html: &str) -> String {
    SANITIZER.clean(html).to_string()
}

#[cfg(test)]
mod tests {
    use super::sanitize;

    const REL: &str = r#"rel="noopener noreferrer nofollow""#;

    #[test]
    fn script_is_removed_with_its_content() {
        let clean = sanitize("<p>a</p><script>alert(1)</script>");

        assert!(!clean.contains("<script"));
        assert!(!clean.contains("alert(1)"));
        assert_eq!(clean, "<p>a</p>");
    }

    #[test]
    fn style_is_removed_with_its_content() {
        let clean = sanitize("<style>p{}</style><p>a</p>");

        assert!(!clean.contains("<style"));
        assert!(!clean.contains("p{}"));
        assert_eq!(clean, "<p>a</p>");
    }

    #[test]
    fn event_handlers_are_removed() {
        assert_eq!(sanitize(r#"<p onclick="x()">hi</p>"#), "<p>hi</p>");
    }

    #[test]
    fn images_are_removed() {
        assert_eq!(sanitize("<img src=x onerror=alert(1)>"), "");
    }

    #[test]
    fn javascript_and_data_hrefs_are_removed() {
        let javascript = sanitize(r#"<a href="javascript:alert(1)">x</a>"#);
        let data = sanitize(r#"<a href="data:text/html;base64,PHNjcmlwdD4=">x</a>"#);

        for clean in [javascript, data] {
            assert!(!clean.contains("href"));
            assert!(!clean.contains("javascript:"));
            assert!(!clean.contains("data:"));
            assert!(clean.contains(">x</a>"));
        }
    }

    #[test]
    fn iframes_are_removed() {
        assert_eq!(
            sanitize(r#"<iframe src="https://evil.example"></iframe><p>a</p>"#),
            "<p>a</p>"
        );
    }

    #[test]
    fn style_attributes_are_removed() {
        assert_eq!(sanitize(r#"<p style="color:red">a</p>"#), "<p>a</p>");
    }

    #[test]
    fn https_and_mailto_links_survive_with_rel() {
        assert_eq!(
            sanitize(r#"<a href="https://example.com/x">x</a>"#),
            format!(r#"<a href="https://example.com/x" {REL}>x</a>"#)
        );
        assert_eq!(
            sanitize(r#"<a href="mailto:hi@example.com">mail</a>"#),
            format!(r#"<a href="mailto:hi@example.com" {REL}>mail</a>"#)
        );
    }

    #[test]
    fn relative_hrefs_are_removed() {
        let clean = sanitize(r#"<a href="/x">x</a>"#);

        assert!(!clean.contains("href"));
        assert!(clean.contains(">x</a>"));
    }

    #[test]
    fn default_attributes_do_not_leak_through_empty_builder() {
        let clean = sanitize(concat!(
            r#"<p title="t" lang="en">a</p>"#,
            r#"<a href="https://example.com" hreflang="en">b</a>"#,
            r#"<blockquote cite="https://example.com">c</blockquote>"#,
            r#"<ol start="3"><li>d</li></ol>"#,
        ));

        for attribute in ["title=", "lang=", "hreflang=", "cite=", "start="] {
            assert!(!clean.contains(attribute), "{attribute} leaked into {clean}");
        }
    }

    #[test]
    fn allowed_tags_survive() {
        let html = concat!(
            "<h2>a</h2><h3>b</h3><h4>c</h4>",
            "<p><strong>d</strong><em>e</em><u>f</u><s>g</s><code>h</code><br></p>",
            "<ul><li>i</li></ul><ol><li>j</li></ol>",
            "<blockquote>k</blockquote><pre>l</pre><hr>",
        );

        assert_eq!(sanitize(html), html);
    }
}
