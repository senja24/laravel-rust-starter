use app::models::{Role, User};
use laravel::testing::prelude::*;

const PASSWORD: &str = "password";

async fn find_user(email: &str) -> laravel::Result<User> {
    Ok(User::query()
        .filter(User::email.eq(email))
        .first()
        .await?
        .expect("the user should exist"))
}

#[laravel::test]
async fn registering_with_an_admin_role_still_creates_a_member(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Mallory"),
            ("email", "mallory@example.test"),
            ("password", "a-long-secret-password"),
            ("password_confirmation", "a-long-secret-password"),
            ("role", "admin"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "email": "mallory@example.test", "role": "member" }))
        .await;
    assert_eq!(find_user("mallory@example.test").await?.role, Role::Member);

    Ok(())
}

#[laravel::test]
async fn registration_password_errors_are_translation_keys_in_either_locale(app: Application) {
    for locale in ["id", "en"] {
        app.post("/register")
            .cookie("locale", locale)
            .from("/register")
            .form([
                ("name", "Mallory"),
                ("email", "mallory@example.test"),
                ("password", "a-long-secret-password"),
                ("password_confirmation", "a-different-password"),
            ])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals("locale", locale)
            .equals("errors.password", "validation.confirmed|attribute=attribute.password");

        app.post("/register")
            .cookie("locale", locale)
            .from("/register")
            .form([
                ("name", "Mallory"),
                ("email", "mallory@example.test"),
                ("password", "short"),
                ("password_confirmation", "short"),
            ])
            .follow_redirects()
            .await
            .assert_inertia()
            .equals(
                "errors.password",
                "validation.password|attribute=attribute.password|min=8",
            );
    }

    let too_long = "x".repeat(80);
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Mallory"),
            ("email", "mallory@example.test"),
            ("password", too_long.as_str()),
            ("password_confirmation", too_long.as_str()),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.password", "validation.invalid|attribute=attribute.password");

    app.post("/login")
        .from("/login")
        .form([
            ("email", "mallory@example.test"),
            ("password", PASSWORD),
            ("remember", "maybe"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("errors.remember", "validation.invalid|attribute=attribute.remember");
}

#[laravel::test]
async fn an_admin_logs_in_and_lands_on_the_intended_admin_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    let visit = app.get("/admin/users").await;
    visit.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&visit)
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/admin/users")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn staff_without_an_intended_url_land_on_the_admin_dashboard(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;

    app.post("/login")
        .form([("email", writer.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&writer);

    Ok(())
}

#[laravel::test]
async fn a_member_logs_in_and_lands_on_the_home_page(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.post("/login")
        .form([("email", member.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&member);

    Ok(())
}

#[laravel::test]
async fn a_json_login_with_remember_logs_the_user_in(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.post("/login")
        .json(json!({ "email": member.email, "password": PASSWORD, "remember": true }))
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&member);

    assert!(User::find_or_fail(member.id).await?.remember_token.is_some());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_reports_the_credentials_error_on_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "error.credentials")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logging_out_makes_the_user_a_guest(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    let login = app
        .post("/login")
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await;
    login.assert_authenticated_as(&admin);

    app.get("/admin/posts").with_cookies_from(&login).await.assert_ok();

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/").assert_guest();

    app.get("/admin/posts")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_from_the_admin_area_to_login(app: Application) {
    app.get("/admin/posts").await.assert_redirect_to("/login");
    app.get("/admin").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn logged_in_users_are_redirected_away_from_guest_pages(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/login").acting_as(&member).await.assert_redirect_to("/");
    app.get("/register").acting_as(&member).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn guests_see_the_login_and_register_pages(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");
}

#[laravel::test]
async fn members_are_forbidden_from_the_admin_area(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/admin/posts").acting_as(&member).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_promote_command_makes_an_existing_user_an_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("user:promote {}", user.email.to_uppercase()))
        .await
        .assert_successful()
        .assert_error_output_contains("is now an admin");

    assert_eq!(User::find_or_fail(user.id).await?.role, Role::Admin);

    Ok(())
}

#[laravel::test]
async fn the_promote_command_fails_for_an_unknown_email(app: Application) {
    app.command("user:promote nobody@example.test")
        .await
        .assert_failed()
        .assert_exit_code(1)
        .assert_error_output_contains("No user has the email address");

    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn the_locale_defaults_to_indonesian(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().equals("locale", "id");
}

#[laravel::test]
async fn switching_the_locale_sets_a_cookie_read_by_the_next_page(app: Application) {
    let switch = app.post("/locale").from("/").form([("locale", "en")]).await;
    switch.assert_redirect_to("/").assert_cookie("locale", "en");

    app.get("/")
        .with_cookies_from(&switch)
        .await
        .assert_inertia()
        .equals("locale", "en");

    app.get("/blog")
        .cookie("locale", "en")
        .await
        .assert_inertia()
        .equals("locale", "en");
}

#[laravel::test]
async fn an_unknown_locale_is_rejected(app: Application) {
    app.post("/locale")
        .from("/")
        .form([("locale", "fr")])
        .await
        .assert_invalid(&["locale"])
        .assert_cookie_missing("locale");

    app.get("/")
        .cookie("locale", "fr")
        .await
        .assert_inertia()
        .equals("locale", "id");
}

#[laravel::test]
async fn the_shared_auth_user_exposes_only_the_trimmed_fields(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.get("/")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .missing("auth.user.password")
        .missing("auth.user.remember_token")
        .missing("auth.user.email_verified_at")
        .scope("auth.user", |user| {
            user.equals("id", editor.id)
                .equals("name", editor.name.as_str())
                .equals("email", editor.email.as_str())
                .equals("role", "editor")
                .equals(
                    "can",
                    json!({
                        "access_admin": true,
                        "write_posts": true,
                        "edit_any_post": true,
                        "publish": true,
                        "manage_taxonomy": true,
                        "manage_users": false,
                    }),
                )
        });

    Ok(())
}

#[laravel::test]
async fn guests_share_a_null_auth_user(app: Application) {
    app.get("/").await.assert_inertia().equals("auth.user", json!(null));
}

#[laravel::test]
async fn cross_site_posts_without_a_csrf_token_are_rejected(app: Application) {
    app.post("/register")
        .header("sec-fetch-site", "cross-site")
        .form([
            ("name", "Forged"),
            ("email", "forged@example.test"),
            ("password", "a-long-secret-password"),
            ("password_confirmation", "a-long-secret-password"),
        ])
        .await
        .assert_status(419)
        .assert_guest();

    app.assert_database_missing("users", json!({ "email": "forged@example.test" }))
        .await;

    app.post("/locale")
        .header("sec-fetch-site", "cross-site")
        .form([("locale", "en")])
        .await
        .assert_status(419)
        .assert_cookie_missing("locale");
}

#[laravel::test]
async fn five_failed_logins_lock_out_that_email_but_not_another(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid_messages(&[("email", "error.credentials")]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", user.email.to_uppercase().as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "error.throttled")])
        .assert_guest();

    app.post("/login")
        .form([("email", other.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&other);

    Ok(())
}

#[laravel::test]
async fn a_successful_login_clears_the_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..2 {
        for _ in 0..3 {
            app.post("/login")
                .from("/login")
                .form([("email", user.email.as_str()), ("password", "wrong-password")])
                .await
                .assert_invalid_messages(&[("email", "error.credentials")]);
        }

        app.post("/login")
            .form([("email", user.email.as_str()), ("password", PASSWORD)])
            .await
            .assert_redirect_to("/")
            .assert_authenticated_as(&user);
    }

    Ok(())
}

#[laravel::test]
async fn a_member_who_was_sent_to_login_from_the_admin_area_lands_on_the_home_page(
    app: Application,
) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    let visit = app.get("/admin").await;
    visit.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&visit)
        .form([("email", member.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&member);

    Ok(())
}
