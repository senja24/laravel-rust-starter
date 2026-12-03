# compro

Company profile site and blog CMS built in Rust on [laravel-rust](https://crates.io/crates/laravel-rust), with an Inertia + React frontend.

## Screenshots

<table>
  <tr>
    <td><img src="docs/screenshots/landing.webp" alt="Landing page" width="100%"></td>
    <td><img src="docs/screenshots/blog.webp" alt="Blog" width="100%"></td>
  </tr>
  <tr>
    <td>Landing</td>
    <td>Blog</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/login.webp" alt="Login" width="100%"></td>
    <td><img src="docs/screenshots/dashboard.webp" alt="Admin dashboard" width="100%"></td>
  </tr>
  <tr>
    <td>Login</td>
    <td>Admin dashboard</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/posts.webp" alt="Posts" width="100%"></td>
    <td><img src="docs/screenshots/post-editor.webp" alt="Post editor" width="100%"></td>
  </tr>
  <tr>
    <td>Posts</td>
    <td>Post editor</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/settings-security.webp" alt="Security settings" width="100%"></td>
    <td><img src="docs/screenshots/dashboard-dark.webp" alt="Dark mode" width="100%"></td>
  </tr>
  <tr>
    <td>Security settings</td>
    <td>Dark mode</td>
  </tr>
</table>

## Tech stack

- **Rust** 1.99 minimum (`rust-version` in `Cargo.toml`), built on stable; edition 2024.
- **laravel-rust** 0.1.5 (Axum and Tokio), feature `database-postgres`.
- **PostgreSQL**.
- **Inertia** v3 with **React** 19 and **TypeScript**.
- **Tailwind CSS** v4, **shadcn/ui** (Radix) and **Tiptap** for the editor.
- **Vite Plus** for frontend builds.
- **Security and auth**: `ammonia` (HTML sanitising), `totp-rs` and `qrcode` (2FA), `webauthn-rs` 0.6 (passkeys). No OpenSSL.
- **Release build**: symbols stripped, thin LTO.

## Features

- Company profile landing page in the Laravel React Starter Kit look, with light, dark and system themes
- Public blog with category, tag and language filters
- Admin CMS: dashboard, posts (WYSIWYG editor and featured image upload), categories, tags and users
- Roles: admin, editor, writer and member
- Bilingual UI (Indonesian by default, English), including validation messages
- Auth: register, login, logout, forgot and reset password, password confirmation, delete account
- Settings: profile, password and appearance
- TOTP 2FA with recovery codes, and passkeys (usernameless login)
- Email-change restore links and security notification emails
- Admin-assisted 2FA reset with step-up confirmation and an audit log
- Hover prefetch, persistent layouts, partial reloads, lazy i18n namespaces and self-hosted fonts

## Getting started

### Prerequisites

- [rustup](https://rustup.rs), for the Rust toolchain.
- Node.js 22.18+, 24.11+ or 26+ (see `engines` in `package.json`).
- PostgreSQL, with a role that has `CREATEDB` (the test suite creates databases).
- The [Laravel CLI](https://laravel.com/rust/docs/installation): `curl -fsSL https://laravel.com/install.sh | sh`. Without it, run the same commands as `cargo run -- <command>`.

### Setup

```sh
git clone git@github.com:senja24/laravel-rust-starter.git
cd laravel-rust-starter
cp .env.example .env
laravel key:generate
npm install
createdb compro
```

Edit `.env` and point `DATABASE_URL` at the new database, for example `postgres://<user>@127.0.0.1/compro`. Then:

```sh
laravel migrate
laravel db:seed
laravel dev
```

Open http://127.0.0.1:8000. `laravel dev` runs the server, the queue worker and Vite together. The seeder creates demo accounts `admin@example.com`, `editor@example.com` and `writer@example.com`, all with password `password`. It creates them only in the `local` and `testing` environments.

## Development

| Command | What it does |
| --- | --- |
| `laravel dev` | Start the server, queue worker and Vite together |
| `laravel migrate` | Run migrations |
| `laravel db:seed` | Seed demo users and sample content (local only) |
| `laravel route:list` | List routes |
| `laravel user:promote <email>` | Make an existing user an admin |
| `cargo test` | Run the Rust tests |
| `cargo clippy --all-targets -- -D warnings` | Lint Rust, warnings as errors |
| `cargo fmt --check` | Check Rust formatting |
| `npm run check` | Lint and format frontend code, and check i18n namespaces |
| `npm run types:check` | TypeScript type check |
| `npm run build` | Build frontend assets |

Before changing UI components or translations, read [AGENTS.md](AGENTS.md). It sets the rules for components, layouts and i18n.

### Tests

Tests run against real PostgreSQL. Set `DATABASE_URL` in `.env.testing` (currently `compro_test`) to a database used for nothing else. The test harness creates numbered copies of it (`compro_test_1`, and so on).

## Production

```sh
npm ci
npm run build
cargo build --release
./target/release/compro migrate --force
./target/release/compro serve
```

Run `migrate --force` on every deploy. Without `--force`, production asks for confirmation. The migrations include `users.locale`.

Run the queue worker under your process manager, next to the server, and restart it on every deploy:

```sh
./target/release/compro queue:work --sleep=10
```

Queued mails are the only jobs, so an idle worker needs to poll only occasionally. The sleep is longer than the default of 3 seconds: about 8,600 polls a day instead of 28,800. A queued mail waits up to 10 seconds before it is picked up. The repo's `dev:queue` script (in `package.json`) already uses `--sleep=10`.

Settings to check in `.env`:

- `TRUSTED_PROXIES`: the addresses or networks of your load balancer or reverse proxy, comma-separated (`127.0.0.1` when Caddy runs on the same host). Only those proxies' `X-Forwarded-*` headers are believed. Unset or empty trusts no proxy, so a client cannot fake its IP address. Behind a load balancer, though, every visitor then appears to come from the load balancer: IP rate limits are shared, and generated URLs (including email links) start with `http://`. An invalid entry is logged and no proxy is trusted. Use `*` only if your load balancer replaces any client-sent `X-Forwarded-For` header.
- `CACHE_STORE=database`. It must stay `database`: restore and reset tokens, passkey challenge nonces and 2FA counters rely on it inside transactions. The app logs a warning at boot otherwise.
- `SESSION_DRIVER=database`.
- At least one admin must enable 2FA. Admin-only actions (2FA reset, admin role changes, deleting admins) require it. To make the first admin, register an account, run `./target/release/compro user:promote <email>`, then enable 2FA on that account.

### Caddy

`deploy/Caddyfile` is a single-server setup. Replace `example.com` with your domain.

- Caddy terminates TLS and compresses responses with zstd or gzip.
- `/build/assets/*` is cached for a year as immutable. `/fonts/*` is cached for 30 days, not immutable, because font filenames are not fingerprinted. HTML is `no-cache`.
- Everything else is proxied to the app on `127.0.0.1:8000`. Caddy sets `X-Forwarded-For`, `-Proto` and `-Host`, and strips any `Forwarded`, `X-Forwarded-Port` and `X-Forwarded-Prefix` the client sent.
- Every response gets `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY` and `Content-Security-Policy: frame-ancestors 'none'`.
- HSTS (`Strict-Transport-Security: max-age=31536000; includeSubDomains`) is set. Caddy obtains certificates and redirects to HTTPS on its own, but HSTS makes browsers refuse plain HTTP for a year on the domain and its subdomains. Remove it until HTTPS works on all of them, and add `preload` only when you are sure.
- The CSP only blocks framing. A full policy is a follow-up, because the page HTML carries inline data (the Inertia page object, and Vite script tags in development) that needs nonces or hashes.
- The Caddyfile has not been run through `caddy validate`. Run it on the server before relying on it.

### Sessions

- Guests on `/`, `/blog` and `/blog/{slug}` get no `sessions` row. Those routes use the `lazy_session` middleware, and `LazyDatabaseStore` skips the write while the session holds only framework bookkeeping. A guest's CSRF token is stored only once a page with a form opens or something is flashed. Until then, a state-changing request from that guest (such as the locale switch) passes only if the browser sends `Sec-Fetch-Site: same-origin`, which every current browser does.
- Requests without a session cookie skip the session read. The `note_session_cookie` middleware sets the `NO_COOKIE` flag for them.
- `src/support/session_store.rs` is a copy of laravel-rust's database session store (`laravel-rust/src/session/database.rs`). Writes, `destroy`, `destroy_others` (used when a password changes) and garbage collection match the original. Login regeneration and fixation handling live in the framework's session layer, so they are unchanged. Differences:
  - It skips the write for guests on `lazy_session` routes, as above.
  - It skips the read when the request had no session cookie.
  - `idle_since` reads the time with `laravel::now()` instead of the framework's `clock::system_timestamp()`. Both follow the application clock, including test time travel, so they agree today.
  - If the session lifetime is so large that subtracting it overflows, `idle_since` falls back to now (every session reads as expired). The original returns the earliest possible timestamp (no session expires).
- On every laravel-rust upgrade, diff the copy against the new framework file and carry over any change, and re-check the clock point above.
- The admin password reset clears the framework's private resend-guard key `password_reset:web:{user id}` from the default cache. It depends on that key name staying the same across upgrades.

## License

MIT. See [LICENSE.md](LICENSE.md).
