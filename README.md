<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).

## Deployment

Set `TRUSTED_PROXIES` to the addresses or networks of the load balancers in front of the app, separated by commas, for example `TRUSTED_PROXIES=10.0.0.0/8`. Only those proxies' `X-Forwarded-*` headers are believed.

Unset or empty trusts no proxy, so a client can't fake its IP address. Behind a load balancer, leaving it empty makes every visitor appear to come from the load balancer: IP-based rate limits are then shared by all visitors, and generated URLs (including email links) start with `http://`. An invalid entry is logged and no proxy is trusted. Use `*` only if your load balancer replaces any `X-Forwarded-For` header sent by the client.

### Queue worker

Queued mails are the only jobs, so an idle worker needs to poll only occasionally. Run it under your process manager next to the server, with a longer sleep than the default of 3 seconds (about 8,600 polls a day instead of 28,800), and restart it on every deploy:

```bash
./compro queue:work --sleep=10
```

`npm run dev` already starts its worker with `--sleep=10`. A queued mail waits up to 10 seconds before it is picked up.

### Caddy

`deploy/Caddyfile` is a single-server setup: Caddy terminates TLS, compresses responses with zstd or gzip, caches `/build/assets/*` for a year as immutable, caches `/fonts/*` for 30 days (not immutable, since the font filenames are not fingerprinted), marks HTML as `no-cache`, and proxies everything else to the app on `127.0.0.1:8000`. Replace `example.com` with your domain. When Caddy runs on the same host as the app, set `TRUSTED_PROXIES=127.0.0.1` so the app believes only Caddy's `X-Forwarded-*` headers. The file has not been run through `caddy validate` here, so run it on the server before relying on it.

Every request goes through one `reverse_proxy` snippet that sets `X-Forwarded-For`, `-Proto` and `-Host` itself and removes any `Forwarded`, `X-Forwarded-Port` and `X-Forwarded-Prefix` the client sent, since the app believes whatever forwarding headers arrive from Caddy.

Every response gets `Strict-Transport-Security: max-age=31536000; includeSubDomains`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY` and `Content-Security-Policy: frame-ancestors 'none'`. Caddy obtains certificates and redirects to HTTPS on its own, but HSTS makes browsers refuse plain HTTP for a year on the domain and every subdomain: remove that line until HTTPS works on all of them, and only add `preload` once you are sure. The CSP only forbids framing the site. A full policy (`script-src`, `style-src` and so on) is a separate follow-up, because the page HTML carries inline data (the Inertia page object, and Vite's script tags in development) that a strict policy would block unless it is given nonces or hashes.

### Sessions

Guests on `/`, `/blog` and `/blog/{slug}` do not get a `sessions` row: those routes use the `lazy_session` middleware, and `LazyDatabaseStore` skips the write while the session holds only the framework's bookkeeping. A guest's CSRF token is therefore only stored once they open a page with a form or something is flashed. Until then, a state-changing request from such a guest, such as the locale switch, passes only when the browser sends `Sec-Fetch-Site: same-origin`, which every current browser does.

`src/support/session_store.rs` is a copy of laravel-rust's built-in database session store (`laravel-rust/src/session/database.rs`). Writes, `destroy`, `destroy_others` (used when a password changes) and garbage collection match the original; login regeneration and fixation handling live in the framework's session layer, not the store, so they are unchanged. It differs in these ways:

- It skips the write for a guest on a `lazy_session` route while the session holds only bookkeeping (above).
- It skips the read when the request carried no session cookie (the `NO_COOKIE` flag set by the `note_session_cookie` middleware): such a request gets a fresh random ID, so the lookup could only miss.
- `idle_since` reads the time with `laravel::now()` instead of the framework's internal `clock::system_timestamp()`. Both follow the application clock, including test time travel, so they agree today; re-check this on upgrades.
- When the session lifetime is so large that subtracting it overflows, `idle_since` falls back to now (every session reads as expired) instead of the original's earliest possible timestamp (no session expires).

On every laravel-rust upgrade, diff it against the new version of that file and carry over any change.
