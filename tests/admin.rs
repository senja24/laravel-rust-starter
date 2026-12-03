use app::models::{Category, Language, Post, PostStatus, Role, Tag, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Actor {
    Admin,
    Editor,
    Writer,
    Member,
    Guest,
}

const ACTORS: [Actor; 5] = [Actor::Admin, Actor::Editor, Actor::Writer, Actor::Member, Actor::Guest];

fn staff(actor: Actor) -> bool {
    matches!(actor, Actor::Admin | Actor::Editor | Actor::Writer)
}

fn editors(actor: Actor) -> bool {
    matches!(actor, Actor::Admin | Actor::Editor)
}

fn admins(actor: Actor) -> bool {
    actor == Actor::Admin
}

async fn user_for(actor: Actor) -> laravel::Result<Option<User>> {
    let user = match actor {
        Actor::Admin => User::factory().admin().create().await?,
        Actor::Editor => User::factory().editor().create().await?,
        Actor::Writer => User::factory().writer().create().await?,
        Actor::Member => User::factory().create().await?,
        Actor::Guest => return Ok(None),
    };

    Ok(Some(user))
}

fn acting(request: TestRequest, user: &Option<User>) -> TestRequest {
    match user {
        Some(user) => request.acting_as(user),
        None => request,
    }
}

/// Checks the denied outcomes and returns whether the actor was let through.
#[track_caller]
fn let_through(response: &TestResponse, actor: Actor, allowed: bool) -> bool {
    if actor == Actor::Guest {
        response.assert_redirect_to("/login");
        false
    } else if !allowed {
        response.assert_forbidden();
        false
    } else {
        true
    }
}

fn slug_for(prefix: &str, actor: Actor) -> String {
    format!("{prefix}-{actor:?}").to_lowercase()
}

fn post_form(post: &Post, title: &str) -> Vec<(String, String)> {
    [
        ("title", title.to_owned()),
        ("slug", post.slug.clone()),
        ("language", "id".to_owned()),
        ("category_id", post.category_id.to_string()),
        ("body_html", "<p>edited</p>".to_owned()),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}

async fn draft_by(author: &User) -> laravel::Result<Post> {
    create!(Post::factory() { user: author }).await
}

async fn published_by(author: &User) -> laravel::Result<Post> {
    Post::factory().published().for_(Post::user, author).create().await
}

/// Runs edit, update and destroy against `post` as `actor` and checks each outcome.
async fn assert_post_editing(
    app: &Application,
    actor: Actor,
    user: &Option<User>,
    post: Post,
    allowed: bool,
) -> laravel::Result<()> {
    let edit = acting(app.get(format!("/admin/posts/{}/edit", post.id)), user).await;
    if let_through(&edit, actor, allowed) {
        edit.assert_ok()
            .assert_inertia()
            .component("Admin/Posts/Edit")
            .equals("post.id", post.id);
    }

    let update = acting(app.put(format!("/admin/posts/{}", post.id)), user)
        .form(post_form(&post, "Edited title"))
        .await;
    let title = Post::find_or_fail(post.id).await?.title;
    if let_through(&update, actor, allowed) {
        update.assert_redirect_to("/admin/posts");
        assert_eq!(title, "Edited title", "{actor:?} should update post {}", post.id);
    } else {
        assert_eq!(title, post.title, "{actor:?} must not update post {}", post.id);
    }

    let destroy = acting(app.delete(format!("/admin/posts/{}", post.id)), user).await;
    if let_through(&destroy, actor, allowed) {
        destroy.assert_redirect_to("/admin/posts");
        app.assert_model_missing(&post).await;
    } else {
        app.assert_model_exists(&post).await;
    }

    Ok(())
}

#[laravel::test]
async fn matrix_open_admin_area(app: Application) -> laravel::Result<()> {
    for actor in ACTORS {
        let user = user_for(actor).await?;
        let response = acting(app.get("/admin"), &user).await;

        if let_through(&response, actor, staff(actor)) {
            response.assert_ok().assert_inertia().component("Admin/Dashboard");
        }
    }

    Ok(())
}

#[laravel::test]
async fn matrix_list_posts(app: Application) -> laravel::Result<()> {
    let other = User::factory().writer().create().await?;
    draft_by(&other).await?;
    published_by(&other).await?;

    for actor in ACTORS {
        let user = user_for(actor).await?;
        if let Some(user) = &user {
            draft_by(user).await?;
        }
        let total = Post::query().count().await? as usize;

        let response = acting(app.get("/admin/posts"), &user).await;
        if !let_through(&response, actor, staff(actor)) {
            continue;
        }

        let page = response.assert_ok().assert_inertia();
        page.component("Admin/Posts/Index");
        if actor == Actor::Writer {
            let id = user.as_ref().map(|user| user.id);
            page.has_count("posts.data", 1)
                .each("posts.data", |post| post.equals("user_id", id).etc());
        } else {
            page.has_count("posts.data", total);
        }
    }

    Ok(())
}

#[laravel::test]
async fn matrix_create_post(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;

    for actor in ACTORS {
        let user = user_for(actor).await?;
        let allowed = staff(actor);

        let create = acting(app.get("/admin/posts/create"), &user).await;
        if let_through(&create, actor, allowed) {
            create
                .assert_ok()
                .assert_inertia()
                .component("Admin/Posts/Create")
                .has("categories")
                .has("tags");
        }

        let slug = slug_for("created", actor);
        let store = acting(app.post("/admin/posts"), &user)
            .form([
                ("title", "New post"),
                ("slug", slug.as_str()),
                ("language", "en"),
                ("category_id", category.id.to_string().as_str()),
                ("body_html", "<p>body</p>"),
                ("status", "published"),
            ])
            .await;
        let stored = Post::query().filter(Post::slug.eq(&slug)).first().await?;

        if let_through(&store, actor, allowed) {
            store.assert_redirect_to("/admin/posts");
            let post = stored.expect("the post should be stored");
            assert_eq!(Some(post.user_id), user.as_ref().map(|user| user.id));
            assert_eq!(post.status, PostStatus::Draft);
            assert_eq!(post.published_at, None);
        } else {
            assert!(stored.is_none(), "{actor:?} must not create posts");
        }
    }

    Ok(())
}

#[laravel::test]
async fn matrix_edit_or_delete_any_post(app: Application) -> laravel::Result<()> {
    let other = User::factory().writer().create().await?;

    for actor in ACTORS {
        let user = user_for(actor).await?;
        let post = draft_by(&other).await?;

        assert_post_editing(&app, actor, &user, post, editors(actor)).await?;
    }

    Ok(())
}

#[laravel::test]
async fn matrix_edit_or_delete_own_draft(app: Application) -> laravel::Result<()> {
    let someone = User::factory().writer().create().await?;

    for actor in ACTORS {
        let user = user_for(actor).await?;
        let post = draft_by(user.as_ref().unwrap_or(&someone)).await?;

        assert_post_editing(&app, actor, &user, post, staff(actor)).await?;
    }

    Ok(())
}

#[laravel::test]
async fn matrix_edit_or_delete_own_published_post(app: Application) -> laravel::Result<()> {
    let someone = User::factory().writer().create().await?;

    for actor in ACTORS {
        let user = user_for(actor).await?;
        let post = published_by(user.as_ref().unwrap_or(&someone)).await?;

        assert_post_editing(&app, actor, &user, post, editors(actor)).await?;
    }

    Ok(())
}

#[laravel::test]
async fn matrix_publish_and_unpublish(app: Application) -> laravel::Result<()> {
    let author = User::factory().writer().create().await?;

    for actor in ACTORS {
        let user = user_for(actor).await?;
        let allowed = editors(actor);
        let draft = draft_by(&author).await?;
        let live = published_by(&author).await?;

        let publish = acting(app.post(format!("/admin/posts/{}/published", draft.id)), &user).await;
        let after = Post::find_or_fail(draft.id).await?;
        if let_through(&publish, actor, allowed) {
            publish.assert_redirect();
            assert_eq!(after.status, PostStatus::Published);
            assert!(after.published_at.is_some());
        } else {
            assert_eq!(after.status, PostStatus::Draft);
            assert_eq!(after.published_at, None);
        }

        let unpublish = acting(app.delete(format!("/admin/posts/{}/published", live.id)), &user).await;
        let after = Post::find_or_fail(live.id).await?;
        if let_through(&unpublish, actor, allowed) {
            unpublish.assert_redirect();
            assert_eq!(after.status, PostStatus::Draft);
            assert_eq!(after.published_at, None);
        } else {
            assert_eq!(after.status, PostStatus::Published);
            assert!(after.published_at.is_some());
        }
    }

    Ok(())
}

async fn assert_taxonomy_crud(app: &Application, base: &str, page: &str) -> laravel::Result<()> {
    for actor in ACTORS {
        let user = user_for(actor).await?;
        let allowed = editors(actor);
        let (edited, deleted) = if base == "categories" {
            let records = Category::factory().count(2).create().await?;
            (records[0].id, records[1].id)
        } else {
            let records = Tag::factory().count(2).create().await?;
            (records[0].id, records[1].id)
        };

        let index = acting(app.get(format!("/admin/{base}")), &user).await;
        if let_through(&index, actor, allowed) {
            index
                .assert_ok()
                .assert_inertia()
                .component(&format!("Admin/{page}/Index"))
                .has(&format!("{base}.data"));
        }

        let slug = slug_for("stored", actor);
        let store = acting(app.post(format!("/admin/{base}")), &user)
            .from(&format!("/admin/{base}"))
            .form([("name", slug.as_str()), ("slug", slug.as_str())])
            .await;
        if let_through(&store, actor, allowed) {
            store.assert_redirect_to(format!("/admin/{base}"));
            app.assert_database_has(base, json!({ "slug": slug })).await;
        } else {
            app.assert_database_missing(base, json!({ "slug": slug })).await;
        }

        acting(app.get(format!("/admin/{base}/{edited}/edit")), &user)
            .await
            .assert_not_found();

        let renamed = slug_for("renamed", actor);
        let update = acting(app.put(format!("/admin/{base}/{edited}")), &user)
            .from(&format!("/admin/{base}"))
            .form([("name", renamed.as_str()), ("slug", renamed.as_str())])
            .await;
        if let_through(&update, actor, allowed) {
            update.assert_redirect_to(format!("/admin/{base}"));
            app.assert_database_has(base, json!({ "id": edited, "slug": renamed }))
                .await;
        } else {
            app.assert_database_missing(base, json!({ "slug": renamed })).await;
        }

        let destroy = acting(app.delete(format!("/admin/{base}/{deleted}")), &user).await;
        if let_through(&destroy, actor, allowed) {
            destroy.assert_redirect_to(format!("/admin/{base}"));
            app.assert_database_missing(base, json!({ "id": deleted })).await;
        } else {
            app.assert_database_has(base, json!({ "id": deleted })).await;
        }
    }

    Ok(())
}

#[laravel::test]
async fn matrix_categories_crud(app: Application) -> laravel::Result<()> {
    assert_taxonomy_crud(&app, "categories", "Categories").await
}

#[laravel::test]
async fn matrix_tags_crud(app: Application) -> laravel::Result<()> {
    assert_taxonomy_crud(&app, "tags", "Tags").await
}

#[laravel::test]
async fn updating_a_category_redirects_back_to_the_index_with_a_toast(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let category = Category::factory().create().await?;
    let taken = create!(Category::factory() { name: "Taken Category", slug: "taken-category" }).await?;

    app.put(format!("/admin/categories/{}", category.id))
        .acting_as(&admin)
        .from("/admin/categories?search=zy&page=2")
        .form([("name", "Renamed Category"), ("slug", "renamed-category")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Categories/Index")
        .flash("toast", "toast.category_saved");
    app.assert_database_has("categories", json!({ "id": category.id, "slug": "renamed-category" }))
        .await;

    app.put(format!("/admin/categories/{}", category.id))
        .acting_as(&admin)
        .from("/admin/categories")
        .form([("name", taken.name.as_str()), ("slug", "renamed-category")])
        .await
        .assert_invalid(&["name"]);
    app.assert_database_has("categories", json!({ "id": category.id, "name": "Renamed Category" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn category_validation_errors_are_translation_keys_in_either_locale(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(Category::factory() { name: "Taken Category", slug: "taken-category" }).await?;

    for locale in ["id", "en"] {
        app.post("/admin/categories")
            .acting_as(&admin)
            .cookie("locale", locale)
            .from("/admin/categories")
            .form([("name", "Taken Category"), ("slug", "fresh-category")])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("locale", locale)
            .equals("errors.name", "validation.unique|attribute=attribute.name");

        app.post("/admin/categories")
            .acting_as(&admin)
            .cookie("locale", locale)
            .from("/admin/categories")
            .form([("name", "Fresh Category")])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("errors.slug", "validation.required|attribute=attribute.slug");
    }

    Ok(())
}

#[laravel::test]
async fn updating_a_tag_redirects_back_to_the_index_with_a_toast(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let tag = Tag::factory().create().await?;
    let taken = create!(Tag::factory() { name: "Taken Tag", slug: "taken-tag" }).await?;

    app.put(format!("/admin/tags/{}", tag.id))
        .acting_as(&admin)
        .from("/admin/tags?search=zy&page=2")
        .form([("name", "Renamed Tag"), ("slug", "renamed-tag")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Tags/Index")
        .flash("toast", "toast.tag_saved");
    app.assert_database_has("tags", json!({ "id": tag.id, "slug": "renamed-tag" }))
        .await;

    app.put(format!("/admin/tags/{}", tag.id))
        .acting_as(&admin)
        .from("/admin/tags")
        .form([("name", taken.name.as_str()), ("slug", "renamed-tag")])
        .await
        .assert_invalid(&["name"]);
    app.assert_database_has("tags", json!({ "id": tag.id, "name": "Renamed Tag" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn matrix_users_list_role_and_delete(app: Application) -> laravel::Result<()> {
    for actor in ACTORS {
        let user = user_for(actor).await?;
        let allowed = admins(actor);
        let target = User::factory().create().await?;
        let doomed = User::factory().create().await?;

        let index = acting(app.get("/admin/users"), &user).await;
        if let_through(&index, actor, allowed) {
            index
                .assert_ok()
                .assert_inertia()
                .component("Admin/Users/Index")
                .has("users.data")
                .has("filters");
        }

        let edit = acting(app.get(format!("/admin/users/{}/edit", target.id)), &user).await;
        if let_through(&edit, actor, allowed) {
            edit.assert_ok()
                .assert_inertia()
                .component("Admin/Users/Edit")
                .equals("user.id", target.id)
                .equals("roles", json!(["admin", "editor", "writer", "member"]));
        }

        let update = acting(app.put(format!("/admin/users/{}", target.id)), &user)
            .form([("role", "writer")])
            .await;
        let role = User::find_or_fail(target.id).await?.role;
        if let_through(&update, actor, allowed) {
            update.assert_redirect_to("/admin/users");
            assert_eq!(role, Role::Writer);
        } else {
            assert_eq!(role, Role::Member);
        }

        let destroy = acting(app.delete(format!("/admin/users/{}", doomed.id)), &user).await;
        if let_through(&destroy, actor, allowed) {
            destroy.assert_redirect_to("/admin/users");
            app.assert_model_missing(&doomed).await;
        } else {
            app.assert_model_exists(&doomed).await;
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_writer_cannot_edit_another_writers_draft(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let other = User::factory().writer().create().await?;
    let post = draft_by(&other).await?;

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();
    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .form(post_form(&post, "Hijacked"))
        .await
        .assert_forbidden();
    app.delete(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();

    assert_eq!(Post::find_or_fail(post.id).await?.title, post.title);

    Ok(())
}

#[laravel::test]
async fn a_writer_cannot_edit_their_own_published_post(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let post = published_by(&writer).await?;

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();
    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .form(post_form(&post, "Changed after publish"))
        .await
        .assert_forbidden();
    app.delete(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();

    let stored = Post::find_or_fail(post.id).await?;
    assert_eq!(stored.title, post.title);
    assert_eq!(stored.status, PostStatus::Published);

    Ok(())
}

#[laravel::test]
async fn after_an_editor_unpublishes_the_writer_can_edit_again(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let editor = User::factory().editor().create().await?;
    let post = published_by(&writer).await?;

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&writer)
        .await
        .assert_forbidden();

    app.delete(format!("/admin/posts/{}/published", post.id))
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.post_unpublished");

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&writer)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("post.status", "draft")
        .equals("post.can.update", true)
        .equals("post.can.publish", false);

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&writer)
        .form(post_form(&post, "Revised draft"))
        .await
        .assert_redirect_to("/admin/posts");

    assert_eq!(Post::find_or_fail(post.id).await?.title, "Revised draft");

    Ok(())
}

#[laravel::test]
async fn a_writer_index_lists_only_their_own_posts(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let other = User::factory().writer().create().await?;
    draft_by(&writer).await?;
    published_by(&writer).await?;
    for _ in 0..3 {
        draft_by(&other).await?;
    }

    app.get("/admin/posts")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .has_count("posts.data", 2)
        .each("posts.data", |post| post.equals("user_id", writer.id).etc());

    let editor = User::factory().editor().create().await?;
    app.get("/admin/posts")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 5);

    Ok(())
}

#[laravel::test]
async fn an_admin_changes_a_role_but_an_editor_cannot(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let editor = User::factory().editor().create().await?;
    let target = User::factory().create().await?;

    app.put(format!("/admin/users/{}", target.id))
        .acting_as(&editor)
        .form([("role", "admin")])
        .await
        .assert_forbidden();
    assert_eq!(User::find_or_fail(target.id).await?.role, Role::Member);

    app.put(format!("/admin/users/{}", target.id))
        .acting_as(&admin)
        .from(&format!("/admin/users/{}/edit", target.id))
        .form([("role", "editor")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Users/Index")
        .flash("toast", "toast.user_updated");
    assert_eq!(User::find_or_fail(target.id).await?.role, Role::Editor);

    app.put(format!("/admin/users/{}", target.id))
        .acting_as(&admin)
        .from(&format!("/admin/users/{}/edit", target.id))
        .form([("role", "owner")])
        .await
        .assert_invalid(&["role"]);
    assert_eq!(User::find_or_fail(target.id).await?.role, Role::Editor);

    app.put(format!("/admin/users/{}", target.id))
        .acting_as(&admin)
        .json(json!({ "role": "writer" }))
        .await
        .assert_redirect_to("/admin/users");
    assert_eq!(User::find_or_fail(target.id).await?.role, Role::Writer);

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_change_or_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory().admin().create().await?;

    app.get(format!("/admin/users/{}/edit", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.put(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .form([("role", "member")])
        .await
        .assert_forbidden();
    app.delete(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    assert_eq!(User::find_or_fail(admin.id).await?.role, Role::Admin);
    app.assert_model_exists(&admin).await;

    Ok(())
}

// The policy forbids self-edits, so two real admins always count two. The guard is reached when
// the acting admin was demoted after their request authenticated (the race the guard exists for):
// `acting_as` presets that stale in-memory admin, while the database holds a single admin.
#[laravel::test]
async fn the_last_admin_cannot_be_demoted_or_deleted(app: Application) -> laravel::Result<()> {
    let last = User::factory().admin().create().await?;
    let stale = User::factory().admin().create().await?;
    let mut demoted = User::find_or_fail(stale.id).await?;
    update!(demoted { role: Role::Editor }).await?;
    assert_eq!(User::query().filter(User::role.eq(Role::Admin)).count().await?, 1);

    app.put(format!("/admin/users/{}", last.id))
        .acting_as(&stale)
        .from(&format!("/admin/users/{}/edit", last.id))
        .form([("role", "member")])
        .await
        .assert_redirect_back_with_errors(&["role"])
        .assert_invalid_messages(&[("role", "error.last_admin")]);
    assert_eq!(User::find_or_fail(last.id).await?.role, Role::Admin);

    app.delete(format!("/admin/users/{}", last.id))
        .acting_as(&stale)
        .from("/admin/users")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.last_admin");
    app.assert_model_exists(&last).await;

    Ok(())
}

#[laravel::test]
async fn one_of_two_admins_can_demote_or_delete_the_other(app: Application) -> laravel::Result<()> {
    let first = User::factory().admin().create().await?;
    let second = User::factory().admin().create().await?;
    let third = User::factory().admin().create().await?;

    app.put(format!("/admin/users/{}", second.id))
        .acting_as(&first)
        .form([("role", "editor")])
        .await
        .assert_redirect_to("/admin/users");
    assert_eq!(User::find_or_fail(second.id).await?.role, Role::Editor);

    app.delete(format!("/admin/users/{}", third.id))
        .acting_as(&first)
        .await
        .assert_redirect_to("/admin/users");
    app.assert_model_missing(&third).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_with_posts_is_blocked(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let author = User::factory().writer().create().await?;
    let idle = User::factory().writer().create().await?;
    draft_by(&author).await?;

    app.delete(format!("/admin/users/{}", author.id))
        .acting_as(&admin)
        .from("/admin/users")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Users/Index")
        .flash("toast", "toast.user_has_posts");
    app.assert_model_exists(&author).await;

    app.delete(format!("/admin/users/{}", idle.id))
        .acting_as(&admin)
        .from("/admin/users")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.user_deleted");
    app.assert_model_missing(&idle).await;

    Ok(())
}

#[laravel::test]
async fn users_can_be_searched_by_name_or_email_ignoring_case(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() {
        name: "Root Person",
        email: "root@example.test",
        role: Role::Admin,
    })
    .await?;
    let by_name = create!(User::factory() { name: "Zyxwvut Quokka", email: "first@example.test" }).await?;
    let by_email = create!(User::factory() { name: "Plain Name", email: "qwrtzplk@example.test" }).await?;

    app.get("/admin/users?search=zyXWvut")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("filters.search", "zyXWvut")
        .has_count("users.data", 1)
        .equals("users.data.0.id", by_name.id)
        .equals("users.data.0.posts_count", 0);

    app.get("/admin/users?search=QWRTZPLK")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.id", by_email.id)
        .equals("users.data.0.email", "qwrtzplk@example.test");

    app.get("/admin/users?search=100%25")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 0);

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 3)
        .each("users.data", |user| {
            user.missing("password").missing("remember_token").etc()
        });

    Ok(())
}

#[laravel::test]
async fn deleting_a_category_with_posts_is_blocked(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let used = Category::factory().create().await?;
    let unused = Category::factory().create().await?;
    Post::factory().for_(Post::category, &used).create().await?;

    app.delete(format!("/admin/categories/{}", used.id))
        .acting_as(&editor)
        .from("/admin/categories")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Categories/Index")
        .flash("toast", "toast.category_in_use");
    app.assert_model_exists(&used).await;

    app.delete(format!("/admin/categories/{}", unused.id))
        .acting_as(&editor)
        .from("/admin/categories")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.category_deleted");
    app.assert_model_missing(&unused).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_tag_removes_its_pivot_rows(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let doomed = Tag::factory().create().await?;
    let kept = Tag::factory().create().await?;
    let post = Post::factory().create().await?;
    post.tags().attach([&doomed, &kept]).await?;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": doomed.id }))
        .await;

    app.delete(format!("/admin/tags/{}", doomed.id))
        .acting_as(&editor)
        .from("/admin/tags")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.tag_deleted");

    app.assert_model_missing(&doomed).await;
    app.assert_database_missing("post_tag", json!({ "tag_id": doomed.id }))
        .await;
    app.assert_database_has("post_tag", json!({ "post_id": post.id, "tag_id": kept.id }))
        .await;
    app.assert_model_exists(&post).await;

    Ok(())
}

#[laravel::test]
async fn post_slugs_are_unique_but_a_post_keeps_its_own(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let category = Category::factory().create().await?;
    let taken = create!(Post::factory() { slug: "taken-slug" }).await?;
    let mine = create!(Post::factory() { slug: "my-slug", category: &category }).await?;

    app.post("/admin/posts")
        .acting_as(&editor)
        .from("/admin/posts/create")
        .form([
            ("title", "Duplicate"),
            ("slug", "taken-slug"),
            ("language", "en"),
            ("category_id", category.id.to_string().as_str()),
            ("body_html", "<p>x</p>"),
        ])
        .await
        .assert_redirect_back_with_errors(&["slug"]);
    app.assert_database_count("posts", 2).await;

    app.put(format!("/admin/posts/{}", mine.id))
        .acting_as(&editor)
        .form(post_form(&mine, "Same slug, new title"))
        .await
        .assert_redirect_to("/admin/posts")
        .assert_valid(&["slug"]);
    let stored = Post::find_or_fail(mine.id).await?;
    assert_eq!(stored.slug, "my-slug");
    assert_eq!(stored.title, "Same slug, new title");

    let mut steal = post_form(&mine, "Steal");
    steal[1].1 = taken.slug.clone();
    app.put(format!("/admin/posts/{}", mine.id))
        .acting_as(&editor)
        .from(&format!("/admin/posts/{}/edit", mine.id))
        .form(steal)
        .await
        .assert_redirect_back_with_errors(&["slug"]);
    assert_eq!(Post::find_or_fail(mine.id).await?.slug, "my-slug");

    Ok(())
}

#[laravel::test]
async fn admin_props_serialize_timestamps_as_utc_rfc3339(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    Category::factory().create().await?;

    app.get("/admin/categories")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("categories.data", 1)
        .equals("categories.data.0.posts_count", 0)
        .satisfies("categories.data.0.created_at", |at: String| {
            at.ends_with('Z') && at.as_bytes().get(10) == Some(&b'T')
        });

    Ok(())
}

#[laravel::test]
async fn duplicate_tag_ids_are_invalid_instead_of_failing(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let category = Category::factory().create().await?;
    let tag = Tag::factory().create().await?;
    let tag_id = tag.id.to_string();

    app.post("/admin/posts")
        .acting_as(&editor)
        .from("/admin/posts/create")
        .form([
            ("title", "Twice tagged"),
            ("slug", "twice-tagged"),
            ("language", "en"),
            ("category_id", category.id.to_string().as_str()),
            ("body_html", "<p>x</p>"),
            ("tag_ids[0]", tag_id.as_str()),
            ("tag_ids[1]", tag_id.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["tag_ids"]);
    app.assert_database_missing("posts", json!({ "slug": "twice-tagged" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn post_type_and_list_errors_are_translation_keys(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.post("/admin/posts")
        .acting_as(&editor)
        .from("/admin/posts/create")
        .form([
            ("slug", "typed-errors"),
            ("language", "fr"),
            ("category_id", "abc"),
            ("excerpt[0]", "x"),
            ("remove_featured_image", "maybe"),
            ("body_html", "<p>x</p>"),
            ("tag_ids[0]", "999999"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.title", "validation.required|attribute=attribute.title")
        .equals("errors.excerpt", "validation.invalid|attribute=attribute.excerpt")
        .equals(
            "errors.remove_featured_image",
            "validation.invalid|attribute=attribute.remove_featured_image",
        )
        .equals("errors.language", "validation.invalid|attribute=attribute.language")
        .equals(
            "errors.category_id",
            "validation.invalid|attribute=attribute.category_id",
        )
        .satisfies("errors", |errors: serde_json::Value| {
            errors["tag_ids.0"] == "validation.exists|attribute=attribute.tag"
        });

    Ok(())
}

#[laravel::test]
async fn publishing_an_already_published_post_keeps_its_published_at(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let writer = User::factory().writer().create().await?;
    let post = draft_by(&writer).await?;

    app.post(format!("/admin/posts/{}/published", post.id))
        .acting_as(&editor)
        .await
        .assert_redirect();
    let first = Post::find_or_fail(post.id).await?;
    assert_eq!(first.status, PostStatus::Published);
    assert!(first.published_at.is_some());

    app.travel(2.minutes());

    app.post(format!("/admin/posts/{}/published", post.id))
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(post.id).await?.published_at, first.published_at);

    Ok(())
}

#[laravel::test]
async fn the_admin_posts_index_omits_the_body_but_edit_includes_it(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = draft_by(&editor).await?;

    app.get("/admin/posts")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .missing("posts.data.0.body_html");

    app.get(format!("/admin/posts/{}/edit", post.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("post.body_html", post.body_html.as_str());

    Ok(())
}

#[laravel::test]
async fn the_dashboard_counts_everything_for_an_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let writer = User::factory().writer().create().await?;
    draft_by(&writer).await?;
    published_by(&writer).await?;
    published_by(&admin).await?;
    Tag::factory().create().await?;

    let categories = Category::query().count().await?;
    let users = User::query().count().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("stats.posts", 3)
        .equals("stats.published", 2)
        .equals("stats.drafts", 1)
        .equals("stats.categories", categories)
        .equals("stats.tags", 1)
        .equals("stats.users", users)
        .has_count("recent_posts", 3)
        .each("recent_posts", |post| post.has("can").missing("body_html").etc());

    Ok(())
}

#[laravel::test]
async fn the_dashboard_only_counts_a_writers_own_posts(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let other = User::factory().writer().create().await?;
    draft_by(&writer).await?;
    published_by(&writer).await?;
    for _ in 0..3 {
        draft_by(&other).await?;
    }

    app.get("/admin")
        .acting_as(&writer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("stats.posts", 2)
        .equals("stats.published", 1)
        .equals("stats.drafts", 1)
        .missing("stats.categories")
        .missing("stats.tags")
        .missing("stats.users")
        .has_count("recent_posts", 2)
        .each("recent_posts", |post| post.equals("user_id", writer.id).etc());

    Ok(())
}

#[laravel::test]
async fn an_editor_dashboard_has_taxonomy_counts_but_no_user_count(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has("stats.categories")
        .has("stats.tags")
        .missing("stats.users");

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_open_the_dashboard(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/admin").acting_as(&member).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_dashboard_lists_only_the_five_latest_posts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    for _ in 0..7 {
        draft_by(&editor).await?;
    }

    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("stats.posts", 7)
        .has_count("recent_posts", 5);

    Ok(())
}

#[laravel::test]
async fn posts_can_be_filtered_by_title_status_and_language(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let category = Category::factory().create().await?;
    let alpha =
        create!(Post::factory() { user: &editor, category: &category, title: "Zyxwvut alpha", language: Language::En })
            .await?;
    let mut beta = create!(Post::factory() { user: &editor, category: &category, title: "Zyxwvut beta" }).await?;
    update!(beta {
        status: PostStatus::Published,
        published_at: Some(laravel::now()),
    })
    .await?;
    create!(Post::factory() { user: &editor, category: &category, title: "Unrelated" }).await?;

    app.get("/admin/posts?search=zyxWVUT")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("filters.search", "zyxWVUT")
        .has_count("posts.data", 2);

    app.get("/admin/posts?search=zyxwvut&status=published")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("filters.status", "published")
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", beta.id);

    app.get("/admin/posts?language=en")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", alpha.id);

    app.get("/admin/posts?search=nothing-matches")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 0);

    app.get("/admin/posts?status=bogus&language=xx")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("posts.data", 3)
        .equals("filters.status", serde_json::Value::Null)
        .equals("filters.language", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn post_filters_never_widen_a_writers_scope(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let other = User::factory().writer().create().await?;
    let own = create!(Post::factory() { user: &writer, title: "Shared keyword own" }).await?;
    create!(Post::factory() { user: &other, title: "Shared keyword other" }).await?;
    published_by(&other).await?;

    app.get("/admin/posts?search=shared+keyword")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", own.id);

    app.get("/admin/posts?status=published")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .has_count("posts.data", 0);

    Ok(())
}

#[laravel::test]
async fn filtered_post_pagination_links_keep_the_filters(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    for _ in 0..16 {
        draft_by(&editor).await?;
    }

    app.get("/admin/posts?status=draft")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 15)
        .equals("posts.total", 16);

    app.get("/admin/posts?status=draft&page=2")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals(
            "posts.prev_page_url",
            "http://localhost/admin/posts?status=draft&page=1",
        );

    Ok(())
}

#[laravel::test]
async fn categories_and_tags_can_be_searched_by_name(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let category = create!(Category::factory() { name: "Zyxwvut Cat" }).await?;
    create!(Category::factory() { name: "Plain" }).await?;
    let tag = create!(Tag::factory() { name: "Zyxwvut Tag" }).await?;
    create!(Tag::factory() { name: "Other" }).await?;

    app.get("/admin/categories?search=zyxWVUT")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("filters.search", "zyxWVUT")
        .has_count("categories.data", 1)
        .equals("categories.data.0.id", category.id);

    app.get("/admin/tags?search=zyxwvut")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("tags.data", 1)
        .equals("tags.data.0.id", tag.id);

    app.get("/admin/tags?search=100%25")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("tags.data", 0);

    Ok(())
}

#[laravel::test]
async fn a_writer_cannot_widen_the_post_scope_with_extra_query_parameters(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    let other = User::factory().writer().create().await?;
    let own = create!(Post::factory() { user: &writer, title: "Mine" }).await?;
    published_by(&other).await?;

    app.get(format!("/admin/posts?user_id={}&status=published&search=x", other.id))
        .acting_as(&writer)
        .await
        .assert_inertia()
        .has_count("posts.data", 0);

    app.get(format!("/admin/posts?user_id={}", other.id))
        .acting_as(&writer)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", own.id);

    Ok(())
}

#[laravel::test]
async fn hostile_search_values_are_encoded_in_pagination_links_and_overlong_ones_are_dropped(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    for _ in 0..16 {
        create!(Post::factory() { user: &editor, title: "a&page=9 match" }).await?;
    }

    app.get("/admin/posts?search=a%26page%3D9")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("filters.search", "a&page=9")
        .has_count("posts.data", 15)
        .equals(
            "posts.next_page_url",
            "http://localhost/admin/posts?search=a%26page%3D9&page=2",
        );

    let overlong = "a".repeat(101);
    app.get(format!("/admin/posts?search={overlong}"))
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.search", serde_json::Value::Null)
        .equals("posts.total", 16);

    Ok(())
}
