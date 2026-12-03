use app::http::handlers::password_reset_links::reset_url;
use app::mail::ResetPasswordLink;
use app::models::{Post, Role, User};
use app::support::{now_seconds, safe_path};
use laravel::mail;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const PASSWORD: &str = "password";
const NEW_PASSWORD: &str = "a-brand-new-password";

async fn log_in(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await;
    response.assert_authenticated_as(user);

    response
}

async fn reset_token_for(app: &Application, user: &User) -> String {
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let queued = mail.queued::<ResetPasswordLink>();

    token_from(&queued.first().expect("a queued reset email").mailable().url)
}

fn token_from(url: &str) -> String {
    let (_, rest) = url.split_once("/reset-password/").expect("a reset link");

    rest.split('?').next().unwrap_or_default().to_owned()
}

async fn reset(app: &Application, email: &str, token: &str) -> TestResponse {
    app.post("/reset-password")
        .from(&format!("/reset-password/{token}"))
        .form([
            ("token", token),
            ("email", email),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
}

#[laravel::test]
async fn guests_see_the_forgot_password_page(app: Application) {
    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ForgotPassword");
}

#[laravel::test]
async fn known_and_unknown_emails_get_the_same_response(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "nobody@example.test")])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "status.reset_link_sent");
    mail.assert_nothing_sent();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "status.reset_link_sent");
    mail.assert_queued_where::<ResetPasswordLink>(|queued| queued.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn the_reset_email_is_indonesian_by_default_and_english_with_the_locale_cookie(
    app: Application,
) -> laravel::Result<()> {
    let indonesian = User::factory().create().await?;
    let english = User::factory().create().await?;
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", indonesian.email.as_str())])
        .await
        .assert_redirect();
    app.post("/forgot-password")
        .cookie("locale", "en")
        .form([("email", english.email.as_str())])
        .await
        .assert_redirect();

    let queued = mail.queued::<ResetPasswordLink>();
    assert_eq!(queued.len(), 2);

    let id = &queued[0];
    let id_text = id.text().expect("the email has a text body");
    assert!(id.has_to(&indonesian.email));
    assert_eq!(id.subject(), "Atur ulang kata sandi Anda");
    assert!(id_text.contains("Atur ulang kata sandi"));
    assert!(id_text.contains(&id.mailable().url));
    assert!(!token_from(&id.mailable().url).is_empty());
    let id_html = id.html().expect("the email has an HTML body");
    assert!(id_html.contains("Hak cipta dilindungi undang-undang."), "{id_html}");
    assert!(!id_html.contains("All rights reserved"), "{id_html}");
    assert!(!id_text.contains("All rights reserved"), "{id_text}");

    let en = &queued[1];
    let en_text = en.text().expect("the email has a text body");
    assert!(en.has_to(&english.email));
    assert_eq!(en.subject(), "Reset your password");
    assert!(en_text.contains("Reset password"));
    assert!(en_text.contains(&en.mailable().url));

    Ok(())
}

#[laravel::test]
async fn the_reset_link_uses_the_app_url_even_with_a_forged_host(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    let response = app
        .post("/forgot-password")
        .header("host", "evil.test")
        .form([("email", user.email.as_str())])
        .await;
    response.assert_redirect();
    let location = response.header("location").unwrap_or_default();
    assert!(
        location.contains("evil.test"),
        "the forged host reached the request: {location}"
    );

    let queued = mail.queued::<ResetPasswordLink>();
    assert_eq!(queued.len(), 1);
    let url = &queued[0].mailable().url;
    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    assert!(url.starts_with(&format!("{app_url}/reset-password/")), "{url}");
    assert!(url.contains("?email="), "{url}");
    assert!(!url.contains("evil.test"), "{url}");
    assert!(!format!("{:?}", queued[0].mailable()).contains("/reset-password/"));

    Ok(())
}

#[test]
fn the_reset_link_joins_the_app_url_with_the_route_path() {
    let route = "http://evil.test/reset-password/abc?email=a%40b.test";

    assert_eq!(
        reset_url("http://localhost:8000/", route).as_deref(),
        Some("http://localhost:8000/reset-password/abc?email=a%40b.test")
    );
    assert_eq!(
        reset_url("https://example.test:8443", route).as_deref(),
        Some("https://example.test:8443/reset-password/abc?email=a%40b.test")
    );
    assert_eq!(
        reset_url("https://example.test/app/", route).as_deref(),
        Some("https://example.test/app/reset-password/abc?email=a%40b.test")
    );
    assert_eq!(reset_url("https://example.test", "http://evil.test"), None);
    assert_eq!(reset_url("https://example.test", "/reset-password/abc"), None);
}

#[laravel::test]
async fn a_failed_reset_keeps_the_email_but_never_flashes_the_token(app: Application) {
    reset(&app, "nobody@example.test", "a-guessed-token")
        .await
        .assert_invalid(&["email"])
        .assert_session_has_input("email", "nobody@example.test")
        .assert_session_missing_input("token");
}

#[laravel::test]
async fn a_reset_token_works_once_and_does_not_log_the_user_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = reset_token_for(&app, &user).await;

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("token", token.as_str())
        .equals("email", user.email.as_str())
        .equals("expired", false);

    reset(&app, &user.email, &token)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "status.password_reset")
        .assert_guest();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", NEW_PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    reset(&app, &user.email, &token)
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "error.reset_token_invalid")]);

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .equals("expired", true);

    Ok(())
}

#[laravel::test]
async fn a_reset_token_expires_after_an_hour(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = reset_token_for(&app, &user).await;

    app.travel(61.minutes());

    reset(&app, &user.email, &token)
        .await
        .assert_invalid_messages(&[("email", "error.reset_token_invalid")]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_reset_token_does_not_work_for_another_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let token = reset_token_for(&app, &user).await;

    reset(&app, &other.email, &token)
        .await
        .assert_invalid_messages(&[("email", "error.reset_token_invalid")]);

    Ok(())
}

#[laravel::test]
async fn a_reset_logs_out_other_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other_device = log_in(&app, &user).await;
    let token = reset_token_for(&app, &user).await;

    reset(&app, &user.email, &token).await.assert_redirect_to("/login");

    app.get("/settings/profile")
        .with_cookies_from(&other_device)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_sixth_forgot_password_request_in_a_minute_is_throttled(app: Application) {
    for _ in 0..5 {
        app.post("/forgot-password")
            .form([("email", "nobody@example.test")])
            .await
            .assert_redirect();
    }

    app.post("/forgot-password")
        .form([("email", "nobody@example.test")])
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn the_eleventh_reset_attempt_in_a_minute_is_throttled(app: Application) {
    for _ in 0..10 {
        reset(&app, "nobody@example.test", "guess").await.assert_redirect();
    }

    reset(&app, "nobody@example.test", "guess")
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn guests_cannot_reach_settings_or_confirm_password(app: Application) {
    for path in [
        "/settings",
        "/settings/profile",
        "/settings/appearance",
        "/settings/security",
        "/confirm-password",
    ] {
        app.get(path).await.assert_redirect_to("/login");
    }
}

#[laravel::test]
async fn an_unconfirmed_session_is_sent_to_confirm_the_password_and_back(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let visit = app.get("/settings/security").acting_as(&user).await;
    visit
        .assert_redirect_to("/confirm-password")
        .assert_session_has("confirm.intended", "/settings/security");

    app.get("/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ConfirmPassword");

    let wrong = app
        .post("/confirm-password")
        .acting_as(&user)
        .with_cookies_from(&visit)
        .from("/confirm-password")
        .form([("password", "wrong-password")])
        .await;
    wrong
        .assert_redirect_back_with_errors(&["password"])
        .assert_invalid_messages(&[("password", "error.password_incorrect")])
        .assert_session_missing("auth.password_confirmed_at");

    let confirm = app
        .post("/confirm-password")
        .acting_as(&user)
        .with_cookies_from(&wrong)
        .form([("password", PASSWORD)])
        .await;
    confirm
        .assert_redirect_to("/settings/security")
        .assert_session_missing("confirm.intended");

    app.get("/settings/security")
        .acting_as(&user)
        .with_cookies_from(&confirm)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Security")
        .equals(
            "two_factor",
            json!({ "enabled": false, "setup_pending": false, "recovery_codes_remaining": 0 }),
        );

    Ok(())
}

#[laravel::test]
async fn confirming_redirects_to_a_safe_intended_path_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/confirm-password")
        .acting_as(&user)
        .with_session(json!({ "confirm": { "intended": "/settings/profile" } }))
        .form([("password", PASSWORD)])
        .await
        .assert_redirect_to("/settings/profile");

    for hostile in ["//evil.test", "https://evil.test", "/\\evil.test", "/%2Fevil.test"] {
        app.post("/confirm-password")
            .acting_as(&user)
            .with_session(json!({ "confirm": { "intended": hostile } }))
            .form([("password", PASSWORD)])
            .await
            .assert_redirect_to("/settings/security");
    }

    Ok(())
}

#[test]
fn a_safe_path_rejects_encoded_slashes_and_control_characters() {
    assert_eq!(safe_path("/settings/profile"), Some("/settings/profile"));
    assert_eq!(safe_path("/blog/a%2Fb"), Some("/blog/a%2Fb"));

    for hostile in [
        "settings",
        "//evil.test",
        "/\\evil.test",
        "/%2Fevil.test",
        "/%2fevil.test",
        "/%5Cevil.test",
        "/%5cevil.test",
        "/settings\tprofile",
        "/settings\r\nprofile",
        "/settings\u{7f}",
    ] {
        assert_eq!(safe_path(hostile), None, "{hostile:?}");
    }
}

#[laravel::test]
async fn a_json_request_to_a_protected_route_while_unconfirmed_gets_423(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_status(423);

    app.get("/settings/security")
        .acting_as(&user)
        .header("accept", "text/html, application/json;q=0.9")
        .await
        .assert_status(423);

    for browser in ["*/*", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"] {
        app.get("/settings/security")
            .acting_as(&user)
            .header("accept", browser)
            .await
            .assert_redirect_to("/confirm-password");
    }

    Ok(())
}

#[laravel::test]
async fn an_inertia_request_asking_for_json_is_redirected_not_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/security/two-factor")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("accept", "application/json")
        .from("/settings/security")
        .await
        .assert_status(303)
        .assert_redirect_to("/confirm-password");

    Ok(())
}

#[laravel::test]
async fn a_stale_form_never_keeps_a_foreign_or_protocol_relative_referer(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();

    for referer in [
        "http://evil.test/settings/security".to_owned(),
        format!("{app_url}//evil.test"),
    ] {
        app.delete("/settings/security/two-factor")
            .acting_as(&user)
            .with_session(json!({ "confirm": { "intended": "/settings/profile" } }))
            .header("referer", &referer)
            .await
            .assert_status(303)
            .assert_redirect_to("/confirm-password")
            .assert_session_missing("confirm.intended");
    }

    Ok(())
}

#[laravel::test]
async fn a_confirmation_time_in_the_future_does_not_count(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .with_session(json!({ "auth": { "password_confirmed_at": now_seconds() + 3600 } }))
        .await
        .assert_redirect_to("/confirm-password");

    Ok(())
}

#[laravel::test]
async fn a_password_login_stays_confirmed_for_fifteen_minutes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = log_in(&app, &user).await;

    app.travel(14.minutes());
    app.get("/settings/security")
        .with_cookies_from(&login)
        .await
        .assert_ok();

    app.travel(2.minutes());
    app.get("/settings/security")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/confirm-password");

    Ok(())
}

#[laravel::test]
async fn the_seventh_password_confirmation_in_a_minute_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.post("/confirm-password")
            .acting_as(&user)
            .form([("password", "wrong-password")])
            .await
            .assert_invalid(&["password"]);
    }

    app.post("/confirm-password")
        .acting_as(&user)
        .form([("password", PASSWORD)])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn a_new_member_reaches_their_settings_but_not_the_admin_area(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&member)
        .await
        .assert_redirect_to("/settings/profile");
    app.get("/settings/profile")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Profile");
    app.get("/settings/appearance")
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Appearance");

    let confirm = app
        .post("/confirm-password")
        .acting_as(&member)
        .form([("password", PASSWORD)])
        .await;
    app.get("/settings/security")
        .acting_as(&member)
        .with_cookies_from(&confirm)
        .await
        .assert_ok();

    app.get("/admin/posts").acting_as(&member).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_user_updates_their_name_without_a_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "Renamed"), ("email", user.email.as_str()), ("role", "admin")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.profile_updated");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Renamed");
    assert_eq!(user.role, Role::Member);
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_profile_email_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", other.email.as_str()),
            ("current_password", PASSWORD),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);

    Ok(())
}

#[laravel::test]
async fn changing_the_email_needs_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "Name"), ("email", "new@example.test")])
        .await
        .assert_invalid_messages(&[("current_password", "error.password_incorrect")]);
    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", "new@example.test"),
            ("current_password", "wrong-password"),
        ])
        .await
        .assert_invalid_messages(&[("current_password", "error.password_incorrect")]);
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", "NEW@example.test"),
            ("current_password", PASSWORD),
        ])
        .await
        .assert_redirect_back_without_errors();

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.email, "new@example.test");
    assert!(user.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_for_an_email_change_are_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.patch("/settings/profile")
            .acting_as(&user)
            .from("/settings/profile")
            .form([
                ("name", "Name"),
                ("email", "new@example.test"),
                ("current_password", "wrong-password"),
            ])
            .await
            .assert_invalid_messages(&[("current_password", "error.password_incorrect")]);
    }

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", "new@example.test"),
            ("current_password", PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("current_password", "error.too_many_attempts")]);
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);

    Ok(())
}

#[laravel::test]
async fn the_seventh_profile_update_in_a_minute_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.patch("/settings/profile")
            .acting_as(&user)
            .form([("name", "Name"), ("email", user.email.as_str())])
            .await
            .assert_redirect();
    }

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Name"), ("email", user.email.as_str())])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_one_and_a_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("current_password", "wrong-password"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("current_password", "error.password_incorrect")]);
    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("current_password", PASSWORD),
            ("password", NEW_PASSWORD),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["password"]);

    log_in(&app, &user).await;

    Ok(())
}

#[laravel::test]
async fn changing_the_password_keeps_this_session_and_logs_out_others(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let this_device = log_in(&app, &user).await;
    let other_device = log_in(&app, &user).await;

    let change = app
        .put("/settings/password")
        .with_cookies_from(&this_device)
        .from("/settings/profile")
        .form([
            ("current_password", PASSWORD),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await;
    change.assert_redirect_to("/settings/profile");

    app.get("/settings/profile")
        .with_cookies_from(&change)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.password_updated");
    app.get("/settings/profile")
        .with_cookies_from(&other_device)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn deleting_the_account_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_invalid_messages(&[("password", "error.password_incorrect")]);
    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn a_member_deletes_their_account_and_is_logged_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    let response = app
        .delete("/settings/profile")
        .acting_as(&user)
        .form([("password", PASSWORD)])
        .await;
    response.assert_redirect_to("/").assert_guest();
    app.assert_model_missing(&user).await;
    app.assert_model_exists(&other).await;

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("toast", "toast.account_deleted")
        .equals("auth.user", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_last_admin_cannot_delete_their_account(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.delete("/settings/profile")
        .acting_as(&admin)
        .from("/settings/profile")
        .form([("password", PASSWORD)])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Profile")
        .flash("toast", "toast.last_admin");
    app.assert_model_exists(&admin).await;

    Ok(())
}

#[laravel::test]
async fn one_of_two_admins_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other = User::factory().admin().create().await?;

    app.delete("/settings/profile")
        .acting_as(&admin)
        .form([("password", PASSWORD)])
        .await
        .assert_redirect_to("/")
        .assert_guest();
    app.assert_model_missing(&admin).await;
    app.assert_model_exists(&other).await;

    Ok(())
}

#[laravel::test]
async fn an_author_with_posts_cannot_delete_their_account(app: Application) -> laravel::Result<()> {
    let writer = User::factory().writer().create().await?;
    create!(Post::factory() { user: &writer }).await?;

    app.delete("/settings/profile")
        .acting_as(&writer)
        .from("/settings/profile")
        .form([("password", PASSWORD)])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.user_has_posts");
    app.assert_model_exists(&writer).await;

    Ok(())
}

#[laravel::test]
async fn password_changes_and_account_deletions_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.put("/settings/password")
            .acting_as(&user)
            .form([("current_password", "wrong-password")])
            .await
            .assert_invalid(&["current_password"]);
    }
    app.put("/settings/password")
        .acting_as(&user)
        .form([("current_password", "wrong-password")])
        .await
        .assert_too_many_requests();

    for _ in 0..5 {
        app.delete("/settings/profile")
            .acting_as(&user)
            .form([("password", "wrong-password")])
            .await
            .assert_invalid(&["password"]);
    }
    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", PASSWORD)])
        .await
        .assert_too_many_requests();
    app.assert_model_exists(&user).await;

    Ok(())
}
