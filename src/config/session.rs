use laravel::config::session::Session;
use laravel::config::{self, Env};
use laravel::lottery::Lottery;

// Expired rows only need pruning occasionally, and every draw that wins is a DELETE on the
// sessions table, so draw 1 in 200 requests instead of the default 2 in 100.
#[config::section]
fn session(env: &Env) -> Session {
    Session {
        lottery: Lottery::odds(1, 200),
        ..Session::from_env(env)
    }
}
