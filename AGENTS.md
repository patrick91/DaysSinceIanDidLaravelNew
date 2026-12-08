# Laravel for Rust Application

This is a Laravel for Rust application that counts the days since Ian did `laravel new`. It renders a single server-side MiniJinja view styled with Tailwind, built by Vite. It has no database, Inertia, or React.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`) and routing.
- `src/routes/web.rs` — Route definitions.
- `src/http/handlers/` — Request handlers organized by resource (`counter.rs` serves `/`).
- `src/testing.rs` — Test application factory and environment overrides.
- `resources/views/` — MiniJinja (`.html`) views.
- `resources/css/app.css`, `resources/js/app.js` — Tailwind styles and the script that keeps the clock ticking.
- `tests/` — Feature tests (`#[laravel::test]`).

## Commands

- Run the app with Vite: `laravel dev` (or `npm run dev` if the `laravel` CLI is not installed)
- Run tests: `cargo test` (filter by name, e.g. `cargo test pluralizes`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`), or `cargo run -- <command>`
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Build frontend assets: `npm run build`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- `laravel-rust` is built with `default-features = false` and only the `minijinja` feature. Enable another feature in `Cargo.toml` (such as `database-sqlite` or `inertia`) before reaching for its API.
- Read the current time with `laravel::now()` so tests can move the clock with `app.travel_to(...)`.
- Keep handlers lean and resource-oriented, and write expressive, direct, idiomatic Rust. Use comments sparingly—only for a non-obvious *why*.
- Keep tests straightforward and focused on app behavior: send real requests with `app.get(...)` and assert on view data and rendered HTML.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, and Rust style.
- `testing-laravel-rust-apps` — Writing feature tests and testing time-dependent behavior.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
