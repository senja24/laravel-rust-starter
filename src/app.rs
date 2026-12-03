use laravel::config::session::Driver;
use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::support::passkeys;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            if app.config().session.driver == Driver::Cookie {
                tracing::warn!(
                    "SESSION_DRIVER=cookie keeps passkey challenges and the pending 2FA login attempt counter in a replayable cookie; use database or redis"
                );
            }

            app.singleton(async |app| passkeys::webauthn(app.config()));
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["token", "code", "recovery_code"]);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // The browser writes the appearance cookie from JavaScript, so it is sent unencrypted.
            middleware.replace(EncryptCookies::except(["appearance"]));
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
