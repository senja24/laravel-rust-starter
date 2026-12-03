use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::admin::{categories, dashboard, posts, tags, users};
use crate::http::handlers::settings::{
    passkey_options, passkeys, password, profile, security, two_factor_authentication, two_factor_confirmations,
    two_factor_recovery_code_reveals, two_factor_recovery_codes, two_factor_setup,
};
use crate::http::handlers::{
    blog, email_restores, locales, passkey_login_options, passkey_logins, password_confirmations, password_reset_links,
    password_resets, registrations, sessions, two_factor_challenges, welcome,
};
use crate::http::middleware::ensure_admin_area::ensure_admin_area;
use crate::http::middleware::lazy_session::lazy_session;
use crate::http::middleware::password_confirmed::password_confirmed;

pub fn routes(route: &mut Router) {
    route.middleware(lazy_session).group(|route| {
        route.get("/", welcome::show);
        route.get("/blog", blog::index);
        route.get("/blog/{post:slug}", blog::show);
    });
    route.post("/locale", locales::store);
    route
        .get("/email-restore/{token}", email_restores::show)
        .middleware(Throttle::per_minute(30).bucket("email-restore-page"));
    route
        .post("/email-restore/{token}", email_restores::store)
        .middleware(Throttle::per_minute(6).bucket("email-restore"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(10));
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("register"));
        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(5).bucket("forgot"));
        route.get("/reset-password/{token}", password_resets::create);
        route
            .post("/reset-password", password_resets::store)
            .middleware(Throttle::per_minute(10).bucket("reset"));
        route.get("/two-factor-challenge", two_factor_challenges::create);
        route
            .post("/two-factor-challenge", two_factor_challenges::store)
            .middleware(Throttle::per_minute(10).bucket("2fa"));
        route
            .post("/passkeys/login/options", passkey_login_options::store)
            .middleware(Throttle::per_minute(10).bucket("passkey-options"));
        route
            .post("/passkeys/login", passkey_logins::store)
            .middleware(Throttle::per_minute(10).bucket("passkey-login"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/confirm-password", password_confirmations::create);
        route
            .post("/confirm-password", password_confirmations::store)
            .middleware(Throttle::per_minute(6).bucket("confirm"));

        route.prefix("/settings").group(|route| {
            route.get("/", async || redirect!(profile::edit));
            route.get("/profile", profile::edit);
            route
                .patch("/profile", profile::update)
                .middleware(Throttle::per_minute(6).bucket("profile"));
            route
                .delete("/profile", profile::destroy)
                .middleware(Throttle::per_minute(5).bucket("delete-account"));
            route
                .put("/password", password::update)
                .middleware(Throttle::per_minute(6).bucket("password"));
            route.get("/appearance", async || {
                inertia::render("Settings/Appearance", props! {})
            });
            route.get("/security", security::edit).middleware(password_confirmed);
            route
                .prefix("/security/two-factor")
                .middleware(password_confirmed)
                .group(|route| {
                    route
                        .post("/", two_factor_authentication::store)
                        .middleware(Throttle::per_minute(6).bucket("2fa-setup"));
                    route
                        .delete("/", two_factor_authentication::destroy)
                        .middleware(Throttle::per_minute(10).bucket("2fa-disable"));
                    route.get("/setup", two_factor_setup::show);
                    route
                        .post("/confirm", two_factor_confirmations::store)
                        .middleware(Throttle::per_minute(5).bucket("2fa-confirm"));
                    route.post("/recovery-codes/reveal", two_factor_recovery_code_reveals::store);
                    route.post("/recovery-codes", two_factor_recovery_codes::store);
                });
            route
                .prefix("/security/passkeys")
                .middleware(password_confirmed)
                .group(|route| {
                    route
                        .post("/options", passkey_options::store)
                        .middleware(Throttle::per_minute(10).bucket("passkey-reg"));
                    route
                        .post("/", passkeys::store)
                        .middleware(Throttle::per_minute(10).bucket("passkey-reg"));
                    route.delete("/{passkey}", passkeys::destroy);
                });
        });

        route.prefix("/admin").middleware(ensure_admin_area).group(|route| {
            route.get("/", dashboard::show);
            resource!(posts).middleware_for([Action::Store, Action::Update], LimitUploads::megabytes(3));
            resource!(posts::published).single();
            resource!(categories).except([Action::Create, Action::Show, Action::Edit]);
            resource!(tags).except([Action::Create, Action::Show, Action::Edit]);
            resource!(users)
                .except([Action::Create, Action::Store, Action::Show])
                .middleware_for([Action::Update, Action::Destroy], password_confirmed);
            resource!(users::two_factor)
                .single()
                .middleware(password_confirmed)
                .middleware(Throttle::per_minute(6).bucket("admin-2fa-reset"));
        });
    });

    route.fallback(async || laravel::abort(404));
}
