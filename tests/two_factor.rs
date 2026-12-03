use app::models::{TWO_FACTOR_TEST_RECOVERY_CODES as RECOVERY_CODES, TWO_FACTOR_TEST_SECRET as SECRET, User};
use app::support::now_seconds;
use laravel::db::{self, col};
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use totp_rs::{Algorithm, Builder, Secret, Totp};

const PASSWORD: &str = "password";
const CHALLENGE: &str = "/two-factor-challenge";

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

    app.get("/settings/security/two-factor/recovery-codes")
        .acting_as(&enabled)
        .with_session(confirmed())
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_json(json!(RECOVERY_CODES));

    app.get("/settings/security/two-factor/recovery-codes")
        .acting_as(&disabled)
        .with_session(confirmed())
        .header("accept", "application/json")
        .await
        .assert_not_found();
    app.post("/settings/security/two-factor/recovery-codes")
        .acting_as(&disabled)
        .with_session(confirmed())
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn managing_two_factor_needs_a_recently_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    for path in [
        "/settings/security/two-factor/setup",
        "/settings/security/two-factor/recovery-codes",
    ] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_redirect_to("/confirm-password");
        app.get(path)
            .acting_as(&user)
            .header("accept", "application/json")
            .await
            .assert_status(423);
    }

    app.post("/settings/security/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");
    app.delete("/settings/security/two-factor")
        .acting_as(&user)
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

    app.post("/settings/security/two-factor/recovery-codes")
        .acting_as(&user)
        .with_session(confirmed())
        .from("/settings/security")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "toast.recovery_codes_regenerated");

    let codes = fresh(&user)
        .await
        .two_factor_recovery_codes
        .expect("recovery codes")
        .into_inner();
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
