<p align="center"><img src="static/favicon.svg" width="64" alt=""></p>

<h1 align="center">Tokenfair</h1>

<p align="center"><b>A tiny self-hosted AI gateway that pools free model APIs and gives every user of your app a fair daily share.</b><br>
One Rust binary (about 5 MB). OpenAI-compatible. No telemetry.</p>

<p align="center"><a href="README.ar.md">العربية</a></p>

---

## Why

Free AI tiers (Groq, Gemini, Cloudflare Workers AI, OpenRouter, Mistral, a local Ollama) are generous together but small one by one,
and one heavy user can use up the whole day for everybody. Tokenfair sits in front of them and:

- **Pools free providers.** When one is out of quota, slow or down, the request moves to the next one, with no error for the user.
- **Shares fairly.** Each signed-in user (Supabase), each anonymous visitor and the whole app get their own daily limits.
- **Speaks the user's language.** Limit messages come in 20 languages, with the time left until reset.
  Prompts written in Arabic go to your `arabic` route, so you can send them to the models that handle Arabic best.
- **Works from the browser.** A browser key only works on the sites you list, so it is safe to put in a Lovable or Bolt app.
- **Warns you first.** A Telegram message when a provider is close to its daily limit.
- **Stays small.** One binary, a few MB of RAM, a JSON file for counters. No database, no telemetry.

## Quick start (Docker + HTTPS)

```sh
git clone https://github.com/FirasMzoughi/tokenfair && cd tokenfair
./install.sh            # makes .env with fresh keys, then runs docker compose
```

Then put at least one free provider key in `.env` (for example `GROQ_API_KEY`) and run `docker compose up -d`.
Set `TOKENFAIR_DOMAIN` in `.env` and point the domain's DNS at the server; Caddy gets the HTTPS certificate by itself.

## Run without Docker

```sh
cargo build --release
cp tokenfair.example.toml tokenfair.toml   # edit it
export GROQ_API_KEY=... TOKENFAIR_SERVER_KEY=$(./target/release/tokenfair keygen server) \
       TOKENFAIR_BROWSER_KEY=$(./target/release/tokenfair keygen browser)
./target/release/tokenfair check            # validates the config
./target/release/tokenfair                  # listens on :8080
```

## Use it

**In a web page (Lovable, Bolt, plain HTML):**

```html
<script src="https://ai.example.com/sdk.js" data-key="tf_pk_..."></script>
<script>
  const reply = await tokenfair.chat("Hello!");
  // streaming: await tokenfair.chat(messages, { onToken: (t) => show(t) })
</script>
```

If the user is signed in with Supabase, the SDK sends their session, so each user gets their own share.
A ready prompt for Lovable and Bolt is in [docs/lovable-prompt.md](docs/lovable-prompt.md).

**From your server (any OpenAI SDK):**

```js
const ai = new OpenAI({ baseURL: "https://ai.example.com/v1", apiKey: process.env.TOKENFAIR_KEY });
await ai.chat.completions.create(
  { model: "auto", messages: [{ role: "user", content: "Hello!" }] },
  { headers: { "X-Tokenfair-User": user.id } }
);
```

`model` can be `auto` (the default route), a route name (`arabic`, `fast`) or a provider name.

**In a phone app (Flutter, React Native, Swift, Kotlin):** use a mobile key (`kind = "mobile"`, `tf_mk_...`).
Phone apps send no `Origin`, so a browser key can't work there, and a mobile key is refused if a website sends one.
With `require_login = true` each signed-in user gets a share; without it, each install counts by the
`X-Tokenfair-Device` id the app sends.

**Ready libraries:** [sdk/js](sdk/js) for browsers, Node and React Native, and [sdk/dart](sdk/dart) for Flutter.
Both cover chat, streaming, speech and images, and turn limits into an error with a message ready to show.

```dart
final ai = Tokenfair(baseUrl: 'https://ai.example.com', key: 'tf_mk_...', deviceId: savedInstallId);
final reply = await ai.chat('Hello!');
```

## When a limit is reached

The error is OpenAI-shaped, so existing clients handle it, and its message is ready to show:

```json
{"error":{"code":"user_daily_limit","lang":"ar","message":"انتهت حصتك اليومية من الذكاء الاصطناعي. تتجدد بعد 13 ساعة و14 دقيقة.","retry_after_seconds":47611,"resets_at":"2026-12-15T00:00:00Z"}}
```

With `quota_reply = "message"` on a key, the notice arrives as a normal chat reply instead, so even a builder-made app shows it nicely.
Every answer carries `x-tokenfair-provider`, `x-tokenfair-requests-remaining` and `x-tokenfair-tokens-remaining`.

## Extras

Each one is a section in the config, and each app can switch it on or off in its own `[[keys]]` block.

- **Answer cache** (`[cache]`): the same question to the same app is answered from memory for `ttl_secs`, without using a provider's quota or the user's share. Send `X-Tokenfair-Cache: off` to skip it.
- **Reply style** (`[style]`): one `system_prompt` in front of every conversation, so answers sound alike whichever provider replies. An app can set its own `system_prompt`.
- **Several apps on one server**: give each app its own `[[keys]]` block, with its own key, daily caps (`app_daily_requests`, `app_daily_tokens`), `route` and extras. The dashboard shows each app's day.
- **Content filter** (`[moderation]`): each message is checked by Groq's free `openai/gpt-oss-safeguard-20b` before any provider sees it, and harmful requests get a clear refusal (`content_blocked`). It turns itself off when the Groq key is empty, and lets messages through if the check cannot run unless `on_unavailable = "block"`.
- **Speech and images** (`[media]`, off by default): `/v1/audio/transcriptions` (speech to text), `/v1/audio/speech` (text to speech) and `/v1/images/generations`, in OpenAI's shapes, with the same keys and fallback as chat. The example config uses free quotas: Groq Whisper (100 a day), Groq's Orpheus voices in English and Arabic (100 a day, 200 characters each, WAV), and Cloudflare Whisper and FLUX.1 schnell from Cloudflare's 10,000 free neurons a day. Arabic text goes to the Arabic voice. `[media] user_daily_requests` gives each user a separate daily share for these.
- **Quota alerts** (`[alerts]`): a message on Telegram, a Discord or Slack webhook, an ntfy topic or any JSON URL when a provider is near its daily limit or on pace to run out, once a day per provider. Check it with `tokenfair alert-test` or the button on `/admin`.
- **Users' own keys** (`[byok]`): a user sends `X-Tokenfair-Provider-Key` (and `X-Tokenfair-Provider`) to use their own provider account. Those requests skip every free share and cost you nothing; the key is passed on and never logged or stored.

## Pages

| Path | What it is |
|---|---|
| `/` | Landing page with live provider status and copy-ready snippets |
| `/playground` | Chat with your gateway using a key |
| `/admin` | Usage per provider and top users (needs `admin_key`) |
| `/docs` | Documentation: keys, SDK, OpenAI clients, Supabase, routes, alerts |
| `/lovable` | The copy-paste prompt and steps for Lovable and Bolt |
| `/keys`, `/keys/groq`, `/keys/gemini`, `/keys/cloudflare`, `/keys/openrouter`, `/keys/mistral`, `/keys/ollama` | Step-by-step guides to free API keys, with limits checked on 14 December 2026 |
| `/providers`, `/self-host` | How providers are picked, and running on a free Oracle server |
| `/faq`, `/changelog`, `/privacy`, `/about` | Questions, versions, what is kept, the project |
| `/status` | Live status page; `/api/status` is the same as JSON (no secrets) |
| `/v1/chat/completions`, `/v1/models` | The OpenAI-compatible API |
| `/v1/audio/transcriptions`, `/v1/audio/speech`, `/v1/images/generations` | Speech and images, when `[media]` is on |
| `/healthz` | Health check |

All pages are built into the binary and work on phone, tablet and desktop, light and dark.
The site comes in 20 languages (English by default, Arabic, Persian and Urdu right to left), each loaded only when chosen.
The guides themselves are in English and Arabic. The other 18 translations were machine-made and still need a native speaker's check.
To change page text, edit `tools/content.py` and run `python3 tools/site.py`, then `python3 tools/i18n_keys.py` to list missing keys.

## Configuration

Everything is in one TOML file; see [tokenfair.example.toml](tokenfair.example.toml). `${NAME}` reads an environment variable,
and a provider whose key is empty is skipped. Counters reset every day at midnight UTC and are saved to `state_file`.

| Command | |
|---|---|
| `tokenfair [CONFIG]` | Start (default `$TOKENFAIR_CONFIG` or `tokenfair.toml`) |
| `tokenfair check [CONFIG]` | Validate the config |
| `tokenfair alert-test [CONFIG]` | Send a test message to each alert channel |
| `tokenfair keygen server\|browser\|mobile` | Make a new key |

## Security notes

- Provider API keys stay on the server; clients only ever see Tokenfair keys.
- Browser keys are checked against `allowed_origins`. Mobile keys are refused when a website sends an `Origin`. Keys are compared in constant time.
- A mobile key ships inside the app, so anyone can pull it out: keep `require_login = true` and an `app_daily_requests` cap on it.
- Supabase sessions are verified with your project's public keys (ES256/RS256) or the legacy HS256 secret.
- Prompts and answers are never logged or stored.

## Development

```sh
cargo test      # unit and end-to-end tests against a fake provider
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Good first tasks are listed in [docs/good-first-issues.md](docs/good-first-issues.md).

## License

MIT, see [LICENSE](LICENSE). The Tokenfair name and logo are not covered by the license.
