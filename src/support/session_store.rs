use std::sync::Arc;
use std::time::Duration;

use laravel::context;
use laravel::db::{self, Builder, DatabaseManager, Value, col, values};
use laravel::session::{Identity, SessionStore, Write};
use serde_json::Value as Json;

/// Set by `lazy_session` on public read-only routes: a guest's session is only stored once it
/// holds something beyond the framework's own bookkeeping.
pub const LAZY: &str = "session.lazy";

/// Set by `note_session_cookie` before the session starts, when the request carries no session
/// cookie at all: the framework then makes up a fresh random ID that no row can have.
pub const NO_COOKIE: &str = "session.no_cookie";

/// Keys the framework adds to every session, so a session holding only these has nothing to keep.
const BOOKKEEPING: [&str; 3] = ["_token", "_previous", "_flash"];

/// The `database` session driver, minus the writes that only store bookkeeping for a guest on a
/// route marked with `lazy_session`. Reads, existing sessions, logins, flashes, and every other
/// route behave exactly like the built-in driver.
pub struct LazyDatabaseStore {
    database: Arc<DatabaseManager>,
    connection: Option<String>,
    table: String,
}

impl LazyDatabaseStore {
    pub fn new(database: Arc<DatabaseManager>, connection: Option<String>, table: String) -> Self {
        Self {
            database,
            connection,
            table,
        }
    }

    fn sessions(&self) -> laravel::Result<Builder> {
        let connection = match &self.connection {
            Some(name) => self.database.connection(name)?,
            None => self.database.default_connection()?,
        };

        Ok(connection.table(self.table.as_str()))
    }
}

/// Whether the write would store nothing a later request needs: a new session without a user,
/// on a lazy route, whose plain JSON payload holds only bookkeeping. Anything else, including a
/// payload it can't read, is stored.
fn is_empty_guest(payload: &str, identity: &Identity, write: Write) -> bool {
    write == Write::New
        && identity.user_id().is_none()
        && context::get_hidden::<bool>(LAZY).unwrap_or(false)
        && serde_json::from_str::<serde_json::Map<String, Json>>(payload)
            .is_ok_and(|attributes| attributes.keys().all(|key| BOOKKEEPING.contains(&key.as_str())))
}

fn idle_since(lifetime: Duration) -> impl Into<Value<'static>> {
    laravel::now()
        .timestamp()
        .checked_sub(lifetime)
        .unwrap_or(laravel::now().timestamp())
}

/// Bind a user's ID as the column type it most likely has, like the built-in driver does.
fn bindable(user_id: &Json) -> Value<'_> {
    match user_id {
        Json::Number(id) if id.is_i64() => Value::BigInteger(id.as_i64()),
        Json::Number(id) if id.is_u64() => Value::UnsignedInteger(id.as_u64()),
        Json::String(id) => match id.parse() {
            Ok(uuid) => Value::Uuid(Some(uuid)),
            Err(_) => Value::Text(Some(id.as_str().into())),
        },
        other => Value::Text(Some(other.to_string().into())),
    }
}

impl SessionStore for LazyDatabaseStore {
    async fn read(&self, id: &str, lifetime: Duration) -> laravel::Result<Option<String>> {
        // A request without a session cookie gets a fresh random ID, so the lookup can only miss.
        if context::get_hidden::<bool>(NO_COOKIE).unwrap_or(false) {
            return Ok(None);
        }

        self.sessions()?
            .select(["payload"])
            .filter(col("id").eq(id) & col("last_activity").ge(idle_since(lifetime)))
            .use_write_connection()
            .into_query()
            .retry_on_lost_connection()
            .scalar()
            .await
    }

    async fn write(
        &self,
        id: &str,
        payload: String,
        _lifetime: Duration,
        identity: &Identity,
        write: Write,
    ) -> laravel::Result<()> {
        if is_empty_guest(&payload, identity, write) {
            return Ok(());
        }

        let sessions = self.sessions()?;
        let row = values! {
            user_id: identity.user_id().map(|user_id| db::expr(bindable(user_id))),
            ip_address: identity.ip_address().map(|ip| ip.to_string()),
            user_agent: identity.user_agent(),
            payload: payload,
            last_activity: laravel::now().timestamp(),
        };

        match write {
            Write::Existing => sessions.filter(col("id").eq(id)).update(row).await?,
            Write::New => {
                let updates = ["user_id", "ip_address", "user_agent", "payload", "last_activity"];
                sessions.upsert(row.set("id", id), ["id"], updates).await?
            }
        };

        Ok(())
    }

    async fn destroy(&self, id: &str) -> laravel::Result<()> {
        self.sessions()?.filter(col("id").eq(id)).delete().await?;

        Ok(())
    }

    async fn destroy_others(&self, user_id: &Json, except: &str) -> laravel::Result<()> {
        self.sessions()?
            .filter(col("user_id").eq(bindable(user_id)) & col("id").ne(except))
            .delete()
            .await?;

        Ok(())
    }

    async fn collect_garbage(&self, lifetime: Duration) -> laravel::Result<()> {
        self.sessions()?
            .filter(col("last_activity").lt(idle_since(lifetime)))
            .delete()
            .await?;

        Ok(())
    }
}
