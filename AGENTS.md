# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.

## UI component rules

Reuse before you create: search `resources/js/components` first, and extend an existing component (add a prop or variant) instead of writing a second one.

- No raw `<button>`, `<input>`, `<select>` or `<textarea>` outside `components/ui/**`; use `Button`, `Input`, `Select`, `Textarea`, `Checkbox`.
- Cards use the shadcn `Card` family (`Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardContent`, `CardFooter`); never a hand-rolled `rounded-* border bg-card` div.
- One field wrapper: every label, control, hint and error goes through `Field` / `FormField` in `components/form-field.tsx` (`variant="checkbox"` for checkboxes, `variant="group"` for a fieldset with a legend, `labelClassName="sr-only"` for hidden labels).
- One confirm dialog: `components/confirm-dialog.tsx` for every destructive or confirm action. `components/admin/DeleteDialog.tsx` is only the router.delete adapter for table rows, built on it.
- One badge base: `components/ui/badge.tsx` (use the `icon` prop). `StatusBadge`, `RoleBadge`, `LanguageBadge` and `TagBadge` only map domain values to variant, icon and label; do not add a wrapper that just passes props.
- One filter dropdown: `components/filter-select.tsx` (`null` means "all") for the admin tables and the public blog. Form selects use the plain `ui/select` inside `Field`, not `FilterSelect`.
- Inline and field errors use `InputError`; flash messages use `StatusMessage`.
- Headings: `Heading` (variants `default`, `small`, `large`, `centered`; `small` renders an h2, the rest the page h1) or `admin/PageHeader`; section titles inside cards use `CardTitle`.
- Admin tables: `admin/DataTable`, `RowActions`, `EmptyState`, `FilteredEmpty`, `SearchInput`; taxonomy pages use `TaxonomyIndex` and `TaxonomyFormDialog`.
- One-time codes use `components/otp-field.tsx`; passwords use `PasswordInput` through `FormField as={PasswordInput}`.
- Add missing shadcn primitives with `npx shadcn@latest add <name>`; do not hand-write them.

## Layouts and i18n

- Layouts persist across visits: a page assigns `Page.layout` (`PublicLayout`, `adminLayout({...})`, `authLayout(...)`, `settingsLayout(...)`) instead of wrapping itself. Layout titles and breadcrumbs are `TKey`s that the layout translates; a page that must change them at runtime calls `setLayoutProps`.
- Dictionaries are namespaces. `common`, `server` (every `toast.*`, `error.*`, `status.*` key the backend sends) and `validation` are always loaded; `admin`, `auth`, `blog`, `landing`, `passkeys` and `settings` register through `@/i18n/namespaces/<name>`, imported by the page or layout that needs them. A key used outside its namespace's import chain renders as the raw key.
- `npm run check` also runs `scripts/check-i18n-namespaces.mjs` (`npm run check:i18n`): it fails when code in a page's static import graph uses a key whose namespace module is not in that same graph (code behind a dynamic `import()` may also rely on what its importer registered), when a key is defined in two namespaces, or when id and en differ. Add the import, or move the key to a core namespace.
- Keep first paint lean: never import `sonner` directly; show toasts with `toast` from `@/lib/toast` and render `LazyToaster` in layouts (sonner loads on the first toast, and toasts sent before a Toaster is mounted are queued). A toast needs a layout that renders `LazyToaster`: pages with no layout never show one, and a queued toast is dropped after five seconds if no Toaster mounts, so give every page a layout (`pages/Error.tsx` uses `PublicLayout`). Menus that public pages show (`AppearanceMenu`) stay a plain button until first hover, focus or click, then load the radix dropdown. Public pages and layouts must not statically import admin-only radix components (Dialog, Tooltip, Sidebar, DropdownMenu); load them with `lazy()` inside an `ErrorBoundary` (`@/components/error-boundary`).
- Code only one role needs loads on demand. The settings layout for staff (the admin sidebar shell) is loaded by a page's `prepare` step, which `resolve` in `app.tsx` awaits before rendering, so members never download it. Do not import `@/layouts/app-layout` statically from a page that members can open.
- Admin tables and the blog request only their own props (`only: [...]`), so shared props are not re-sent on filter or page changes.
- Fonts are self-hosted from `public/fonts/`; their `@font-face` rules live in `public/fonts/fonts.css`, linked from `resources/views/app.html` (not in `app.css` or inline, so the HTML stays small and browsers cache it). It is served from the app origin in dev and production, so the URLs match the preload in both.
