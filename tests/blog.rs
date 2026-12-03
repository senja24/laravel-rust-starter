use app::models::{Category, Language, Post, PostStatus, Tag, User};
use app::seeders;
use app::support::html::sanitize;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;

const REL: &str = r#"rel="noopener noreferrer nofollow""#;

const GIF: &[u8] = &[
    0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00,
    0x21, 0xF9, 0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x2C, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x02,
    0x02, 0x44, 0x01, 0x00, 0x3B,
];

const MALICIOUS_BODY: &str = concat!(
    "<h2>Heading</h2>",
    "<script>alert(1)</script>",
    r#"<p onclick="x()">hi</p>"#,
    "<img src=x onerror=alert(1)>",
    r#"<a href="javascript:alert(1)">js</a>"#,
    r#"<a href="data:text/html;base64,PHNjcmlwdD4=">data</a>"#,
    r#"<iframe src="https://evil.example"></iframe>"#,
    r#"<p style="color:red">styled</p>"#,
    r#"<a href="https://example.com/x">safe</a>"#,
    r#"<a href="mailto:hi@example.com">mail</a>"#,
    "<h3>Sub</h3><h4>Minor</h4>",
    "<ul><li>i</li></ul><ol><li>j</li></ol>",
    "<blockquote>q</blockquote><pre><code>c</code></pre><hr>",
    "<p><strong>b</strong><em>e</em><u>u</u><s>s</s>a<br>b</p>",
);

const MALICIOUS_UPDATE: &str = concat!(
    "<h2>Updated</h2>",
    "<script>document.cookie</script>",
    r#"<p onmouseover="steal()">changed</p>"#,
    r#"<svg onload="alert(2)"></svg>"#,
    r#"<a href="javascript:alert(2)">js2</a>"#,
    r#"<a href="https://example.com/updated" target="_blank" class="x">updated link</a>"#,
);

/// Sends `fields` as `multipart/form-data` without a file, as the post form does when no image is
/// chosen.
fn multipart(request: TestRequest, fields: &[(String, String)]) -> TestRequest {
    const BOUNDARY: &str = "compro-test-boundary";

    let mut body = String::new();
    for (name, value) in fields {
        body.push_str(&format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        ));
    }
    body.push_str(&format!("--{BOUNDARY}--\r\n"));

    request
        .header("content-type", format!("multipart/form-data; boundary={BOUNDARY}"))
        .body(body)
}

fn post_fields(slug: &str, category: &Category, body_html: &str) -> Vec<(String, String)> {
    [
        ("title", "A post title"),
        ("slug", slug),
        ("excerpt", "An excerpt"),
        ("language", "en"),
        ("category_id", &category.id.to_string()),
        ("body_html", body_html),
        ("remove_featured_image", "0"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect()
}

/// The fields the edit form sends: `_method` goes first, before any file.
fn update_fields(slug: &str, category: &Category, body_html: &str) -> Vec<(String, String)> {
    let mut fields = vec![("_method".to_owned(), "put".to_owned())];
    fields.extend(post_fields(slug, category, body_html));
    fields
}

fn set(fields: &mut [(String, String)], name: &str, value: &str) {
    let field = fields
        .iter_mut()
        .find(|(field, _)| field == name)
        .expect("the field should exist");
    field.1 = value.to_owned();
}

async fn find_post(slug: &str) -> laravel::Result<Option<Post>> {
    Post::query().filter(Post::slug.eq(slug)).first().await
}

async fn stored_post(slug: &str) -> laravel::Result<Post> {
    Ok(find_post(slug).await?.expect("the post should have been stored"))
}

fn assert_sanitized(html: &str) {
    for forbidden in [
        "<script",
        "alert(",
        "document.cookie",
        "onclick",
        "onmouseover",
        "onerror",
        "onload",
        "<img",
        "<svg",
        "javascript:",
        "data:",
        "<iframe",
        "evil.example",
        "style=",
        "target=",
        "class=",
    ] {
        assert!(!html.contains(forbidden), "`{forbidden}` survived in {html}");
    }
}

fn assert_initial_body_kept_safe_markup(html: &str) {
    for kept in [
        "<h2>Heading</h2>",
        "<p>hi</p>",
        "<p>styled</p>",
        &format!(r#"<a href="https://example.com/x" {REL}>safe</a>"#),
        &format!(r#"<a href="mailto:hi@example.com" {REL}>mail</a>"#),
        &format!("<a {REL}>js</a>"),
        &format!("<a {REL}>data</a>"),
        "<h3>Sub</h3><h4>Minor</h4>",
        "<ul><li>i</li></ul><ol><li>j</li></ol>",
        "<blockquote>q</blockquote><pre><code>c</code></pre><hr>",
        "<p><strong>b</strong><em>e</em><u>u</u><s>s</s>a<br>b</p>",
    ] {
        assert!(html.contains(kept), "`{kept}` is missing from {html}");
    }
}

#[laravel::test]
async fn post_html_is_sanitized_on_store_update_and_public_display(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let editor = User::factory().editor().create().await?;
    let category = Category::factory().create().await?;

    multipart(
        app.post("/admin/posts").acting_as(&writer),
        &post_fields("xss-post", &category, MALICIOUS_BODY),
    )
    .await
    .assert_redirect_to("/admin/posts")
    .assert_valid(&["body_html"]);

    let post = stored_post("xss-post").await?;
    assert_eq!(post.user_id, writer.id);
    assert_eq!(post.status, PostStatus::Draft);
    assert_sanitized(&post.body_html);
    assert_initial_body_kept_safe_markup(&post.body_html);

    multipart(
        app.post(format!("/admin/posts/{}", post.id)).acting_as(&writer),
        &update_fields("xss-post", &category, MALICIOUS_UPDATE),
    )
    .await
    .assert_redirect_to("/admin/posts")
    .assert_valid(&["body_html"]);

    let post = Post::find_or_fail(post.id).await?;
    assert_sanitized(&post.body_html);
    assert!(post.body_html.contains("<h2>Updated</h2>"), "{}", post.body_html);
    assert!(post.body_html.contains("<p>changed</p>"), "{}", post.body_html);
    assert!(
        post.body_html.contains(&format!("<a {REL}>js2</a>")),
        "{}",
        post.body_html
    );
    assert!(
        post.body_html.contains(&format!(
            r#"<a href="https://example.com/updated" {REL}>updated link</a>"#
        )),
        "{}",
        post.body_html
    );

    app.post(format!("/admin/posts/{}/published", post.id))
        .acting_as(&editor)
        .await
        .assert_redirect();

    let page = app.get("/blog/xss-post").await;
    page.assert_ok();
    let page = page.assert_inertia();
    page.component("Blog/Show")
        .equals("post.body_html", post.body_html.as_str());
    let public_html = page
        .prop("post.body_html")
        .and_then(|html| html.as_str())
        .expect("the post body should be a string");
    assert_sanitized(public_html);

    Ok(())
}

#[laravel::test]
async fn model_updates_outside_requests_are_sanitized(_app: Application) -> laravel::Result<()> {
    let mut post = Post::factory().create().await?;

    update!(post {
        body_html: r#"<p onclick="x()">safe</p><script>alert(1)</script>"#
    })
    .await?;

    assert_eq!(Post::find_or_fail(post.id).await?.body_html, "<p>safe</p>");

    Ok(())
}

#[laravel::test]
async fn factory_created_posts_are_sanitized(_app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() {
        body_html: MALICIOUS_BODY,
    })
    .await?;

    let stored = Post::find_or_fail(post.id).await?;
    assert_sanitized(&stored.body_html);
    assert_initial_body_kept_safe_markup(&stored.body_html);

    Ok(())
}

#[laravel::test]
async fn seeded_posts_are_sanitized_even_with_events_muted(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let posts = Post::query().get().await?;
    assert_eq!(posts.len(), 8);
    for post in &posts {
        assert_sanitized(&post.body_html);
        assert_eq!(post.body_html, sanitize(&post.body_html));
    }

    let welcome = stored_post("welcome-to-our-new-website").await?;
    assert!(
        welcome
            .body_html
            .contains(&format!(r#"<a href="mailto:hello@example.com" {REL}>"#)),
        "the creating hook did not run under the seeder: {}",
        welcome.body_html
    );
    let release = stored_post("release-2-0-faster-dashboards").await?;
    assert!(
        release
            .body_html
            .contains(&format!(r#"<a href="https://example.com/changelog" {REL}>"#)),
        "the creating hook did not run under the seeder: {}",
        release.body_html
    );

    Ok(())
}

#[laravel::test]
async fn svg_images_are_rejected(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&writer)
        .from("/admin/posts/create")
        .attach(
            "featured_image",
            Attachment::from_data(b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(), "x.svg"),
        )
        .form(post_fields("svg-post", &category, "<p>a</p>"))
        .await
        .assert_invalid(&["featured_image"]);

    assert!(find_post("svg-post").await?.is_none());
    let files: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(files.is_empty(), "{files:?}");

    Ok(())
}

#[laravel::test]
async fn gif_images_are_rejected(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&writer)
        .from("/admin/posts/create")
        .attach("featured_image", Attachment::from_data(GIF.to_vec(), "x.gif"))
        .form(post_fields("gif-post", &category, "<p>a</p>"))
        .await
        .assert_invalid(&["featured_image"]);

    assert!(find_post("gif-post").await?.is_none());
    let files: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(files.is_empty(), "{files:?}");

    Ok(())
}

#[laravel::test]
async fn oversize_images_are_rejected(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&writer)
        .from("/admin/posts/create")
        .attach("featured_image", Attachment::fake_image("big.png", 1500, 1500))
        .form(post_fields("big-post", &category, "<p>a</p>"))
        .await
        .assert_invalid(&["featured_image"]);

    assert!(find_post("big-post").await?.is_none());
    let files: Vec<String> = disk.all_files("").try_collect().await?;
    assert!(files.is_empty(), "{files:?}");

    Ok(())
}

#[laravel::test]
async fn an_image_less_save_with_an_empty_excerpt_succeeds(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;

    let mut fields = post_fields("plain-post", &category, "<p>a</p>");
    set(&mut fields, "excerpt", "");
    multipart(app.post("/admin/posts").acting_as(&writer), &fields)
        .await
        .assert_redirect_to("/admin/posts");

    let post = stored_post("plain-post").await?;
    assert_eq!(post.featured_image_path, None);

    let mut fields = update_fields("plain-post", &category, "<p>b</p>");
    set(&mut fields, "excerpt", "");
    multipart(
        app.post(format!("/admin/posts/{}", post.id)).acting_as(&writer),
        &fields,
    )
    .await
    .assert_redirect_to("/admin/posts");

    assert_eq!(Post::find_or_fail(post.id).await?.body_html, "<p>b</p>");

    Ok(())
}

#[laravel::test]
async fn a_valid_png_is_stored_under_a_server_generated_name(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&writer)
        .attach("featured_image", Attachment::fake_image("my-holiday.png", 40, 30))
        .form(post_fields("png-post", &category, "<p>a</p>"))
        .await
        .assert_redirect_to("/admin/posts")
        .assert_valid(&["featured_image"]);

    let path = stored_post("png-post")
        .await?
        .featured_image_path
        .expect("the image path should be stored");
    assert!(path.starts_with("posts/"), "{path}");
    assert!(!path.contains("my-holiday"), "{path}");
    assert_ne!(path, "posts/my-holiday.png");
    disk.assert_exists(&path).await;

    app.get("/admin/posts")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .equals("posts.data.0.featured_image_url", format!("/storage/{path}"));

    Ok(())
}

async fn store_with_image(app: &Application, writer: &User, category: &Category, slug: &str) -> laravel::Result<Post> {
    app.post("/admin/posts")
        .acting_as(writer)
        .attach("featured_image", Attachment::fake_image("first.png", 20, 20))
        .form(post_fields(slug, category, "<p>a</p>"))
        .await
        .assert_redirect_to("/admin/posts");

    stored_post(slug).await
}

#[laravel::test]
async fn replacing_the_image_deletes_the_old_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let post = store_with_image(&app, &writer, &category, "replace-post").await?;
    let old_path = post
        .featured_image_path
        .clone()
        .expect("the first image should be stored");
    disk.assert_exists(&old_path).await;

    app.post(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .attach("featured_image", Attachment::fake_image("second.png", 25, 25))
        .form(update_fields("replace-post", &category, "<p>b</p>"))
        .await
        .assert_redirect_to("/admin/posts")
        .assert_valid(&["featured_image"]);

    let new_path = Post::find_or_fail(post.id)
        .await?
        .featured_image_path
        .expect("the new image should be stored");
    assert_ne!(new_path, old_path);
    disk.assert_exists(&new_path).await;
    disk.assert_missing(&old_path).await;

    Ok(())
}

#[laravel::test]
async fn the_remove_flag_clears_the_path_and_deletes_the_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let post = store_with_image(&app, &writer, &category, "remove-post").await?;
    let path = post.featured_image_path.clone().expect("the image should be stored");

    let mut fields = update_fields("remove-post", &category, "<p>a</p>");
    set(&mut fields, "remove_featured_image", "1");
    multipart(
        app.post(format!("/admin/posts/{}", post.id)).acting_as(&writer),
        &fields,
    )
    .await
    .assert_redirect_to("/admin/posts");

    assert_eq!(Post::find_or_fail(post.id).await?.featured_image_path, None);
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test]
async fn an_update_without_a_file_or_remove_flag_keeps_the_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let post = store_with_image(&app, &writer, &category, "keep-post").await?;
    let path = post.featured_image_path.clone().expect("the image should be stored");

    multipart(
        app.post(format!("/admin/posts/{}", post.id)).acting_as(&writer),
        &update_fields("keep-post", &category, "<p>kept</p>"),
    )
    .await
    .assert_redirect_to("/admin/posts");

    assert_eq!(
        Post::find_or_fail(post.id).await?.featured_image_path,
        Some(path.clone())
    );
    disk.assert_exists(&path).await;

    Ok(())
}

#[laravel::test]
async fn deleting_the_post_deletes_its_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let post = store_with_image(&app, &writer, &category, "delete-post").await?;
    let path = post.featured_image_path.clone().expect("the image should be stored");

    app.delete(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .await
        .assert_redirect_to("/admin/posts");

    app.assert_model_missing(&post).await;
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test]
async fn indexed_tag_ids_in_multipart_attach_tags(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let tags = Tag::factory().count(3).create().await?;

    let mut fields = post_fields("indexed-tags", &category, "<p>a</p>");
    fields.push(("tag_ids[0]".to_owned(), tags[0].id.to_string()));
    fields.push(("tag_ids[1]".to_owned(), tags[1].id.to_string()));

    app.post("/admin/posts")
        .acting_as(&writer)
        .attach("featured_image", Attachment::fake_image("a.png", 10, 10))
        .form(fields)
        .await
        .assert_redirect_to("/admin/posts")
        .assert_valid(&["tag_ids"]);

    let post = stored_post("indexed-tags").await?;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": tags[0].id }))
        .await;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": tags[1].id }))
        .await;
    app.assert_database_missing("post_tag", json!({ "post_id": post.id, "tag_id": tags[2].id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn bracket_tag_ids_in_multipart_attach_tags(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let tags = Tag::factory().count(2).create().await?;

    let mut fields = post_fields("bracket-tags", &category, "<p>a</p>");
    fields.push(("tag_ids[]".to_owned(), tags[0].id.to_string()));
    fields.push(("tag_ids[]".to_owned(), tags[1].id.to_string()));

    app.post("/admin/posts")
        .acting_as(&writer)
        .attach("featured_image", Attachment::fake_image("a.png", 10, 10))
        .form(fields)
        .await
        .assert_redirect_to("/admin/posts")
        .assert_valid(&["tag_ids"]);

    let post = stored_post("bracket-tags").await?;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": tags[0].id }))
        .await;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": tags[1].id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_update_that_omits_tag_ids_detaches_every_tag(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let tags = Tag::factory().count(2).create().await?;
    let post = create!(Post::factory() {
        user: &writer,
        category: &category,
        slug: "untick-tags",
    })
    .await?;
    post.tags().attach(&tags).await?;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": tags[0].id }))
        .await;

    multipart(
        app.post(format!("/admin/posts/{}", post.id)).acting_as(&writer),
        &update_fields("untick-tags", &category, "<p>a</p>"),
    )
    .await
    .assert_redirect_to("/admin/posts");

    app.assert_database_missing("post_tag", json!({ "post_id": post.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_update_with_indexed_tag_ids_syncs_tags(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let tags = Tag::factory().count(3).create().await?;
    let post = create!(Post::factory() {
        user: &writer,
        category: &category,
        slug: "resync-tags",
    })
    .await?;
    post.tags().attach(&tags[..2]).await?;

    let mut fields = update_fields("resync-tags", &category, "<p>a</p>");
    fields.push(("tag_ids[0]".to_owned(), tags[2].id.to_string()));
    multipart(
        app.post(format!("/admin/posts/{}", post.id)).acting_as(&writer),
        &fields,
    )
    .await
    .assert_redirect_to("/admin/posts");

    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": tags[2].id }))
        .await;
    app.assert_database_missing("post_tag", json!({ "post_id": post.id, "tag_id": tags[0].id }))
        .await;
    app.assert_database_missing("post_tag", json!({ "post_id": post.id, "tag_id": tags[1].id }))
        .await;

    Ok(())
}

async fn published_post(author: &User, category: &Category, slug: &str, language: Language) -> laravel::Result<Post> {
    create!(Post::factory() {
        user: author,
        category: category,
        slug: slug,
        language: language,
        status: PostStatus::Published,
        published_at: laravel::now(),
    })
    .await
}

fn slugs(page: &laravel::inertia::AssertablePage) -> Vec<String> {
    page.prop("posts.data")
        .and_then(|posts| posts.as_array())
        .expect("posts.data should be a list")
        .iter()
        .map(|post| post["slug"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[laravel::test]
async fn drafts_are_hidden_from_the_public_blog(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    published_post(&writer, &category, "live-post", Language::Id).await?;
    create!(Post::factory() {
        user: &writer,
        category: &category,
        slug: "draft-post",
    })
    .await?;

    app.get("/blog/draft-post").await.assert_not_found();
    app.get("/blog/no-such-post").await.assert_not_found();
    app.get("/blog/live-post").await.assert_ok();

    let page = app.get("/blog").await.assert_inertia();
    page.component("Blog/Index").has_count("posts.data", 1);
    assert_eq!(slugs(&page), ["live-post"]);

    Ok(())
}

#[laravel::test]
async fn the_public_blog_filters_by_language_category_and_tag(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let news = create!(Category::factory() { name: "News", slug: "news" }).await?;
    let guides = create!(Category::factory() { name: "Guides", slug: "guides" }).await?;
    let rust = create!(Tag::factory() { name: "Rust", slug: "rust" }).await?;

    published_post(&writer, &news, "news-en", Language::En).await?;
    published_post(&writer, &news, "news-id", Language::Id).await?;
    let tagged = published_post(&writer, &guides, "guide-id", Language::Id).await?;
    tagged.tags().attach([&rust]).await?;

    let page = app.get("/blog?language=en").await.assert_inertia();
    page.equals("filters.language", "en");
    assert_eq!(slugs(&page), ["news-en"]);

    let page = app.get("/blog?language=id").await.assert_inertia();
    let mut found = slugs(&page);
    found.sort();
    assert_eq!(found, ["guide-id", "news-id"]);

    let page = app.get("/blog?category=news").await.assert_inertia();
    page.equals("filters.category", "news");
    let mut found = slugs(&page);
    found.sort();
    assert_eq!(found, ["news-en", "news-id"]);

    let page = app.get("/blog?tag=rust").await.assert_inertia();
    page.equals("filters.tag", "rust");
    assert_eq!(slugs(&page), ["guide-id"]);

    let page = app.get("/blog?category=news&language=id").await.assert_inertia();
    assert_eq!(slugs(&page), ["news-id"]);

    Ok(())
}

#[laravel::test]
async fn public_blog_props_never_expose_the_author_account(app: Application) -> laravel::Result<()> {
    let writer = create!(User::factory() {
        name: "Public Author",
        email: "secret-author@example.test",
    })
    .await?;
    let category = Category::factory().create().await?;
    let tag = Tag::factory().create().await?;
    let post = published_post(&writer, &category, "public-post", Language::En).await?;
    post.tags().attach([&tag]).await?;

    let summary_keys = [
        "id",
        "title",
        "slug",
        "excerpt",
        "language",
        "published_at",
        "featured_image_url",
        "category",
        "tags",
    ];

    let index = app.get("/blog").await;
    index.assert_dont_see("secret-author@example.test");
    index
        .assert_inertia()
        .each("posts.data", |item| {
            let item = summary_keys.iter().fold(
                item.missing("user_id").missing("email").missing("role").missing("user"),
                |item, key| item.has(key),
            );
            item.equals("author_name", "Public Author")
        })
        .each("categories", |category| category.missing("posts_count").etc());

    let show = app.get("/blog/public-post").await;
    show.assert_dont_see("secret-author@example.test");
    show.assert_inertia()
        .component("Blog/Show")
        .missing("post.user_id")
        .missing("post.user")
        .missing("post.email")
        .missing("post.role")
        .missing("post.author")
        .scope("post", |item| {
            let item = summary_keys.iter().fold(item, |item, key| item.has(key));
            item.has("body_html")
                .equals("author_name", "Public Author")
                .equals("category", json!({ "name": category.name, "slug": category.slug }))
                .equals("tags", json!([{ "name": tag.name, "slug": tag.slug }]))
                .satisfies("published_at", |at: String| at.ends_with('Z') && at.contains('T'))
        });

    Ok(())
}

#[laravel::test]
async fn blog_page_links_keep_only_the_validated_filters(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    for index in 0..10 {
        published_post(&writer, &category, &format!("paged-{index}"), Language::En).await?;
    }

    let page = app.get("/blog?language=en&junk=1").await.assert_inertia();
    page.has_count("posts.data", 9)
        .satisfies("posts.data.0.published_at", |at: String| at.ends_with('Z'));
    let next = page
        .prop("posts.next_page_url")
        .and_then(|url| url.as_str())
        .expect("a second page should exist")
        .to_owned();
    assert!(next.contains("language=en"), "the language filter was dropped: {next}");
    assert!(!next.contains("junk"), "an unvalidated parameter was kept: {next}");

    Ok(())
}

#[laravel::test]
async fn a_failed_old_image_delete_does_not_fail_the_save_or_delete(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let writer = User::factory().writer().create().await?;
    let category = Category::factory().create().await?;
    let mut post = store_with_image(&app, &writer, &category, "stuck-image").await?;
    // The upload directory can't be removed as a file, so deleting this "old image" fails.
    update!(post {
        featured_image_path: "posts".to_owned()
    })
    .await?;

    app.post(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .attach("featured_image", Attachment::fake_image("second.png", 25, 25))
        .form(update_fields("stuck-image", &category, "<p>b</p>"))
        .await
        .assert_redirect_to("/admin/posts");
    let mut post = Post::find_or_fail(post.id).await?;
    let new_path = post
        .featured_image_path
        .clone()
        .expect("the new image should be stored");
    assert_ne!(new_path, "posts");
    disk.assert_exists(&new_path).await;

    update!(post {
        featured_image_path: "posts".to_owned()
    })
    .await?;
    app.delete(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .await
        .assert_redirect_to("/admin/posts");
    app.assert_model_missing(&post).await;

    Ok(())
}

#[laravel::test]
async fn partial_reloads_of_the_blog_skip_the_filter_options(app: Application) -> laravel::Result<()> {
    Category::factory().create().await?;
    create!(Tag::factory() { name: "Rust", slug: "rust" }).await?;

    let page = app.get("/blog").await.assert_inertia();
    page.has_count("categories", 1).has_count("tags", 1);

    page.reload_only(&["posts", "filters"])
        .await
        .has("posts")
        .has("filters")
        .missing("categories")
        .missing("tags");

    Ok(())
}
