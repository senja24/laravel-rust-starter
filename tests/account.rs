use app::http::handlers::password_reset_links::reset_url;
use app::mail::{ResetPasswordLink, SecretUrl, SecurityEvent, SecurityNotice};
use app::models::{Language, Passkey, Post, Role, TWO_FACTOR_TEST_SECRET, User};
use app::support::{email_restores, two_factor};
use app::support::{now_seconds, safe_path};
use laravel::mail;
use laravel::model::{create, update};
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
async fn the_reset_email_follows_the_account_language_not_the_requesters_cookie(
    app: Application,
) -> laravel::Result<()> {
    let indonesian = User::factory().create().await?;
    let mut english = User::factory().create().await?;
    update!(english { locale: Language::En }).await?;
    let mail = mail::fake();

    app.post("/forgot-password")
        .cookie("locale", "en")
        .form([("email", indonesian.email.as_str())])
        .await
        .assert_redirect();
    app.post("/forgot-password")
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

async fn passkey_named(user: &User, name: &'static str) -> Passkey {
    Passkey::factory()
        .for_(Passkey::user, user)
        .state(move |passkey, _| passkey.name(name))
        .create()
        .await
        .expect("the passkey is stored")
}

async fn passkey_count(user: &User) -> u64 {
    Passkey::query()
        .filter(Passkey::user_id.eq(user.id))
        .count()
        .await
        .expect("the passkeys count")
}

#[laravel::test]
async fn a_reset_removes_only_that_users_passkeys_and_tells_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    passkey_named(&user, "Laptop").await;
    passkey_named(&user, "Ponsel").await;
    let untouched = passkey_named(&other, "Tablet").await;
    let token = reset_token_for(&app, &user).await;
    let mail = mail::fake();

    reset(&app, &user.email, &token)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    assert_eq!(passkey_count(&user).await, 0);
    app.assert_model_exists(&untouched).await;

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 1);
    let email = &queued[0];
    let text = email.text().expect("the email has a text body");
    assert!(email.has_to(&user.email) && !email.has_to(&other.email));
    assert_eq!(email.subject(), "Kata sandi Anda diatur ulang");
    assert!(
        text.contains("semua kunci sandi (passkey) di akun ini dihapus"),
        "{text}"
    );
    assert!(text.contains("Laptop") && text.contains("Ponsel"), "{text}");
    assert!(!text.contains("Tablet"), "{text}");
    assert!(text.contains("/settings/security"), "{text}");

    Ok(())
}

#[laravel::test]
async fn the_reset_email_follows_the_locale_and_lists_passkeys_only_when_removed(
    app: Application,
) -> laravel::Result<()> {
    let mut english = User::factory().create().await?;
    update!(english { locale: Language::En }).await?;
    let without = User::factory().create().await?;
    passkey_named(&english, "Laptop").await;
    let english_token = reset_token_for(&app, &english).await;
    let without_token = reset_token_for(&app, &without).await;
    let mail = mail::fake();

    app.post("/reset-password")
        .from(&format!("/reset-password/{english_token}"))
        .cookie("locale", "en")
        .form([
            ("token", english_token.as_str()),
            ("email", english.email.as_str()),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/login");
    reset(&app, &without.email, &without_token)
        .await
        .assert_redirect_to("/login");

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 2, "a reset always tells the owner");

    let en = &queued[0];
    let en_text = en.text().expect("the email has a text body");
    assert!(en.has_to(&english.email));
    assert_eq!(en.subject(), "Your password was reset");
    assert!(
        en_text.contains("Every passkey on the account was removed"),
        "{en_text}"
    );
    assert!(en_text.contains("Laptop"), "{en_text}");

    let id = &queued[1];
    let id_text = id.text().expect("the email has a text body");
    assert!(id.has_to(&without.email));
    assert_eq!(id.subject(), "Kata sandi Anda diatur ulang");
    assert!(
        !id_text.contains("kunci sandi (passkey) di akun ini dihapus"),
        "{id_text}"
    );

    Ok(())
}

#[laravel::test]
async fn a_failed_reset_keeps_the_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    passkey_named(&user, "Laptop").await;
    let mail = mail::fake();

    reset(&app, &user.email, "not-the-token")
        .await
        .assert_invalid_messages(&[("email", "error.reset_token_invalid")]);

    assert_eq!(passkey_count(&user).await, 1);
    mail.assert_not_sent::<SecurityNotice>();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_in_settings_keeps_the_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    passkey_named(&user, "Laptop").await;
    let mail = mail::fake();

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("current_password", PASSWORD),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/settings/profile");
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", NEW_PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    assert_eq!(passkey_count(&user).await, 1);
    mail.assert_queued_where::<SecurityNotice>(|queued| {
        queued.has_to(&user.email) && queued.subject() == "Kata sandi Anda diubah"
    });
    mail.assert_queued_times::<SecurityNotice>(1);

    Ok(())
}

const OLD_EMAIL_CHANGE: &str = "new@example.test";

fn totp_code(user: &User) -> String {
    two_factor::totp(TWO_FACTOR_TEST_SECRET, &user.email)
        .expect("a valid TOTP")
        .generate(now_seconds() as u64)
        .to_string()
}

async fn change_email(app: &Application, session: &TestResponse, email: &str) -> TestResponse {
    app.patch("/settings/profile")
        .with_cookies_from(session)
        .from("/settings/profile")
        .cookie("locale", "en")
        .form([("name", "Name"), ("email", email), ("current_password", PASSWORD)])
        .await
}

/// The restore link from the notice sent to the old address, as a path the test client can open.
fn restore_path(mail: &mail::MailFake, old_email: &str) -> String {
    let url = restore_path_url(mail, old_email);

    url[url.find("/email-restore/").expect("a restore path")..].to_owned()
}

#[laravel::test]
async fn a_wrong_password_hides_whether_another_account_uses_the_address(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", other.email.as_str()),
            ("current_password", "wrong-password"),
        ])
        .await
        .assert_invalid_messages(&[("current_password", "error.password_incorrect")])
        .assert_valid(&["email"]);

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", other.email.as_str()),
            ("current_password", PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("email", "validation.unique|attribute=attribute.email")]);
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);

    Ok(())
}

#[laravel::test]
async fn with_two_factor_changing_the_email_needs_the_second_factor(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let mail = mail::fake();

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", OLD_EMAIL_CHANGE),
            ("current_password", PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_required")]);
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);
    mail.assert_nothing_sent();

    let code = totp_code(&user);
    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", OLD_EMAIL_CHANGE),
            ("current_password", PASSWORD),
            ("code", code.as_str()),
        ])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(User::find_or_fail(user.id).await?.email, OLD_EMAIL_CHANGE);

    Ok(())
}

#[laravel::test]
async fn changing_the_email_tells_the_old_address_and_logs_out_other_devices(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user { locale: Language::En }).await?;
    let this_device = log_in(&app, &user).await;
    let other_device = log_in(&app, &user).await;
    let remember_token = User::find_or_fail(user.id).await?.remember_token;
    let mail = mail::fake();

    let changed = change_email(&app, &this_device, OLD_EMAIL_CHANGE).await;
    changed.assert_redirect_back_without_errors();

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 1);
    let notice = &queued[0];
    assert!(notice.has_to(&user.email) && !notice.has_to(OLD_EMAIL_CHANGE));
    assert_eq!(notice.subject(), "The email address of your account was changed");
    let text = notice.text().expect("the email has a text body");
    assert!(text.contains("n***@example.test"), "{text}");
    assert!(!text.contains(OLD_EMAIL_CHANGE), "{text}");
    assert!(text.contains("/email-restore/"), "{text}");
    assert!(
        !format!("{:?}", notice.mailable()).contains("/email-restore/"),
        "the link is redacted in logs"
    );

    app.get("/settings/profile")
        .with_cookies_from(&changed)
        .await
        .assert_ok();
    app.get("/settings/profile")
        .with_cookies_from(&other_device)
        .await
        .assert_redirect_to("/login");
    assert_ne!(User::find_or_fail(user.id).await?.remember_token, remember_token);

    Ok(())
}

#[laravel::test]
async fn the_restore_link_puts_the_old_address_back_once_and_logs_nobody_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    passkey_named(&user, "Planted").await;
    let session = log_in(&app, &user).await;
    let mail = mail::fake();
    let changed = change_email(&app, &session, OLD_EMAIL_CHANGE).await;
    let path = restore_path(&mail, &user.email);

    app.get(&path)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/RestoreEmail")
        .equals("valid", true);
    app.post(path.replace("/email-restore/", "/email-restore/x"))
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.email_restore_invalid");

    app.post(&path)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "status.email_restored")
        .assert_guest();

    let notices = mail.queued::<SecurityNotice>();
    let restored_notice = notices
        .iter()
        .find(|notice| notice.has_to(&user.email) && notice.subject() == "Alamat email Anda dikembalikan")
        .expect("the restored address is told");
    assert!(
        restored_notice
            .text()
            .is_some_and(|text| text.contains("n***@example.test")),
        "the replaced address is masked"
    );
    assert!(
        notices
            .iter()
            .any(|notice| notice.has_to(OLD_EMAIL_CHANGE) && notice.subject() == "Alamat ini dilepas dari sebuah akun"),
        "the replaced address is told"
    );

    let restored = User::find_or_fail(user.id).await?;
    assert_eq!(restored.email, user.email);
    assert!(restored.email_verified_at.is_some());
    assert_eq!(
        passkey_count(&restored).await,
        0,
        "a passkey added by whoever changed the email is gone"
    );
    app.get("/settings/profile")
        .with_cookies_from(&changed)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_guest();

    app.post(&path)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.email_restore_invalid");
    app.get(&path).await.assert_inertia().equals("valid", false);

    // The owner gets back in through the restored address.
    let token = reset_token_for(&app, &restored).await;
    reset(&app, &user.email, &token).await.assert_redirect_to("/login");
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", NEW_PASSWORD)])
        .await
        .assert_authenticated_as(&restored);

    Ok(())
}

#[laravel::test]
async fn an_address_awaiting_its_restore_cannot_be_taken(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let session = log_in(&app, &user).await;
    let mail = mail::fake();
    change_email(&app, &session, OLD_EMAIL_CHANGE)
        .await
        .assert_redirect_back_without_errors();

    app.post("/register")
        .form([
            ("name", "Squatter"),
            ("email", user.email.as_str()),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("email", "validation.unique|attribute=attribute.email")])
        .assert_guest();
    app.patch("/settings/profile")
        .acting_as(&other)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", user.email.as_str()),
            ("current_password", PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("email", "validation.unique|attribute=attribute.email")]);

    app.post(restore_path(&mail, &user.email))
        .await
        .assert_session_has("status", "status.email_restored");
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);

    Ok(())
}

/// The reviewer's chain (A to B, B back to A, A to C, then link 2 releasing A while link 1 still
/// needs it) can't start: the second change is refused while the first link is outstanding.
#[laravel::test]
async fn a_second_email_change_waits_for_the_first_restore_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = log_in(&app, &user).await;
    let mail = mail::fake();

    let first = change_email(&app, &session, OLD_EMAIL_CHANGE).await;
    first.assert_redirect_back_without_errors();
    let back_to_original = restore_path(&mail, &user.email);

    change_email(&app, &first, &user.email)
        .await
        .assert_invalid_messages(&[("email", "error.email_change_restore_pending")]);
    change_email(&app, &first, "attacker@example.test")
        .await
        .assert_invalid_messages(&[("email", "error.email_change_restore_pending")]);
    assert_eq!(User::find_or_fail(user.id).await?.email, OLD_EMAIL_CHANGE);
    mail.assert_queued_times::<SecurityNotice>(1);

    app.post(&back_to_original)
        .await
        .assert_session_has("status", "status.email_restored");
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);

    Ok(())
}

/// The same chain driven through the restore store directly, as if the refusal above were
/// bypassed: undoing a later change must not release an address an earlier link still needs.
#[laravel::test]
async fn a_held_address_stays_held_while_an_earlier_link_needs_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link_to = |url: String| url[url.find("/email-restore/").expect("a restore path")..].to_owned();

    // A to B, B back to A, A to C: links restore A, then B, then A.
    let link_one = link_to(email_restores::issue(user.id, "a@example.test").await?);
    app.travel(1.seconds());
    let link_two = link_to(email_restores::issue(user.id, "b@example.test").await?);
    app.travel(1.seconds());
    let link_three = link_to(email_restores::issue(user.id, "a@example.test").await?);
    let mut current = User::find_or_fail(user.id).await?;
    update!(current {
        email: "c@example.test"
    })
    .await?;

    app.post(&link_two)
        .await
        .assert_session_has("status", "status.email_restored");
    assert!(
        email_restores::is_held("a@example.test", None).await?,
        "link one still needs A"
    );
    app.post(&link_three)
        .await
        .assert_session_has("status", "error.email_restore_invalid");

    app.post("/register")
        .form([
            ("name", "Squatter"),
            ("email", "a@example.test"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("email", "validation.unique|attribute=attribute.email")]);

    app.post(&link_one)
        .await
        .assert_session_has("status", "status.email_restored");
    assert_eq!(User::find_or_fail(user.id).await?.email, "a@example.test");
    assert!(!email_restores::is_held("a@example.test", None).await?);
    assert!(!email_restores::has_outstanding(user.id).await?);

    Ok(())
}

/// Two links issued for one account both stay in its index: restoring through the newer one keeps
/// the older one, which only the index can find. In the app both issues run under the user's row
/// lock, so this sequential pair stands in for requests the lock serializes.
#[laravel::test]
async fn every_issued_link_is_kept_in_the_account_index(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let path = |url: String| url[url.find("/email-restore/").expect("a restore path")..].to_owned();

    let older = path(email_restores::issue(user.id, "a@example.test").await?);
    app.travel(1.seconds());
    let newer = path(email_restores::issue(user.id, "b@example.test").await?);

    app.post(&newer)
        .await
        .assert_session_has("status", "status.email_restored");

    assert!(
        email_restores::has_outstanding(user.id).await?,
        "the older link is still indexed"
    );
    assert!(email_restores::is_held("a@example.test", None).await?);
    app.get(&older).await.assert_inertia().equals("valid", true);

    Ok(())
}

#[laravel::test]
async fn the_restore_link_uses_the_app_url_even_with_a_forged_host(app: Application) -> laravel::Result<()> {
    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    let app_host = app_url
        .split("://")
        .nth(1)
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned();

    for forged in [format!("nope.{app_host}"), format!("{app_host}:1")] {
        let user = User::factory().create().await?;
        let session = log_in(&app, &user).await;
        let mail = mail::fake();

        let response = app
            .patch("/settings/profile")
            .with_cookies_from(&session)
            .header("host", &forged)
            .form([
                ("name", "Name"),
                ("email", OLD_EMAIL_CHANGE),
                ("current_password", PASSWORD),
            ])
            .await;
        response.assert_redirect().assert_session_missing("errors");
        let location = response.header("location").unwrap_or_default();
        assert!(
            location.contains(&forged),
            "the forged host reached the request: {location}"
        );

        let url = restore_path_url(&mail, &user.email);
        assert!(url.starts_with(&format!("{app_url}/email-restore/")), "{forged}: {url}");
        assert!(!url.contains(&forged), "{forged}: {url}");
        assert!(!url.contains("signature="), "{url}");

        // Frees the address for the next round.
        app.post(&url[url.find("/email-restore/").expect("a restore path")..])
            .await
            .assert_session_has("status", "status.email_restored");
    }

    Ok(())
}

/// The full restore link from the email-change notice sent to `old_email`.
fn restore_path_url(mail: &mail::MailFake, old_email: &str) -> String {
    let queued = mail.queued::<SecurityNotice>();

    queued
        .iter()
        .rev()
        .find_map(|queued| match &queued.mailable().event {
            SecurityEvent::EmailChanged {
                restore_url: SecretUrl(url),
                ..
            } if queued.has_to(old_email) => Some(url.clone()),
            _ => None,
        })
        .expect("an email-change notice to the old address")
}

#[laravel::test]
async fn every_security_notice_renders_in_both_languages(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();
    let events = || {
        [
            SecurityEvent::PasskeyAdded("Laptop".to_owned()),
            SecurityEvent::PasskeyRemoved("Laptop".to_owned()),
            SecurityEvent::PasswordReset {
                removed_passkeys: vec!["Laptop".to_owned()],
            },
            SecurityEvent::PasswordReset {
                removed_passkeys: Vec::new(),
            },
            SecurityEvent::PasswordChanged,
            SecurityEvent::EmailChanged {
                masked_email: "n***@example.test".to_owned(),
                restore_url: SecretUrl("http://localhost/email-restore/token".to_owned()),
            },
            SecurityEvent::EmailRestored {
                masked_email: "n***@example.test".to_owned(),
            },
            SecurityEvent::EmailRestoredElsewhere {
                masked_email: "o***@example.test".to_owned(),
            },
            SecurityEvent::TwoFactorEnabled { passkeys: 2 },
            SecurityEvent::TwoFactorEnabled { passkeys: 0 },
            SecurityEvent::TwoFactorDisabled,
            SecurityEvent::RecoveryCodesRegenerated,
            SecurityEvent::SecondFactorFailures,
        ]
    };

    for language in [Language::En, Language::Id] {
        for event in events() {
            mail::to(&user).queue(SecurityNotice::new(event, language)).await?;
        }
    }

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 26);

    for notice in &queued {
        let text = notice.text().expect("the email has a text body");
        let html = notice.html().expect("the email has an HTML body");
        assert!(!notice.subject().is_empty());
        assert!(text.contains("UTC"), "{text}");
        assert!(html.contains("<h1>"), "{html}");
        assert_eq!(
            html.contains("All rights reserved"),
            notice.mailable().language == Language::En,
            "{html}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn the_language_picked_while_signed_in_is_stored_for_mail(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = log_in(&app, &user).await;

    app.post("/locale")
        .with_cookies_from(&session)
        .from("/settings/profile")
        .form([("locale", "en")])
        .await
        .assert_redirect_to("/settings/profile")
        .assert_cookie("locale", "en");
    assert_eq!(User::find_or_fail(user.id).await?.locale, Language::En);

    app.post("/locale")
        .from("/")
        .form([("locale", "en")])
        .await
        .assert_redirect_to("/")
        .assert_cookie("locale", "en");

    Ok(())
}

#[laravel::test]
async fn registration_stores_the_interface_language(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .cookie("locale", "en")
        .form([
            ("name", "Newcomer"),
            ("email", "newcomer@example.test"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/");

    let user = User::query()
        .filter(User::email.eq("newcomer@example.test"))
        .first_or_fail()
        .await?;
    assert_eq!(user.locale, Language::En);

    Ok(())
}

/// A guest on a lazy public page has an unsaved session ID; logging in must still move to a new ID,
/// so a cookie planted or seen before the login never becomes a logged-in session.
#[laravel::test]
async fn logging_in_from_a_lazy_page_leaves_the_guest_cookie_logged_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guest = app.get("/").await;
    guest.assert_ok();

    app.post("/login")
        .with_cookies_from(&guest)
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    app.get("/settings/profile")
        .with_cookies_from(&guest)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn names_are_stored_without_hidden_or_separator_characters(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "\u{202E}\u{2028}\u{2029}"),
            ("email", "hidden@example.test"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("name", "validation.required|attribute=attribute.name")])
        .assert_guest();

    app.post("/register")
        .form([
            ("name", "Ali\u{202E}ce\u{2028}"),
            ("email", "alice@example.test"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/");
    let alice = User::query()
        .filter(User::email.eq("alice@example.test"))
        .first_or_fail()
        .await?;
    assert_eq!(alice.name, "Alice");

    let user = User::factory().create().await?;
    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "Bo\u{2029}b\u{200F}"), ("email", user.email.as_str())])
        .await
        .assert_redirect_back_without_errors();
    assert_eq!(User::find_or_fail(user.id).await?.name, "Bob");
    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "\u{2028}"), ("email", user.email.as_str())])
        .await
        .assert_invalid_messages(&[("name", "validation.required|attribute=attribute.name")]);

    Ok(())
}

#[laravel::test]
async fn a_name_of_only_hangul_fillers_is_rejected(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "\u{3164}\u{3164}\u{115F}\u{2800}"),
            ("email", "filler@example.test"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_invalid_messages(&[("name", "validation.required|attribute=attribute.name")])
        .assert_guest();

    Ok(())
}

/// The address was taken behind the hold's back (as a stand-in for any way that can happen): the
/// link is used up without applying, and the address is no longer held by it.
#[laravel::test]
async fn a_restore_whose_address_is_taken_releases_the_hold(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let url = email_restores::issue(user.id, "taken@example.test").await?;
    let mut squatter = User::factory().create().await?;
    update!(squatter {
        email: "taken@example.test"
    })
    .await?;
    assert!(email_restores::is_held("taken@example.test", None).await?);

    app.post(&url[url.find("/email-restore/").expect("a restore path")..])
        .await
        .assert_session_has("status", "error.email_restore_invalid");

    assert!(!email_restores::is_held("taken@example.test", None).await?);
    assert!(!email_restores::has_outstanding(user.id).await?);

    Ok(())
}
