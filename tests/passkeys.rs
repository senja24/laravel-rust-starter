use std::fmt;
use std::future::IntoFuture;
use std::sync::{Arc, Mutex};

use app::models::{Passkey, User};
use app::support::passkeys::{encode_id, intended_path};
use laravel::db::{self, col, values};
use laravel::model::create;
use laravel::str::{self, Uuid};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use tracing::field::{Field, Visit};
use tracing::instrument::WithSubscriber;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

const OPTIONS: &str = "/settings/security/passkeys/options";
const STORE: &str = "/settings/security/passkeys";
const LOGIN_OPTIONS: &str = "/passkeys/login/options";
const LOGIN: &str = "/passkeys/login";

fn now_seconds() -> i64 {
    laravel::now().timestamp().as_second()
}

fn confirmed() -> serde_json::Value {
    json!({ "auth": { "password_confirmed_at": now_seconds() } })
}

fn failure(key: &str) -> serde_json::Value {
    json!({ "message": key, "errors": { "passkey": [key] } })
}

/// Rows are inserted with a placeholder credential: tests never deserialize a stored passkey.
async fn passkey_for(user: &User, credential_id: &str) -> Passkey {
    let credential_id = credential_id.to_owned();

    Passkey::factory()
        .for_(Passkey::user, user)
        .state(move |passkey, _| passkey.name("Laptop").credential_id(credential_id.clone()))
        .create()
        .await
        .expect("the passkey is stored")
}

async fn give_handle(user: &User) -> Uuid {
    let handle = str::uuid();
    db::table("users")
        .filter(col("id").eq(user.id))
        .update(values! { passkey_user_handle: handle })
        .await
        .expect("the handle is stored");

    handle
}

async fn handle_of(user: &User) -> Option<Uuid> {
    db::table("users")
        .filter(col("id").eq(user.id))
        .value::<Option<Uuid>>("passkey_user_handle")
        .await
        .expect("the handle reads")
        .flatten()
}

/// Structurally valid, cryptographically meaningless assertion JSON.
fn assertion(credential_id: &str, user_handle: &[u8]) -> serde_json::Value {
    json!({
        "id": credential_id,
        "rawId": credential_id,
        "type": "public-key",
        "response": {
            "authenticatorData": "AAAA",
            "clientDataJSON": "e30",
            "signature": "AAAA",
            "userHandle": encode_id(user_handle),
        },
        "clientExtensionResults": {},
    })
}

/// Structurally valid, cryptographically meaningless attestation JSON.
fn attestation() -> serde_json::Value {
    json!({
        "id": "AQID",
        "rawId": "AQID",
        "type": "public-key",
        "response": { "attestationObject": "AQID", "clientDataJSON": "e30" },
    })
}

/// The messages logged while a request runs. Login refusals share one response, so the log is the
/// only place that tells which check refused.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<String>>>);

impl Logs {
    async fn capture(request: TestRequest) -> (TestResponse, Vec<String>) {
        let logs = Self::default();
        let response = request.into_future().with_subscriber(logs.clone()).await;
        let messages = logs.0.lock().expect("the log lock").clone();

        (response, messages)
    }
}

struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl Subscriber for Logs {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut message = Message(String::new());
        event.record(&mut message);
        self.0.lock().expect("the log lock").push(message.0);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

const NO_CHALLENGE: &str = "Passkey login without a pending challenge";
const FOREIGN_HANDLE: &str = "Passkey login user handle does not belong to the credential's owner";
/// The placeholder credential is the first thing refused once the challenge and the owner pass.
const PAST_THE_CHECKS: &str = "Passkey login stored credential unreadable";

async fn registration_options(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post(OPTIONS)
        .acting_as(user)
        .with_session(confirmed())
        .json(json!({}))
        .await;
    response.assert_ok().assert_session_present("passkey.register");

    response
}

#[laravel::test]
async fn managing_passkeys_needs_a_recently_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let passkey = passkey_for(&user, "AQID").await;

    app.post(OPTIONS)
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(423)
        .assert_session_missing("passkey.register");
    app.post(STORE)
        .acting_as(&user)
        .json(json!({ "name": "Laptop", "credential": {} }))
        .await
        .assert_status(423);
    app.delete(format!("{STORE}/{}", passkey.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");
    app.assert_model_exists(&passkey).await;

    Ok(())
}

#[laravel::test]
async fn registration_options_ask_for_a_verified_discoverable_passkey(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    // One id per base64url remainder (3, 2 and 1 trailing bytes), so a codec slip shows up here...
    let owned = ["AQID", "-_8", "_w"];
    for id in owned {
        passkey_for(&user, id).await;
    }
    passkey_for(&other, "BAUG").await;

    let json = registration_options(&app, &user).await.json();
    let options = &json["publicKey"];

    assert_eq!(options["authenticatorSelection"]["residentKey"], json!("required"));
    assert_eq!(options["authenticatorSelection"]["requireResidentKey"], json!(true));
    assert_eq!(options["authenticatorSelection"]["userVerification"], json!("required"));

    let mut excluded: Vec<&str> = options["excludeCredentials"]
        .as_array()
        .expect("an exclude list")
        .iter()
        .map(|credential| credential["id"].as_str().expect("a credential id"))
        .collect();
    excluded.sort_unstable();
    let mut expected = owned.to_vec();
    expected.sort_unstable();
    assert_eq!(excluded, expected);

    let handle = handle_of(&user).await.expect("a user handle was created");
    assert_eq!(options["user"]["id"], json!(encode_id(handle.as_bytes())));
    assert_eq!(handle_of(&other).await, None);

    registration_options(&app, &user).await;
    assert_eq!(handle_of(&user).await, Some(handle), "the handle is stable");

    Ok(())
}

#[laravel::test]
async fn an_account_holds_at_most_ten_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for index in 0..10 {
        passkey_for(&user, &format!("cred{index}")).await;
    }

    app.post(OPTIONS)
        .acting_as(&user)
        .with_session(confirmed())
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_exact_json(failure("error.passkey_limit"))
        .assert_session_missing("passkey.register");

    Ok(())
}

/// With a live challenge this body fails on its name, so `error.passkey_failed` proves the missing one.
#[laravel::test]
async fn storing_without_a_pending_registration_fails(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(STORE)
        .acting_as(&user)
        .with_session(confirmed())
        .json(json!({ "name": "", "credential": attestation() }))
        .await
        .assert_unprocessable()
        .assert_exact_json(failure("error.passkey_failed"));
    app.assert_database_count("passkeys", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_garbage_attestation_fails_and_uses_up_the_challenge(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let options = registration_options(&app, &user).await;

    app.post(STORE)
        .acting_as(&user)
        .with_cookies_from(&options)
        .with_session(confirmed())
        .json(json!({ "name": "Laptop", "credential": { "id": "AQID", "rawId": "AQID", "type": "public-key" } }))
        .await
        .assert_unprocessable()
        .assert_exact_json(failure("error.passkey_failed"))
        .assert_session_missing("passkey.register");
    app.assert_database_count("passkeys", 0).await;

    Ok(())
}

async fn store_after(app: &Application, user: &User, options: &TestResponse, body: serde_json::Value) -> TestResponse {
    app.post(STORE)
        .acting_as(user)
        .with_cookies_from(options)
        .with_session(confirmed())
        .json(body)
        .await
}

/// The name is checked after the challenge, so a name error proves the challenge was still valid.
#[laravel::test]
async fn a_registration_challenge_expires_after_five_minutes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let options = registration_options(&app, &user).await;
    app.travel(4.minutes());
    store_after(
        &app,
        &user,
        &options,
        json!({ "name": "", "credential": attestation() }),
    )
    .await
    .assert_unprocessable()
    .assert_exact_json(json!({ "message": "error.passkey_name", "errors": { "name": ["error.passkey_name"] } }));

    let options = registration_options(&app, &user).await;
    app.travel(6.minutes());
    store_after(
        &app,
        &user,
        &options,
        json!({ "name": "", "credential": attestation() }),
    )
    .await
    .assert_unprocessable()
    .assert_exact_json(failure("error.passkey_failed"))
    .assert_session_missing("passkey.register");

    Ok(())
}

#[laravel::test]
async fn a_passkey_needs_a_name_of_at_most_a_hundred_characters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for name in [String::new(), "   ".to_owned(), "x".repeat(101)] {
        let options = registration_options(&app, &user).await;

        store_after(
            &app,
            &user,
            &options,
            json!({ "name": name, "credential": attestation() }),
        )
        .await
        .assert_unprocessable()
        .assert_exact_json(json!({ "message": "error.passkey_name", "errors": { "name": ["error.passkey_name"] } }));
    }

    let options = registration_options(&app, &user).await;
    store_after(
        &app,
        &user,
        &options,
        json!({ "name": "x".repeat(100), "credential": attestation() }),
    )
    .await
    .assert_exact_json(failure("error.passkey_failed"));

    Ok(())
}

#[laravel::test]
async fn storing_rechecks_the_cap_before_verifying(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for index in 0..9 {
        passkey_for(&user, &format!("cred{index}")).await;
    }
    let options = registration_options(&app, &user).await;
    passkey_for(&user, "cred9").await;

    store_after(
        &app,
        &user,
        &options,
        json!({ "name": "Laptop", "credential": attestation() }),
    )
    .await
    .assert_unprocessable()
    .assert_exact_json(failure("error.passkey_limit"));
    app.assert_database_count("passkeys", 10).await;

    Ok(())
}

#[laravel::test]
async fn login_options_start_a_usernameless_modal_ceremony(app: Application) -> laravel::Result<()> {
    let response = app.post(LOGIN_OPTIONS).json(json!({})).await;

    response.assert_ok().assert_session_present("passkey.login");
    let json = response.json();
    assert!(json.get("mediation").is_none(), "no conditional mediation: {json}");
    assert_eq!(json["publicKey"]["userVerification"], json!("required"));
    assert!(
        json["publicKey"]["allowCredentials"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "no credentials are listed: {json}"
    );

    Ok(())
}

#[laravel::test]
async fn a_garbage_assertion_fails_and_uses_up_the_challenge(app: Application) -> laravel::Result<()> {
    let options = app.post(LOGIN_OPTIONS).json(json!({})).await;

    app.post(LOGIN)
        .with_cookies_from(&options)
        .json(json!({ "id": "nope", "response": {} }))
        .await
        .assert_unprocessable()
        .assert_exact_json(failure("error.passkey_failed"))
        .assert_guest()
        .assert_session_missing("passkey.login");

    Ok(())
}

#[laravel::test]
async fn logging_in_without_or_after_an_expired_challenge_fails(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let handle = give_handle(&user).await;
    passkey_for(&user, "AQID").await;

    let (response, logs) = Logs::capture(app.post(LOGIN).json(assertion("AQID", handle.as_bytes()))).await;
    response
        .assert_unprocessable()
        .assert_exact_json(failure("error.passkey_failed"))
        .assert_guest();
    assert!(logs.iter().any(|message| message == NO_CHALLENGE), "{logs:?}");

    let options = app.post(LOGIN_OPTIONS).json(json!({})).await;
    app.travel(4.minutes());
    let (response, logs) = Logs::capture(
        app.post(LOGIN)
            .with_cookies_from(&options)
            .json(assertion("AQID", handle.as_bytes())),
    )
    .await;
    response.assert_unprocessable().assert_guest();
    assert!(logs.iter().any(|message| message == PAST_THE_CHECKS), "{logs:?}");

    let options = app.post(LOGIN_OPTIONS).json(json!({})).await;
    app.travel(6.minutes());
    let (response, logs) = Logs::capture(
        app.post(LOGIN)
            .with_cookies_from(&options)
            .json(assertion("AQID", handle.as_bytes())),
    )
    .await;
    response
        .assert_unprocessable()
        .assert_guest()
        .assert_session_missing("passkey.login");
    assert!(logs.iter().any(|message| message == NO_CHALLENGE), "{logs:?}");

    Ok(())
}

#[laravel::test]
async fn a_user_handle_of_another_account_is_refused(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let owner_handle = give_handle(&owner).await;
    let intruder_handle = give_handle(&intruder).await;
    passkey_for(&owner, "AQID").await;

    let options = app.post(LOGIN_OPTIONS).json(json!({})).await;
    let (response, logs) = Logs::capture(
        app.post(LOGIN)
            .with_cookies_from(&options)
            .json(assertion("AQID", intruder_handle.as_bytes())),
    )
    .await;
    response
        .assert_unprocessable()
        .assert_exact_json(failure("error.passkey_failed"))
        .assert_guest();
    assert!(logs.iter().any(|message| message == FOREIGN_HANDLE), "{logs:?}");

    let options = app.post(LOGIN_OPTIONS).json(json!({})).await;
    let (response, logs) = Logs::capture(
        app.post(LOGIN)
            .with_cookies_from(&options)
            .json(assertion("AQID", owner_handle.as_bytes())),
    )
    .await;
    response.assert_unprocessable().assert_guest();
    assert!(logs.iter().any(|message| message == PAST_THE_CHECKS), "{logs:?}");

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_remove_a_passkey(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let passkey = passkey_for(&owner, "AQID").await;
    let path = format!("{STORE}/{}", passkey.id);

    app.delete(&path)
        .acting_as(&other)
        .with_session(confirmed())
        .await
        .assert_not_found();
    app.assert_model_exists(&passkey).await;

    app.delete(&path)
        .acting_as(&owner)
        .with_session(confirmed())
        .from("/settings/security")
        .await
        .assert_redirect_to("/settings/security");
    app.assert_database_missing("passkeys", json!({ "id": passkey.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_security_page_lists_passkeys_without_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let passkey = passkey_for(&user, "AQID").await;
    passkey_for(&User::factory().create().await?, "BAUG").await;

    app.get("/settings/security")
        .acting_as(&user)
        .with_session(confirmed())
        .await
        .assert_inertia()
        .component("Settings/Security")
        .has_count("passkeys", 1)
        .equals("passkeys.0.id", passkey.id)
        .equals("passkeys.0.name", "Laptop")
        .equals("passkeys.0.last_used_at", serde_json::Value::Null)
        .has("passkeys.0.created_at")
        .missing("passkeys.0.credential")
        .missing("passkeys.0.credential_id")
        .missing("passkeys.0.sign_count")
        .missing("passkeys.0.user_id");

    Ok(())
}

#[laravel::test]
async fn deleting_the_account_removes_its_passkeys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    passkey_for(&user, "AQID").await;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/");
    app.assert_model_missing(&user).await;
    app.assert_database_count("passkeys", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_credential_id_belongs_to_one_account_only(_app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    passkey_for(&first, "AQID").await;

    let duplicate = create!(Passkey {
        user_id: second.id,
        name: "Stolen",
        credential_id: "AQID",
        credential: (json!({ "placeholder": true })),
    })
    .await;

    assert!(duplicate.is_err_and(|error| db::is_unique_violation(&error)));

    Ok(())
}

#[test]
fn only_same_origin_paths_are_intended_redirects() {
    let origin = "http://localhost:8000";

    assert_eq!(
        intended_path("http://localhost:8000/admin/posts/5/edit?tab=seo", origin).as_deref(),
        Some("/admin/posts/5/edit?tab=seo")
    );
    assert_eq!(intended_path("http://evil.test/admin", origin), None);
    assert_eq!(intended_path("http://localhost:8000.evil.test/admin", origin), None);
    assert_eq!(intended_path("http://localhost:8000//evil.test", origin), None);
    assert_eq!(intended_path("/admin/posts", origin), None);
}
