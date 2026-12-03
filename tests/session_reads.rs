use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::db;
use laravel::testing::prelude::*;

fn with_database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

// This file holds a single test on purpose: the query listener is process-wide, so another test
// running in parallel in the same binary would add its own session statements to the count.
#[laravel::test(app = with_database_sessions)]
async fn a_request_without_a_session_cookie_does_not_query_the_sessions_table(app: Application) {
    // Each request has a 2 in 100 chance of deleting expired sessions, cookie or not, which would
    // add a statement this test isn't about.
    laravel::lottery::Lottery::always_lose();

    let session_statements = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&session_statements);
    db::listen(move |query| {
        if query.sql.contains("\"sessions\"") {
            counter.fetch_add(1, Ordering::SeqCst);
        }
    });

    for path in ["/", "/blog"] {
        app.get(path).await.assert_ok();
    }
    assert_eq!(
        session_statements.load(Ordering::SeqCst),
        0,
        "a cookieless GET on a public page should run no session statement"
    );

    // Positive control: a page with a form still reads and stores its session, and a request
    // that sends the session cookie back is looked up as before.
    let login = app.get("/login").await;
    login.assert_ok();
    let after_login_page = session_statements.load(Ordering::SeqCst);
    assert!(after_login_page > 0, "the login page should still store its session");

    app.get("/").with_cookies_from(&login).await.assert_ok();
    assert!(
        session_statements.load(Ordering::SeqCst) > after_login_page,
        "a request carrying the session cookie should still read its session"
    );
}
