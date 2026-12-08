# Days since Ian did `laravel new`

**[dayssinceiandidlaravelnew.com](https://dayssinceiandidlaravelnew.com)**

A workplace safety sign for [Ian Landsman](https://x.com/IanLandsman), who keeps running `laravel new` and owning up to it on X. The site counts the days, and the hours, minutes and seconds, since his last confession. It also shows the longest run he has managed and every incident in the last 90 days.

It's built with `laravel new --rust`, naturally: a [Laravel for Rust](https://laravel.com/rust/docs) app that renders a single MiniJinja view styled with Tailwind. There's no database.

## Running it locally

You need Rust 1.99+ and Node.

```sh
cargo run -- key:generate
npm install
npm run dev
```

`key:generate` creates `.env` from `.env.example` with a fresh key. Then open http://localhost:8000. `npm run dev` runs the app and Vite together, and restarts the app when you change the Rust code.

## Tests

```sh
cargo test
```

The tests move the clock with `app.travel_to(...)`, so they check the counter, the longest run and the 90-day history at exact moments.

## When Ian does it again

1. Add the time of his tweet to the end of `INCIDENTS` in [`src/http/handlers/counter.rs`](src/http/handlers/counter.rs), and point `TWEET_URL` at it.
2. Update the quote in [`resources/views/counter.html`](resources/views/counter.html).
3. Update the times in [`tests/counter.rs`](tests/counter.rs).

The counter, the longest run and the 90-day strip all follow from `INCIDENTS`.

## Deploying

The site runs on [Laravel Cloud](https://cloud.laravel.com) and deploys on every push to `main`.
