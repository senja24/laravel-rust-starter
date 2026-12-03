use laravel::config::cache::StoreConfig;
use laravel::config::session::Driver;
use laravel::cookie::EncryptCookies;
use laravel::db::DatabaseManager;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::proxies::Proxies;
use crate::http::middleware::lazy_session::note_session_cookie;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;
use crate::support::passkeys;
use crate::support::session_store::LazyDatabaseStore;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            if app.config().session.driver == Driver::Database {
                app.sessions().extend("database", |app| async move {
                    let config = &app.config().session;

                    Ok(LazyDatabaseStore::new(
                        app.resolve::<DatabaseManager>().await?,
                        config.connection.clone(),
                        config.table.clone(),
                    ))
                });
            }

            app.singleton(async |app| passkeys::webauthn(app.config()));
        })
        // Startup warnings run at boot, once logging is set up; `with_services` runs before it.
        .booted(async |app| {
            let config = app.config();

            if config.session.driver == Driver::Cookie {
                tracing::warn!(
                    "SESSION_DRIVER=cookie keeps passkey challenges and the pending 2FA login attempt counter in a replayable cookie; use database or redis"
                );
            }

            let cache_joins_transactions = match config.cache.stores.get(&config.cache.default) {
                Some(StoreConfig::Database(store)) => store
                    .connection
                    .as_ref()
                    .is_none_or(|connection| *connection == config.database.default),
                _ => false,
            };

            if !cache_joins_transactions {
                tracing::warn!(
                    "CACHE_STORE is not the database store on the default connection: email-restore links, passkey challenge nonces and two-factor counters then live outside the account's database transactions, so a rolled-back change can leave a link or counter behind and two requests can race on them; use the database store"
                );
            }

            Ok(())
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
        .with_middleware(|middleware, config| {
            // Always an explicit list, never the framework's default, which trusts every proxy on
            // Laravel Cloud.
            let proxies: Vec<&str> = config
                .section::<Proxies>()
                .trusted
                .iter()
                .map(|proxy| proxy.trim())
                .filter(|proxy| !proxy.is_empty())
                .collect();

            if let Err(error) = middleware.try_trust_proxies(&proxies) {
                tracing::error!("TRUSTED_PROXIES is invalid, so no proxy is trusted: {error}");
                middleware.trust_proxies(Vec::<&str>::new());
            }

            // The browser writes the appearance cookie from JavaScript, so it is sent unencrypted.
            middleware.replace(EncryptCookies::except(["appearance"]));
            middleware.web(|web| {
                web.prepend(note_session_cookie);
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
