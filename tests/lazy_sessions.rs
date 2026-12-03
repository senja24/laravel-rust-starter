use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

fn with_database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test(app = with_database_sessions)]
async fn guests_on_public_pages_do_not_get_a_session_row(app: Application) {
    for path in ["/", "/blog"] {
        app.get(path)
            .header("user-agent", "lazy-public-guest")
            .await
            .assert_ok();
    }
    app.assert_database_missing("sessions", json!({ "user_agent": "lazy-public-guest" }))
        .await;

    // Positive control: proves these tests run against the database driver, and that a page
    // with a form still stores the session its CSRF token lives in.
    app.get("/login")
        .header("user-agent", "lazy-login-guest")
        .await
        .assert_ok();
    app.assert_database_has("sessions", json!({ "user_agent": "lazy-login-guest" }))
        .await;
}

#[laravel::test(app = with_database_sessions)]
async fn a_failed_form_on_a_guest_still_stores_its_flash(app: Application) {
    app.post("/login")
        .header("user-agent", "lazy-flash-guest")
        .header("sec-fetch-site", "same-origin")
        .form([("email", "nobody@example.test"), ("password", "wrong-password")])
        .await
        .assert_redirect();
    app.assert_database_has("sessions", json!({ "user_agent": "lazy-flash-guest" }))
        .await;
}

#[laravel::test(app = with_database_sessions)]
async fn logging_in_stores_the_session_with_database_sessions(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        email: "lazy-login@example.test",
        password: "password",
    })
    .await?;

    let response = app
        .post("/login")
        .header("user-agent", "lazy-login-user")
        .header("sec-fetch-site", "same-origin")
        .form([("email", "lazy-login@example.test"), ("password", "password")])
        .await;
    response.assert_redirect().assert_authenticated();
    app.assert_database_has("sessions", json!({ "user_agent": "lazy-login-user" }))
        .await;

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .has("auth.user");

    Ok(())
}

#[laravel::test(app = with_database_sessions)]
async fn a_cross_site_post_without_a_token_is_still_rejected_after_a_lazy_page(app: Application) {
    let visit = app.get("/").header("user-agent", "lazy-csrf-guest").await;

    app.post("/locale")
        .with_cookies_from(&visit)
        .header("sec-fetch-site", "cross-site")
        .form([("locale", "en")])
        .await
        .assert_status(419);

    app.post("/locale")
        .with_cookies_from(&visit)
        .header("sec-fetch-site", "same-origin")
        .form([("locale", "en")])
        .await
        .assert_redirect();
}

#[laravel::test(app = with_database_sessions)]
async fn the_locale_switch_from_a_lazy_page_goes_back_to_that_page(app: Application) {
    let visit = app.get("/blog").header("user-agent", "lazy-back-guest").await;

    app.post("/locale")
        .with_cookies_from(&visit)
        .from("/blog")
        .header("sec-fetch-site", "same-origin")
        .form([("locale", "en")])
        .await
        .assert_redirect_to("/blog");
}
