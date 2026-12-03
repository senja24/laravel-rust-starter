use app::mail::SecurityNotice;
use app::models::{Language, TWO_FACTOR_TEST_RECOVERY_CODES as RECOVERY_CODES, TWO_FACTOR_TEST_SECRET as SECRET, User};
use app::support::{email_restores, now_seconds};
use laravel::db::{self, col};
use laravel::mail;
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use totp_rs::{Algorithm, Builder, Secret, Totp};

const PASSWORD: &str = "password";
const CHALLENGE: &str = "/two-factor-challenge";
const DISABLE: &str = "/settings/security/two-factor";
const REVEAL: &str = "/settings/security/two-factor/recovery-codes/reveal";
const RECOVERY_CODES_URL: &str = "/settings/security/two-factor/recovery-codes";

fn totp(secret: &str) -> Totp {
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_step_duration(30)
        .with_skew(1)
        .with_secret(Secret::try_from_base32(secret).expect("a base32 secret"))
        .build()
        .expect("a valid TOTP")
}

fn code_at(secret: &str, offset_seconds: i64) -> String {
    totp(secret)
        .generate((now_seconds() + offset_seconds) as u64)
        .to_string()
}

fn code(secret: &str) -> String {
    code_at(secret, 0)
}

/// A six-digit code that matches none of the steps inside the skew window.
fn wrong_code(secret: &str) -> String {
    let valid: Vec<String> = [-30, 0, 30].into_iter().map(|offset| code_at(secret, offset)).collect();

    ["000000", "111111", "222222", "333333"]
        .into_iter()
        .find(|candidate| !valid.iter().any(|code| code == candidate))
        .expect("one candidate is not a valid code")
        .to_owned()
}

fn confirmed() -> serde_json::Value {
    json!({ "auth": { "password_confirmed_at": now_seconds() } })
}

async fn fresh(user: &User) -> User {
    User::find_or_fail(user.id).await.expect("the user exists")
}

async fn start_login(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await;
    response.assert_redirect_to(CHALLENGE).assert_guest();

    response
}

async fn answer(app: &Application, pending: &TestResponse, field: &str, value: &str) -> TestResponse {
    app.post(CHALLENGE)
        .with_cookies_from(pending)
        .from(CHALLENGE)
        .form([(field, value)])
        .await
}

async fn raw_column(user: &User, column: &str) -> Option<String> {
    db::table("users")
        .filter(col("id").eq(user.id))
        .value(column)
        .await
        .expect("the column reads")
}

#[laravel::test]
async fn enabling_creates_a_pending_secret_that_does_not_change_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");

    let user = fresh(&user).await;
    assert!(user.two_factor_secret.is_some());
    assert!(user.two_factor_confirmed_at.is_none());
    assert!(!user.has_two_factor());

    app.get("/settings/security")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_inertia()
        .equals(
            "two_factor",
            json!({ "enabled": false, "setup_pending": true, "recovery_codes_remaining": 0 }),
        );

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn enabling_again_replaces_a_pending_secret_but_never_an_enabled_one(app: Application) -> laravel::Result<()> {
    let pending = User::factory().create().await?;

    app.post("/settings/security/two-factor")
        .acting_as(&pending)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let first = fresh(&pending)
        .await
        .two_factor_secret
        .expect("a pending secret")
        .into_inner();
    app.post("/settings/security/two-factor")
        .acting_as(&pending)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let second = fresh(&pending)
        .await
        .two_factor_secret
        .expect("a pending secret")
        .into_inner();
    assert_ne!(first, second);

    let enabled = fresh(&User::factory().with_two_factor().create().await?).await;

    app.post("/settings/security/two-factor")
        .acting_as(&enabled)
        .with_session(confirmed())
        .await
        .assert_redirect();

    let after = fresh(&enabled).await;
    assert_eq!(after.two_factor_secret.as_deref().map(String::as_str), Some(SECRET));
    assert_eq!(after.two_factor_confirmed_at, enabled.two_factor_confirmed_at);

    Ok(())
}

#[laravel::test]
async fn the_setup_endpoint_serves_only_a_pending_secret(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;

    app.get("/settings/security/two-factor/setup")
        .acting_as(&user)
        .with_session(confirmed())
        .header("accept", "application/json")
        .await
        .assert_not_found();

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = fresh(&user).await;
    let secret = user.two_factor_secret.clone().expect("a pending secret").into_inner();

    let setup = app
        .get("/settings/security/two-factor/setup")
        .acting_as(&user)
        .with_session(confirmed())
        .header("accept", "application/json")
        .await;
    setup.assert_ok().assert_header_contains("cache-control", "no-store");
    let json = setup.json();
    assert_eq!(json["secret_key"], json!(secret));
    assert!(json["svg"].as_str().expect("svg markup").starts_with("<svg"));

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", code(&secret))])
        .await
        .assert_redirect();

    app.get("/settings/security/two-factor/setup")
        .acting_as(&fresh(&user).await)
        .with_session(confirmed())
        .header("accept", "application/json")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn confirming_needs_a_valid_code_and_creates_recovery_codes(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = fresh(&user).await;
    let secret = user.two_factor_secret.clone().expect("a pending secret").into_inner();

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", wrong_code(&secret))])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
    assert!(!fresh(&user).await.has_two_factor());

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(&secret))])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Security")
        .flash("toast", "toast.two_factor_enabled");

    let user = fresh(&user).await;
    app.get("/settings/security")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_inertia()
        .equals(
            "two_factor",
            json!({ "enabled": true, "setup_pending": false, "recovery_codes_remaining": 8 }),
        );
    assert!(user.has_two_factor());
    assert_eq!(user.two_factor_last_used_step, Some(now_seconds() / 30));
    let codes = user.two_factor_recovery_codes.as_deref().expect("recovery codes");
    assert_eq!(codes.len(), 8);
    for code in codes {
        let (left, right) = code.split_once('-').expect("an xxxxx-xxxxx code");
        assert_eq!((left.len(), right.len()), (5, 5));
        assert!(
            code.chars()
                .all(|c| c == '-' || c.is_ascii_digit() || c.is_ascii_lowercase())
        );
    }

    Ok(())
}

#[laravel::test]
async fn confirming_an_already_enabled_account_is_rejected(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = fresh(&User::factory().with_two_factor().create().await?).await;

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);

    let after = fresh(&user).await;
    assert_eq!(after.two_factor_confirmed_at, user.two_factor_confirmed_at);
    assert_eq!(
        after.two_factor_recovery_codes.as_deref(),
        Some(&RECOVERY_CODES.map(String::from).to_vec())
    );
    assert!(after.two_factor_last_used_step.is_none());

    Ok(())
}

#[laravel::test]
async fn the_sixth_confirmation_attempt_in_a_minute_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/settings/security/two-factor/confirm")
            .acting_as(&user)
            .with_session(confirmed())
            .form([("code", "123456")])
            .await
            .assert_invalid(&["code"]);
    }

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", "123456")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn enabling_two_factor_ends_earlier_remember_cookies(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;

    let login = app
        .post("/login")
        .json(json!({ "email": user.email, "password": PASSWORD, "remember": true }))
        .await;
    login.assert_authenticated_as(&user);
    let remember = login.cookie("remember_web").expect("a remember cookie");

    app.get("/settings/profile")
        .cookie("remember_web", &remember)
        .await
        .assert_ok();

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = fresh(&user).await;
    let secret = user.two_factor_secret.clone().expect("a pending secret").into_inner();
    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(&secret))])
        .await
        .assert_redirect_back_without_errors();

    app.get("/settings/profile")
        .cookie("remember_web", &remember)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_secret_and_recovery_codes_are_encrypted_at_rest(_app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    let secret = raw_column(&user, "two_factor_secret").await.expect("a stored secret");
    let codes = raw_column(&user, "two_factor_recovery_codes")
        .await
        .expect("stored codes");
    assert!(!secret.contains(SECRET));
    for code in RECOVERY_CODES {
        assert!(!codes.contains(code));
    }

    let user = fresh(&user).await;
    assert_eq!(user.two_factor_secret.as_deref().map(String::as_str), Some(SECRET));
    assert_eq!(
        user.two_factor_recovery_codes.as_deref(),
        Some(&RECOVERY_CODES.map(String::from).to_vec())
    );

    Ok(())
}

#[laravel::test]
async fn the_security_page_never_exposes_the_secret_or_codes(app: Application) -> laravel::Result<()> {
    let enabled = User::factory().with_two_factor().create().await?;

    let page = app
        .get("/settings/security")
        .acting_as(&enabled)
        .with_session(confirmed())
        .await;
    page.assert_ok()
        .assert_dont_see(SECRET)
        .assert_dont_see(RECOVERY_CODES[0])
        .assert_inertia()
        .equals(
            "two_factor",
            json!({ "enabled": true, "setup_pending": false, "recovery_codes_remaining": 8 }),
        )
        .missing("auth.user.two_factor_secret")
        .missing("auth.user.two_factor_recovery_codes")
        .missing("auth.user.two_factor_confirmed_at")
        .missing("auth.user.two_factor_last_used_step");

    let pending = User::factory().create().await?;
    app.post("/settings/security/two-factor")
        .acting_as(&pending)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let pending = fresh(&pending).await;
    let secret = pending
        .two_factor_secret
        .clone()
        .expect("a pending secret")
        .into_inner();

    app.get("/settings/security")
        .acting_as(&pending)
        .with_session(confirmed())
        .await
        .assert_ok()
        .assert_dont_see(&secret);

    Ok(())
}

#[laravel::test]
async fn recovery_codes_are_listed_only_while_enabled(app: Application) -> laravel::Result<()> {
    let enabled = User::factory().with_two_factor().create().await?;
    let disabled = User::factory().create().await?;

    app.post(REVEAL)
        .acting_as(&enabled)
        .with_session(confirmed())
        .json(json!({ "code": code(SECRET) }))
        .await
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_json(json!(RECOVERY_CODES));

    app.post(REVEAL)
        .acting_as(&disabled)
        .with_session(confirmed())
        .json(json!({ "code": code(SECRET) }))
        .await
        .assert_not_found();
    app.post(RECOVERY_CODES_URL)
        .acting_as(&disabled)
        .with_session(confirmed())
        .json(json!({ "code": code(SECRET) }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn managing_two_factor_needs_a_recently_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.get("/settings/security/two-factor/setup")
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");
    app.get("/settings/security/two-factor/setup")
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_status(423);
    for path in [REVEAL, RECOVERY_CODES_URL] {
        app.post(path)
            .acting_as(&user)
            .json(json!({ "code": code(SECRET) }))
            .await
            .assert_status(423);
    }

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");
    app.delete("/settings/security/two-factor")
        .acting_as(&user)
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_to("/confirm-password");
    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_to("/confirm-password");
    app.post("/settings/security/two-factor/recovery-codes")
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");

    let user = fresh(&user).await;
    assert!(user.has_two_factor());
    assert_eq!(
        user.two_factor_recovery_codes.as_deref(),
        Some(&RECOVERY_CODES.map(String::from).to_vec())
    );

    Ok(())
}

#[laravel::test]
async fn a_stale_disable_returns_to_the_referring_page_after_confirming(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.delete("/settings/security/two-factor")
        .acting_as(&user)
        .from("/settings/security")
        .await
        .assert_status(303)
        .assert_redirect_to("/confirm-password")
        .assert_session_has("confirm.intended", "/settings/security");
    assert!(fresh(&user).await.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn disabling_clears_every_two_factor_column(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user {
        two_factor_last_used_step: 42_i64
    })
    .await?;

    app.delete("/settings/security/two-factor")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(SECRET))])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.two_factor_disabled");

    let user = fresh(&user).await;
    assert!(user.two_factor_secret.is_none());
    assert!(user.two_factor_recovery_codes.is_none());
    assert!(user.two_factor_confirmed_at.is_none());
    assert!(user.two_factor_last_used_step.is_none());

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn regenerating_recovery_codes_replaces_the_old_ones(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;

    let response = app
        .post(RECOVERY_CODES_URL)
        .acting_as(&user)
        .with_session(confirmed())
        .json(json!({ "code": code(SECRET) }))
        .await;
    response.assert_ok().assert_header_contains("cache-control", "no-store");

    let codes = fresh(&user)
        .await
        .two_factor_recovery_codes
        .expect("recovery codes")
        .into_inner();
    assert_eq!(response.json(), json!(codes));
    assert_eq!(codes.len(), 8);
    assert!(codes.iter().all(|code| !RECOVERY_CODES.contains(&code.as_str())));

    let pending = start_login(&app, &user).await;
    answer(&app, &pending, "recovery_code", RECOVERY_CODES[0])
        .await
        .assert_invalid_messages(&[("recovery_code", "error.recovery_code_invalid")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_two_factor_login_stops_at_the_challenge(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    let pending = start_login(&app, &user).await;

    app.get(CHALLENGE)
        .with_cookies_from(&pending)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/TwoFactorChallenge");
    app.get(CHALLENGE).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_pending_login_grants_nothing(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let admin = User::factory().admin().with_two_factor().create().await?;

    let pending = start_login(&app, &admin).await;

    for path in ["/admin/posts", "/settings/profile", "/settings/security"] {
        app.get(path)
            .with_cookies_from(&pending)
            .await
            .assert_redirect_to("/login");
    }

    app.post(CHALLENGE)
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.two_factor_expired")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_valid_code_logs_in_on_a_new_session_and_lands_on_the_intended_page(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let admin = User::factory().admin().with_two_factor().create().await?;
    let session_cookie = laravel::config().session.cookie.clone();

    let visit = app.get("/admin/posts").await;
    visit.assert_redirect_to("/login");

    let pending = app
        .post("/login")
        .with_cookies_from(&visit)
        .form([("email", admin.email.as_str()), ("password", PASSWORD)])
        .await;
    pending.assert_redirect_to(CHALLENGE).assert_guest();

    let wrong = answer(&app, &pending, "code", &wrong_code(SECRET)).await;
    wrong
        .assert_redirect_back_with_errors(&["code"])
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
        .assert_guest();

    let success = answer(&app, &wrong, "code", &code(SECRET)).await;
    success
        .assert_redirect_to("/admin/posts")
        .assert_authenticated_as(&admin)
        .assert_session_present("auth.password_confirmed_at")
        .assert_session_missing("login.pending");

    let guest_id = visit.cookie(&session_cookie).expect("a session cookie");
    let pending_id = pending.cookie(&session_cookie).expect("a session cookie");
    let failed_id = wrong.cookie(&session_cookie).expect("a session cookie");
    let logged_in_id = success.cookie(&session_cookie).expect("a session cookie");
    assert_eq!(pending_id, failed_id);
    assert_ne!(guest_id, pending_id);
    assert_ne!(pending_id, logged_in_id);

    app.get("/settings/security")
        .with_cookies_from(&success)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn disabling_two_factor_during_the_challenge_ends_the_pending_login(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let mut user = User::factory().with_two_factor().create().await?;

    let pending = start_login(&app, &user).await;

    update!(user {
        two_factor_confirmed_at: None::<Timestamp>
    })
    .await?;

    answer(&app, &pending, "code", &code(SECRET))
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.two_factor_expired")
        .assert_session_missing("login.pending")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_member_lands_on_the_home_page_after_the_challenge(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let member = User::factory().with_two_factor().create().await?;

    let pending = start_login(&app, &member).await;

    answer(&app, &pending, "code", &code(SECRET))
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&member);

    Ok(())
}

#[laravel::test]
async fn a_code_works_only_once(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;

    let first = start_login(&app, &user).await;
    answer(&app, &first, "code", &code(SECRET))
        .await
        .assert_authenticated_as(&user);
    assert_eq!(fresh(&user).await.two_factor_last_used_step, Some(now_seconds() / 30));

    let second = start_login(&app, &user).await;
    answer(&app, &second, "code", &code(SECRET))
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
        .assert_guest();

    answer(&app, &second, "code", &code_at(SECRET, -30))
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_confirmation_code_cannot_be_reused_to_log_in(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_redirect();
    let user = fresh(&user).await;
    let secret = user.two_factor_secret.clone().expect("a pending secret").into_inner();
    let confirmation = code(&secret);

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .form([("code", confirmation.as_str())])
        .await
        .assert_redirect();

    let pending = start_login(&app, &user).await;
    answer(&app, &pending, "code", &confirmation)
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
        .assert_guest();

    app.travel(30.seconds());
    answer(&app, &pending, "code", &code(&secret))
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_pending_login_expires_after_five_minutes(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;

    let first = start_login(&app, &user).await;
    let second = start_login(&app, &user).await;

    app.travel(6.minutes());

    app.get(CHALLENGE)
        .with_cookies_from(&first)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.two_factor_expired")
        .assert_session_missing("login.pending");

    answer(&app, &second, "code", &code(SECRET))
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.two_factor_expired")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_logs_in_once_and_ignores_case_and_spaces(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    let pending = start_login(&app, &user).await;
    let success = answer(&app, &pending, "recovery_code", "  ABCDE-12345 ").await;
    success
        .assert_redirect_to("/")
        .assert_authenticated_as(&user)
        .assert_session_present("auth.password_confirmed_at");

    let after = fresh(&user).await;
    let codes = after.two_factor_recovery_codes.as_deref().expect("recovery codes");
    assert_eq!(codes.len(), 7);
    assert!(!codes.iter().any(|code| code == RECOVERY_CODES[0]));
    assert!(after.two_factor_last_used_step.is_none());

    app.get("/settings/security")
        .with_cookies_from(&success)
        .await
        .assert_inertia()
        .equals("two_factor.recovery_codes_remaining", 7);

    let again = start_login(&app, &user).await;
    answer(&app, &again, "recovery_code", RECOVERY_CODES[0])
        .await
        .assert_redirect_back_with_errors(&["recovery_code"])
        .assert_invalid_messages(&[("recovery_code", "error.recovery_code_invalid")])
        .assert_guest();

    answer(&app, &again, "recovery_code", "Fghij - 67890")
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_challenge_takes_exactly_one_kind_of_code(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;

    let pending = start_login(&app, &user).await;

    app.post(CHALLENGE)
        .with_cookies_from(&pending)
        .from(CHALLENGE)
        .form([("code", code(SECRET).as_str()), ("recovery_code", RECOVERY_CODES[0])])
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
        .assert_guest();
    app.post(CHALLENGE)
        .with_cookies_from(&pending)
        .from(CHALLENGE)
        .form([("code", "")])
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn five_wrong_codes_end_the_pending_login(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let wrong = wrong_code(SECRET);

    let mut last = start_login(&app, &user).await;
    for _ in 0..4 {
        let response = answer(&app, &last, "code", &wrong).await;
        response
            .assert_invalid_messages(&[("code", "error.two_factor_invalid")])
            .assert_session_missing_input("code");
        last = response;
    }

    let fifth = answer(&app, &last, "code", &wrong).await;
    fifth
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.two_factor_expired")
        .assert_session_missing("login.pending")
        .assert_guest();

    answer(&app, &fifth, "code", &code(SECRET))
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "error.two_factor_expired")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn failures_are_limited_across_fresh_logins(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let wrong = wrong_code(SECRET);

    let first = start_login(&app, &user).await;
    for _ in 0..4 {
        answer(&app, &first, "code", &wrong)
            .await
            .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
    }

    let second = start_login(&app, &user).await;
    answer(&app, &second, "code", &wrong)
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);

    answer(&app, &second, "code", &code(SECRET))
        .await
        .assert_invalid_messages(&[("code", "error.too_many_attempts")])
        .assert_session_missing_input("code")
        .assert_guest();
    answer(&app, &second, "recovery_code", RECOVERY_CODES[0])
        .await
        .assert_invalid_messages(&[("recovery_code", "error.too_many_attempts")])
        .assert_session_missing_input("recovery_code")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_per_user_cap_holds_across_ip_addresses(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let wrong = wrong_code(SECRET);
    let login = async |ip: [u8; 4]| {
        let response = app
            .post("/login")
            .with_ip(ip)
            .form([("email", user.email.as_str()), ("password", PASSWORD)])
            .await;
        response.assert_redirect_to(CHALLENGE);
        response
    };

    for octet in 1..=5 {
        let ip = [10, 0, 0, octet];
        let pending = login(ip).await;
        for _ in 0..4 {
            app.post(CHALLENGE)
                .with_ip(ip)
                .with_cookies_from(&pending)
                .from(CHALLENGE)
                .form([("code", wrong.as_str())])
                .await
                .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
        }
    }

    let ip = [10, 0, 0, 6];
    let pending = login(ip).await;
    app.post(CHALLENGE)
        .with_ip(ip)
        .with_cookies_from(&pending)
        .from(CHALLENGE)
        .form([("code", code(SECRET))])
        .await
        .assert_invalid_messages(&[("code", "error.too_many_attempts")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_eleventh_challenge_request_in_a_minute_is_throttled(app: Application) {
    for _ in 0..10 {
        app.post(CHALLENGE)
            .form([("code", "123456")])
            .await
            .assert_redirect_to("/login");
    }

    app.post(CHALLENGE)
        .form([("code", "123456")])
        .await
        .assert_too_many_requests();
}

async fn disable_with(app: &Application, user: &User, field: &str, value: &str) -> TestResponse {
    app.delete(DISABLE)
        .acting_as(user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([(field, value)])
        .await
}

async fn post_json(app: &Application, user: &User, path: &str, body: serde_json::Value) -> TestResponse {
    app.post(path)
        .acting_as(user)
        .with_session(confirmed())
        .json(body)
        .await
}

fn invalid_json(field: &str, key: &str) -> serde_json::Value {
    json!({ "message": key, "errors": { field: [key] } })
}

#[laravel::test]
async fn disabling_needs_the_second_factor_and_tells_the_owner(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user { locale: Language::En }).await?;
    let other = User::factory().with_two_factor().create().await?;
    let mail = mail::fake();

    app.delete(DISABLE)
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_required")]);
    disable_with(&app, &user, "code", &wrong_code(SECRET))
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
    assert!(fresh(&user).await.has_two_factor());
    mail.assert_nothing_sent();

    app.delete(DISABLE)
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_to("/settings/security")
        .assert_session_missing("errors");
    assert!(!fresh(&user).await.has_two_factor());
    assert!(fresh(&other).await.has_two_factor());

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 1);
    assert!(queued[0].has_to(&user.email) && !queued[0].has_to(&other.email));
    assert_eq!(queued[0].subject(), "Two-factor authentication was turned off");
    let text = queued[0].text().expect("the email has a text body");
    assert!(text.contains("Signing in now needs only your password"), "{text}");
    assert!(text.contains("/settings/security"), "{text}");

    Ok(())
}

#[laravel::test]
async fn cancelling_a_pending_setup_needs_no_code_and_sends_nothing(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user {
        two_factor_confirmed_at: None::<Timestamp>
    })
    .await?;
    let mail = mail::fake();

    app.delete(DISABLE)
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security")
        .assert_session_missing("errors");

    assert!(fresh(&user).await.two_factor_secret.is_none());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_code_works_once_across_settings_actions(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let code = code(SECRET);

    post_json(&app, &user, RECOVERY_CODES_URL, json!({ "code": code }))
        .await
        .assert_ok();
    let regenerated = fresh(&user).await.two_factor_recovery_codes.expect("codes");

    post_json(&app, &user, REVEAL, json!({ "code": code }))
        .await
        .assert_unprocessable()
        .assert_exact_json(invalid_json("code", "error.two_factor_invalid"));
    disable_with(&app, &user, "code", &code)
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
    post_json(&app, &user, RECOVERY_CODES_URL, json!({ "code": code }))
        .await
        .assert_unprocessable();

    let user = fresh(&user).await;
    assert!(user.has_two_factor());
    assert_eq!(
        user.two_factor_recovery_codes,
        Some(regenerated),
        "the replay changed nothing"
    );

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_unlocks_a_settings_action_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;
    let mail = mail::fake();

    let listed = post_json(&app, &user, REVEAL, json!({ "recovery_code": RECOVERY_CODES[0] })).await;
    listed.assert_ok();
    assert_eq!(listed.json(), json!(RECOVERY_CODES[1..]), "the used code is gone");

    post_json(&app, &user, REVEAL, json!({ "recovery_code": RECOVERY_CODES[0] }))
        .await
        .assert_unprocessable()
        .assert_exact_json(invalid_json("recovery_code", "error.recovery_code_invalid"));
    disable_with(&app, &user, "recovery_code", RECOVERY_CODES[0])
        .await
        .assert_invalid_messages(&[("recovery_code", "error.recovery_code_invalid")]);
    assert!(fresh(&user).await.has_two_factor());

    disable_with(&app, &user, "recovery_code", RECOVERY_CODES[1])
        .await
        .assert_session_missing("errors");
    assert!(!fresh(&user).await.has_two_factor());
    mail.assert_queued_times::<SecurityNotice>(1);

    Ok(())
}

#[laravel::test]
async fn viewing_and_regenerating_recovery_codes_need_the_second_factor(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let mail = mail::fake();

    post_json(&app, &user, REVEAL, json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(invalid_json("code", "error.two_factor_required"));
    post_json(&app, &user, REVEAL, json!({ "code": wrong_code(SECRET) }))
        .await
        .assert_exact_json(invalid_json("code", "error.two_factor_invalid"));
    post_json(&app, &user, RECOVERY_CODES_URL, json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(invalid_json("code", "error.two_factor_required"));
    assert_eq!(
        fresh(&user).await.two_factor_recovery_codes.as_deref(),
        Some(&RECOVERY_CODES.map(String::from).to_vec())
    );
    mail.assert_nothing_sent();

    let old_listing = app
        .get(RECOVERY_CODES_URL)
        .acting_as(&user)
        .with_session(confirmed())
        .header("accept", "application/json")
        .await;
    old_listing.assert_status(405);
    assert!(
        !old_listing.text().contains(RECOVERY_CODES[0]),
        "the old GET no longer lists codes"
    );

    post_json(&app, &user, RECOVERY_CODES_URL, json!({ "code": code(SECRET) }))
        .await
        .assert_ok();

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 1);
    assert!(queued[0].has_to(&user.email));
    assert_eq!(queued[0].subject(), "Kode pemulihan baru dibuat");
    let text = queued[0].text().expect("the email has a text body");
    assert!(text.contains("Kode pemulihan yang lama tidak berlaku lagi"), "{text}");
    assert!(!text.contains(RECOVERY_CODES[0]), "{text}");

    Ok(())
}

#[laravel::test]
async fn settings_actions_share_the_second_factor_throttle(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let wrong = wrong_code(SECRET);

    for _ in 0..5 {
        disable_with(&app, &user, "code", &wrong)
            .await
            .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
    }

    post_json(&app, &user, REVEAL, json!({ "code": code(SECRET) }))
        .await
        .assert_exact_json(invalid_json("code", "error.too_many_attempts"));
    post_json(&app, &user, REVEAL, json!({ "recovery_code": RECOVERY_CODES[0] }))
        .await
        .assert_exact_json(invalid_json("recovery_code", "error.too_many_attempts"));
    assert!(fresh(&user).await.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn login_guesses_count_against_settings_actions_too(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let wrong = wrong_code(SECRET);

    for octet in 1..=5 {
        let ip = [10, 0, 0, octet];
        let pending = app
            .post("/login")
            .with_ip(ip)
            .form([("email", user.email.as_str()), ("password", PASSWORD)])
            .await;
        for _ in 0..4 {
            app.post(CHALLENGE)
                .with_ip(ip)
                .with_cookies_from(&pending)
                .from(CHALLENGE)
                .form([("code", wrong.as_str())])
                .await
                .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);
        }
    }

    app.post(REVEAL)
        .with_ip([10, 0, 0, 6])
        .acting_as(&user)
        .with_session(confirmed())
        .json(json!({ "code": code(SECRET) }))
        .await
        .assert_exact_json(invalid_json("code", "error.too_many_attempts"));

    Ok(())
}

#[laravel::test]
async fn five_wrong_codes_in_an_hour_tell_the_owner_once(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    let mail = mail::fake();
    let wrong = wrong_code(SECRET);

    for _ in 0..4 {
        post_json(&app, &user, REVEAL, json!({ "code": wrong }))
            .await
            .assert_exact_json(invalid_json("code", "error.two_factor_invalid"));
    }
    mail.assert_nothing_sent();

    let pending = start_login(&app, &user).await;
    answer(&app, &pending, "code", &wrong)
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_invalid")]);

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 1, "login and settings failures count together");
    assert!(queued[0].has_to(&user.email));
    assert_eq!(queued[0].subject(), "Beberapa kode masuk yang salah dimasukkan");

    app.travel(2.minutes());
    for _ in 0..5 {
        post_json(&app, &user, REVEAL, json!({ "code": wrong }))
            .await
            .assert_unprocessable();
    }
    mail.assert_queued_times::<SecurityNotice>(1);

    Ok(())
}

#[laravel::test]
async fn enabling_two_factor_tells_the_owner_how_many_passkeys_skip_it(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user {
        two_factor_confirmed_at: None::<Timestamp>,
        locale: Language::En,
    })
    .await?;
    for name in ["Laptop", "Phone"] {
        app::models::Passkey::factory()
            .for_(app::models::Passkey::user, &user)
            .state(move |passkey, _| passkey.name(name))
            .create()
            .await?;
    }
    let mail = mail::fake();

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_back_without_errors();

    let queued = mail.queued::<SecurityNotice>();
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].subject(), "Two-factor authentication was turned on");
    let text = queued[0].text().expect("the email has a text body");
    assert!(text.contains("Your account has 2 passkey(s)"), "{text}");

    Ok(())
}

/// A setup confirmed in another tab after the security page loaded can't be "cancelled" without a
/// code. This is refused by the check made before the transaction; the re-check under the row lock
/// covers a confirmation landing between the two, which a sequential test can't produce.
#[laravel::test]
async fn a_setup_confirmed_elsewhere_cannot_be_cancelled_without_a_code(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user {
        two_factor_confirmed_at: None::<Timestamp>
    })
    .await?;
    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await;
    session.assert_authenticated_as(&user);

    app.post("/settings/security/two-factor/confirm")
        .with_cookies_from(&session)
        .from("/settings/security")
        .form([("code", code(SECRET))])
        .await
        .assert_redirect_back_without_errors();

    app.delete(DISABLE)
        .with_cookies_from(&session)
        .from("/settings/security")
        .await
        .assert_invalid_messages(&[("code", "error.two_factor_required")]);
    assert!(fresh(&user).await.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn enabling_and_disabling_two_factor_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.post(DISABLE)
            .acting_as(&user)
            .with_session(confirmed())
            .from("/settings/security")
            .await
            .assert_redirect();
    }
    app.post(DISABLE)
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .await
        .assert_too_many_requests();

    for _ in 0..10 {
        app.delete(DISABLE)
            .acting_as(&user)
            .with_session(confirmed())
            .from("/settings/security")
            .await
            .assert_redirect();
    }
    app.delete(DISABLE)
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .await
        .assert_too_many_requests();

    Ok(())
}

const RESTORE_PENDING: &str = "error.two_factor_restore_pending";

/// The attacker's flow: with the password and a session on an account without two-factor, change
/// the email, then enrol their own authenticator, which a restore wouldn't remove. The enrolment
/// is refused while the owner can still undo the email change.
#[laravel::test]
async fn two_factor_cannot_be_enabled_while_an_email_change_can_be_undone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", PASSWORD)])
        .await;
    session.assert_authenticated_as(&user);
    let mail = mail::fake();

    let changed = app
        .patch("/settings/profile")
        .with_cookies_from(&session)
        .from("/settings/profile")
        .form([
            ("name", "Name"),
            ("email", "attacker@example.test"),
            ("current_password", PASSWORD),
        ])
        .await;
    changed.assert_redirect_back_without_errors();

    app.post("/settings/security/two-factor")
        .with_cookies_from(&changed)
        .from("/settings/security")
        .await
        .assert_invalid_messages(&[("two_factor", RESTORE_PENDING)]);
    assert!(fresh(&user).await.two_factor_secret.is_none());
    mail.assert_queued_times::<SecurityNotice>(1);

    Ok(())
}

#[laravel::test]
async fn a_pending_setup_cannot_be_confirmed_while_an_email_change_can_be_undone(
    app: Application,
) -> laravel::Result<()> {
    app.freeze_time();
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user {
        two_factor_confirmed_at: None::<Timestamp>
    })
    .await?;
    email_restores::issue(user.id, "previous@example.test").await?;

    app.post("/settings/security/two-factor/confirm")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .form([("code", code(SECRET))])
        .await
        .assert_invalid_messages(&[("code", RESTORE_PENDING)]);
    assert!(!fresh(&user).await.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn recovery_codes_cannot_be_regenerated_while_an_email_change_can_be_undone(
    app: Application,
) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().with_two_factor().create().await?;
    email_restores::issue(user.id, "previous@example.test").await?;

    post_json(&app, &user, RECOVERY_CODES_URL, json!({ "code": code(SECRET) }))
        .await
        .assert_unprocessable()
        .assert_exact_json(invalid_json("code", RESTORE_PENDING));

    let user = fresh(&user).await;
    assert_eq!(
        user.two_factor_recovery_codes.as_deref(),
        Some(&RECOVERY_CODES.map(String::from).to_vec())
    );
    assert!(
        user.two_factor_last_used_step.is_none(),
        "the refused request didn't use the code"
    );

    Ok(())
}
