# Contributing to Tokenfair

Thanks for helping. Tokenfair is small on purpose, so most changes are small too.

## Set up

```sh
git clone https://github.com/FirasMzoughi/tokenfair && cd tokenfair
cp tokenfair.example.toml tokenfair.toml   # add at least one provider key in .env
cargo run --release -- tokenfair.toml
cargo test --release
```

Open http://localhost:8080 for the site, `/playground` to chat and `/admin` for the dashboard.

## Where things are

| Part | Files |
|---|---|
| Gateway, routing, provider fallback | `src/gateway.rs` |
| Daily counters and shares | `src/usage.rs` |
| Telegram alerts | `src/alerts.rs` |
| Settings | `src/config.rs`, `tokenfair.example.toml` |
| Keys, Supabase sign-in | `src/auth.rs` |
| Messages people see when a share runs out | `src/i18n.rs` and the `gw.*` keys in `static/i18n/*.json` |
| Home, playground, dashboard | `static/index.html`, `static/playground.html`, `static/admin.html`, `static/app.js`, `static/style.css` |
| Guide pages | `tools/content.py` (text), `tools/site.py` (builds `static/pages/`) |
| Site translations | `static/i18n/{lang}.json`, checked with `python3 tools/i18n_keys.py` |

After changing `tools/content.py`, run `python3 tools/site.py` and commit the built pages.

## Rules that keep it trustworthy

- No telemetry, analytics or calls home. Ever.
- No provider keys in code, tests or examples.
- Keep the binary small: ask in an issue before adding a dependency.
- Free-tier numbers in the guides must come from the provider's own page, with the date you checked it.
- Pages keep a strict Content-Security-Policy: no inline scripts or styles.
- Respect `prefers-reduced-motion` for any new animation.

## Translations

English is the source. The 18 languages other than English and Arabic were machine-translated and need native speakers.
To fix one, edit `static/i18n/{lang}.json`, keep every key and the `{w}` and `{n}` placeholders, and open a pull request.

## Pull requests

One change per pull request, with `cargo test --release` passing. Say what a user would see before and after.
The Tokenfair name and logo are not covered by the MIT license.
