"""Text of Tokenfair's guide pages, in English and Arabic.

Limits and sign-up steps were checked on the providers' own pages on 14 December 2026.
"""
import html

CHECKED = "14 December 2026"
CHECKED_AR = "14 ديسمبر 2026"
_n = [0]


def code(text, label="", lang="en"):
    _n[0] += 1
    i = f"c{_n[0]}"
    lab = f'<span class="mono">{html.escape(label)}</span>' if label else "<span></span>"
    copy = "نسخ" if lang == "ar" else "Copy"
    return (f'<div class="doc-code">{"" if not label else ""}<div class="doc-code-h">{lab}'
            f'<button class="copy" type="button" data-copy="{i}" data-i18n="copy">{copy}</button></div>'
            f'<pre id="{i}" dir="ltr">{html.escape(text.strip())}</pre></div>')


def steps(items):
    lis = "".join(f'<li><span class="n mono">{k + 1}</span><div><h3>{t}</h3>{b}</div></li>' for k, (t, b) in enumerate(items))
    return f'<ol class="doc-steps">{lis}</ol>'


def note(text, kind=""):
    return f'<div class="callout {kind}"><p>{text}</p></div>'


def facts(rows):
    return '<dl class="doc-facts">' + "".join(f"<div><dt>{a}</dt><dd>{b}</dd></div>" for a, b in rows) + "</dl>"


def table(head, rows):
    th = "".join(f"<th>{h}</th>" for h in head)
    tr = "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows)
    return f'<div class="doc-table"><table><thead><tr>{th}</tr></thead><tbody>{tr}</tbody></table></div>'


def cards(items):
    return '<div class="doc-cards">' + "".join(
        f'<a class="doc-card" href="{h}"><b>{t}</b><span>{d}</span><i aria-hidden="true">→</i></a>' for h, t, d in items) + "</div>"


def h2(i, t):
    return f'<h2 id="{i}">{t}</h2>'


def ext(url, text=None):
    return f'<a href="{url}" rel="noopener">{text or url.replace("https://", "")}</a>'


def origin(path=""):
    return f'<span data-origin>https://ai.example.com</span>{path}'


PAGES = {}

# ---------------------------------------------------------------- Docs
_sdk = '''<script src="https://ai.example.com/sdk.js" data-key="tf_pk_your_browser_key"></script>
<script>
  const reply = await tokenfair.chat("Write a welcome message");
  // streaming, with history:
  await tokenfair.chat(messages, { onToken: (t) => out.textContent += t });
</script>'''
_js = '''import OpenAI from "openai";

const ai = new OpenAI({
  baseURL: "https://ai.example.com/v1",
  apiKey: process.env.TOKENFAIR_KEY,          // tf_sk_...
  defaultHeaders: { "X-Tokenfair-User": user.id },
});

const r = await ai.chat.completions.create({
  model: "auto",
  messages: [{ role: "user", content: "Hello!" }],
});'''
_py = '''from openai import OpenAI

ai = OpenAI(base_url="https://ai.example.com/v1", api_key=os.environ["TOKENFAIR_KEY"])
r = ai.chat.completions.create(
    model="auto",
    messages=[{"role": "user", "content": "Hello!"}],
    extra_headers={"X-Tokenfair-User": user_id},
)'''
_curl = '''curl https://ai.example.com/v1/chat/completions \\
  -H "Authorization: Bearer $TOKENFAIR_KEY" \\
  -H "X-Tokenfair-User: user-42" \\
  -H "Content-Type: application/json" \\
  -d '{"model":"auto","messages":[{"role":"user","content":"Hello!"}]}\''''
_keys = '''[[keys]]
name = "web"
key = "${TOKENFAIR_BROWSER_KEY}"
kind = "browser"
allowed_origins = ["https://myapp.lovable.app", "http://localhost:*"]
user_daily_requests = 30     # each signed-in user
anon_daily_requests = 5      # each visitor who is not signed in
app_daily_requests = 3000    # the whole app'''
_err = '''{
  "error": {
    "code": "user_daily_limit",
    "message": "You've used today's AI allowance. It renews in 3 hours and 12 minutes.",
    "retry_after_seconds": 11520,
    "resets_at": "2026-12-15T00:00:00Z"
  }
}'''
_litellm = '''[[providers]]
name = "litellm"
base_url = "http://litellm:4000/v1"
api_key = "${LITELLM_KEY}"
model = "my-model-group"'''
_tg = '''[alerts]
telegram_bot_token = "${TELEGRAM_BOT_TOKEN}"
telegram_chat_id = "${TELEGRAM_CHAT_ID}"
webhook_url = "${ALERT_WEBHOOK_URL}"   # Discord, Slack, ntfy.sh or any JSON URL
threshold_percent = 80'''
_hook = '''{
  "source": "tokenfair",
  "event": "near_limit",
  "text": "⚠️ Tokenfair: groq-voice-en has used 80 of 100 daily requests (80%)...",
  "provider": "groq-voice-en",
  "limit": "requests",
  "used": 80,
  "daily_limit": 100,
  "runs_out_in_seconds": 5400
}'''
_mobile_key = '''[[keys]]
name = "phone"
key = "${TOKENFAIR_MOBILE_KEY}"
kind = "mobile"
require_login = true         # only signed-in users; safest for an app anyone can download
user_daily_requests = 30
app_daily_requests = 3000'''
_dart = '''import 'package:tokenfair/tokenfair.dart';

final ai = Tokenfair(
  baseUrl: 'https://ai.example.com',
  key: 'tf_mk_your_mobile_key',
  userToken: () => Supabase.instance.client.auth.currentSession?.accessToken,
);

try {
  final reply = await ai.chat('Hello!');
  await for (final piece in ai.chatStream('Write a poem')) { /* show piece */ }
} on TokenfairException catch (e) {
  showSnackBar(e.message);   // ready to show, in the user's language
}'''
_jslib = '''import { Tokenfair, TokenfairError } from "tokenfair";   // sdk/js

const ai = new Tokenfair({ baseUrl: "https://ai.example.com", key: "tf_mk_...", deviceId: savedId });
const reply = await ai.chat("Hello!");
const text = await ai.transcribe(recording, { language: "ar" });
const { audio } = await ai.speak("مرحبا بك");
const { dataUrl } = await ai.image("a red fox in the snow");'''
_media = '''[media]
enabled = true
user_daily_requests = 20      # each user's speech and image requests a day

[[media.providers]]
name = "groq-whisper"
kind = "transcription"
base_url = "https://api.groq.com/openai/v1"
api_key = "${GROQ_API_KEY}"
model = "whisper-large-v3-turbo"
daily_requests = 100
rpm = 10

[[media.providers]]
name = "groq-voice-ar"
kind = "speech"
base_url = "https://api.groq.com/openai/v1"
api_key = "${GROQ_API_KEY}"
model = "canopylabs/orpheus-arabic-saudi"
lang = "ar"                   # used for Arabic text only
voice = "noura"
response_format = "wav"
max_input_chars = 200
daily_requests = 100

[[media.providers]]
name = "cloudflare-flux"
kind = "image"
api = "cloudflare"
base_url = "https://api.cloudflare.com/client/v4/accounts/${CLOUDFLARE_ACCOUNT_ID}/ai"
api_key = "${CLOUDFLARE_API_TOKEN}"
model = "@cf/black-forest-labs/flux-1-schnell"
daily_requests = 40'''
_media_curl = '''# speech to text
curl https://ai.example.com/v1/audio/transcriptions \\
  -H "Authorization: Bearer $TOKENFAIR_KEY" -F file=@note.m4a -F language=ar

# text to speech (WAV)
curl https://ai.example.com/v1/audio/speech -o hello.wav \\
  -H "Authorization: Bearer $TOKENFAIR_KEY" -H "Content-Type: application/json" \\
  -d '{"input":"مرحبا بك"}'

# image (base64 JPEG in data[0].b64_json)
curl https://ai.example.com/v1/images/generations \\
  -H "Authorization: Bearer $TOKENFAIR_KEY" -H "Content-Type: application/json" \\
  -d '{"prompt":"a red fox in the snow"}\''''

_extras = '''[cache]
enabled = true          # same question, same app: answered from memory
ttl_secs = 3600

[style]
system_prompt = "Answer briefly and kindly, in the user's language."

[moderation]
enabled = true          # checks messages with Groq's free safety model
provider = "groq"

[byok]
enabled = true          # users may bring their own provider key

[[keys]]
name = "shop"
key = "${SHOP_KEY}"
kind = "server"
app_daily_requests = 2000
route = "fast"          # what "auto" means for this app
system_prompt = "You help customers of a shoe shop."
moderation = false'''
_byok = '''curl https://ai.example.com/v1/chat/completions \\
  -H "Authorization: Bearer tf_sk_..." \\
  -H "X-Tokenfair-Provider: groq" \\
  -H "X-Tokenfair-Provider-Key: gsk_the_users_own_key" \\
  -H "Content-Type: application/json" \\
  -d '{"model":"auto","messages":[{"role":"user","content":"Hello"}]}\''''

PAGES["docs"] = dict(
    num="01", kicker_key="nav.docs", kicker="Docs", active="/docs",
    title="Documentation", lead="Everything you need to run Tokenfair and call it from your app, in one page.",
    en=f'''
{h2("overview", "How it fits together")}
<p>Tokenfair is one small program that sits between your app and free AI providers. Your app talks to it like it talks to OpenAI. Tokenfair picks a provider that still has quota, counts what each person uses, and stops a person politely when their daily share is used.</p>
{cards([("/self-host", "1. Run it", "On a free Oracle server, or any Linux box with Docker."), ("/keys", "2. Add free keys", "Step by step for Groq, Gemini, Cloudflare, OpenRouter, Mistral."), ("/lovable", "3. Connect your app", "One line for Lovable and Bolt, or the OpenAI SDK.")])}
{h2("keys", "Tokenfair keys")}
<p>Your apps never see the providers' keys. They use Tokenfair's own keys, which <code>./install.sh</code> creates in <code>.env</code>. Make more with <code>tokenfair keygen server</code>, <code>browser</code> or <code>mobile</code>.</p>
{table(["Key", "Starts with", "Where it goes", "Who it counts"], [["Server key", "<code>tf_sk_</code>", "Your backend only", "The user id you send in <code>X-Tokenfair-User</code>"], ["Browser key", "<code>tf_pk_</code>", "Safe in a web page", "Signed-in Supabase users, or each visitor by IP"], ["Mobile key", "<code>tf_mk_</code>", "In a phone app", "Signed-in users, or each install by its <code>X-Tokenfair-Device</code> id"]])}
<p>A browser key only works from the sites in its <code>allowed_origins</code>. Add your app's domain before you use it:</p>
{code(_keys, "tokenfair.toml")}
{h2("browser", "From a web page")}
<p>Add the script once. It finds the signed-in Supabase user by itself and sends their session, so each person gets their own share.</p>
{code(_sdk, "index.html")}
{h2("mobile", "From a phone app")}
<p>Phone apps send no <code>Origin</code>, so a browser key can't work there. Use a mobile key instead. It is refused when a website sends an <code>Origin</code>, so it can't be copied into a web page. Because anyone can pull a key out of an app, keep <code>require_login = true</code> and an app cap. Without login, the app sends a random id saved once per install in <code>X-Tokenfair-Device</code>, and each install gets the visitor share.</p>
{code(_mobile_key, "tokenfair.toml")}
<p>The Flutter library in {ext("https://github.com/FirasMzoughi/tokenfair/tree/main/sdk/dart", "sdk/dart")} does the headers, streaming and errors for you:</p>
{code(_dart, "Dart")}
<p>For React Native, browsers and Node there is the same library in JavaScript, in {ext("https://github.com/FirasMzoughi/tokenfair/tree/main/sdk/js", "sdk/js")}:</p>
{code(_jslib, "JavaScript")}
{h2("server", "From your backend")}
<p>Any OpenAI SDK works. Point it at your Tokenfair address and send your own user id in <code>X-Tokenfair-User</code>.</p>
{code(_js, "Node.js")}
{code(_py, "Python")}
{code(_curl, "curl")}
<p>If your backend has the user's Supabase access token, send it in <code>X-User-Token</code> instead. Tokenfair then checks it and uses the Supabase user id.</p>
{h2("login", "Per-user shares with Supabase")}
<p>Set <code>SUPABASE_URL</code> in <code>.env</code>. Tokenfair reads your project's public signing keys from it and checks every session. Projects that still use the old shared secret also set <code>SUPABASE_JWT_SECRET</code>. With <code>require_login = true</code> on a browser key, only signed-in people can call it.</p>
{h2("routes", "Models and routes")}
<p>Send <code>"model": "auto"</code> and Tokenfair tries the providers in the <code>default</code> route, in order. Prompts written mostly in Arabic use the <code>arabic</code> route. You can also ask for a route by name (<code>"fast"</code>) or one provider (<code>"gemini"</code>).</p>
{h2("limits", "When a share runs out")}
<p>People never see a bare 429. Tokenfair answers with a short message in their language and the time it renews. With <code>quota_reply = "message"</code> on a browser key, the notice arrives as a normal chat reply. Otherwise it is an error like this:</p>
{code(_err, "HTTP 429")}
<p>The language comes from <code>X-Tokenfair-Lang</code>, then the browser's language, then the prompt itself. Every reply carries <code>X-Tokenfair-Requests-Remaining</code> and <code>X-Tokenfair-Provider</code>.</p>
{h2("media", "Speech and images")}
<p>Turn on <code>[media]</code> to add three endpoints in OpenAI's shapes, so OpenAI's own libraries work with them: <code>/v1/audio/transcriptions</code> turns a recording into text, <code>/v1/audio/speech</code> reads text aloud, and <code>/v1/images/generations</code> makes a picture. They use the same keys, shares, content filter and fallback as chat, plus their own daily share per user.</p>
{table(["What", "Free source (checked 18 December 2026)", "Free limit"], [["Speech to text", "Groq <code>whisper-large-v3-turbo</code>", "100 a day, 10 a minute"], ["Speech to text, fallback", "Cloudflare <code>whisper-large-v3-turbo</code>", "About 47 neurons a minute of audio"], ["Text to speech", "Groq Orpheus, English and Saudi Arabic voices", "100 a day, 3,600 characters a day, 200 a request, WAV"], ["Images", "Cloudflare <code>flux-1-schnell</code>", "About 58 neurons an image, from 10,000 a day"]])}
{code(_media, "tokenfair.toml")}
{code(_media_curl, "curl")}
<p>Arabic text goes to a voice with <code>lang = "ar"</code>, other text to the rest. Text longer than every voice allows gets a clear message (<code>text_too_long</code>). Cloudflare's chat, Whisper and FLUX share the same 10,000 free neurons a day, so lower the chat provider's <code>daily_requests</code> when you add them. Cloudflare's own text to speech model was retired, so speech uses Groq.</p>
{h2("alerts", "Alerts before a provider runs out")}
<p>Tokenfair writes to you once a day per provider when it has used 80% of its day, or sooner when the pace says it will run out before midnight. Use Telegram (create a bot with @BotFather, send it one message, fill in the two values), a webhook, or both.</p>
{code(_tg, "tokenfair.toml")}
<p>A Discord or Slack incoming webhook gets a chat message, an {ext("https://ntfy.sh", "ntfy")} topic gets a phone notification, and any other URL gets this JSON:</p>
{code(_hook, "POST webhook_url")}
<p>Check that it works with <code>tokenfair alert-test</code>, or the <b>Send test alert</b> button on <a href="/admin">/admin</a>.</p>
{h2("dashboard", "Dashboard and status")}
<p><a href="/admin">/admin</a> shows today's requests, tokens, people and each provider, with the admin key from <code>.env</code>. <a href="/status">/status</a> is a public page that shows whether the gateway and its providers are ready, without any numbers about your users.</p>
{h2("upstream", "On top of LiteLLM or FreeLLMAPI")}
<p>Already run a gateway? Add it as one provider. Tokenfair keeps doing the per-user shares and messages, and your gateway keeps doing what it does.</p>
{code(_litellm, "tokenfair.toml")}
{h2("extras", "Extras for your apps")}
<p>Four optional sections, each off until you turn it on. Every app can switch them for itself in its own <code>[[keys]]</code> block.</p>
{table(["Section", "What it does"], [["<code>[cache]</code>", "The same question to the same app is answered from memory for <code>ttl_secs</code>. No provider quota is spent and the user's share is not used. Answers live in memory only, never on disk. A client skips it with <code>X-Tokenfair-Cache: off</code>."], ["<code>[style]</code>", "One <code>system_prompt</code> in front of every conversation, so replies sound alike whichever provider answers. An app can set its own, or <code>\"\"</code> for none."], ["<code>[moderation]</code>", "Each message is checked by Groq's free <code>openai/gpt-oss-safeguard-20b</code> before any provider sees it. Harmful requests get a clear refusal with the code <code>content_blocked</code>. It turns itself off when the Groq key is empty, and lets messages through when the check can't run unless <code>on_unavailable = \"block\"</code>."], ["<code>[byok]</code>", "A user can send their own provider key. Their requests skip every free share and cost you nothing. The key is passed on to that provider only, and never logged or stored."]])}
{code(_extras, "tokenfair.toml")}
<p>Each app has its own key and daily caps, and now its own <code>route</code> and extras too. The dashboard shows how much of its day each app has used. A user's own key goes in two headers:</p>
{code(_byok, "curl")}
{h2("config", "All settings")}
<p>Every setting is in one file, explained line by line in {ext("https://github.com/FirasMzoughi/tokenfair/blob/main/tokenfair.example.toml", "tokenfair.example.toml")}. Counters reset every day at midnight UTC and are kept in <code>state_file</code>, so a restart does not reset anyone's share.</p>
''',
    ar=f'''
{h2("overview", "كيف تترابط الأجزاء")}
<p>Tokenfair برنامج صغير واحد يقف بين تطبيقك ومزودي الذكاء الاصطناعي المجانيين. يكلّمه تطبيقك كما يكلّم OpenAI. يختار Tokenfair مزودًا بقيت له حصة، ويعدّ ما يستعمله كل شخص، ويوقف الشخص بلطف حين تنتهي حصته اليومية.</p>
{cards([("/self-host", "١. شغّله", "على خادم Oracle المجاني، أو أي خادم Linux عليه Docker."), ("/keys", "٢. أضف المفاتيح المجانية", "خطوة بخطوة لـ Groq وGemini وCloudflare وOpenRouter وMistral."), ("/lovable", "٣. اربط تطبيقك", "سطر واحد لـ Lovable وBolt، أو مكتبة OpenAI.")])}
{h2("keys", "مفاتيح Tokenfair")}
<p>تطبيقاتك لا ترى مفاتيح المزودين أبدًا. تستعمل مفاتيح Tokenfair الخاصة، التي يصنعها <code>./install.sh</code> في ملف <code>.env</code>. اصنع المزيد بالأمر <code>tokenfair keygen server</code> أو <code>browser</code> أو <code>mobile</code>.</p>
{table(["المفتاح", "يبدأ بـ", "مكانه", "من يُحسب"], [["مفتاح الخادم", "<code>tf_sk_</code>", "خادمك فقط", "معرّف المستخدم الذي ترسله في <code>X-Tokenfair-User</code>"], ["مفتاح المتصفح", "<code>tf_pk_</code>", "آمن داخل صفحة الويب", "مستخدمو Supabase المسجلون، أو كل زائر حسب عنوان IP"], ["مفتاح الهاتف", "<code>tf_mk_</code>", "داخل تطبيق الهاتف", "المستخدمون المسجلون، أو كل تثبيت حسب معرّفه في <code>X-Tokenfair-Device</code>"]])}
<p>مفتاح المتصفح لا يعمل إلا من المواقع المكتوبة في <code>allowed_origins</code>. أضف نطاق تطبيقك قبل استعماله:</p>
{code(_keys, "tokenfair.toml", "ar")}
{h2("browser", "من صفحة ويب")}
<p>أضف السكربت مرة واحدة. يجد مستخدم Supabase المسجّل وحده ويرسل جلسته، فيأخذ كل شخص حصته الخاصة.</p>
{code(_sdk, "index.html", "ar")}
{h2("mobile", "من تطبيق هاتف")}
<p>تطبيقات الهاتف لا ترسل <code>Origin</code>، لذلك لا يعمل فيها مفتاح المتصفح. استعمل مفتاح الهاتف بدلًا منه. يُرفض هذا المفتاح إذا أرسل موقع ويب <code>Origin</code>، فلا يمكن نسخه إلى صفحة ويب. ولأن أي شخص يستطيع استخراج المفتاح من التطبيق، أبقِ <code>require_login = true</code> وحدًا للتطبيق كله. ودون تسجيل دخول، يرسل التطبيق معرّفًا عشوائيًا يحفظه مرة واحدة لكل تثبيت في <code>X-Tokenfair-Device</code>، فيأخذ كل تثبيت حصة الزائر.</p>
{code(_mobile_key, "tokenfair.toml", "ar")}
<p>مكتبة Flutter في {ext("https://github.com/FirasMzoughi/tokenfair/tree/main/sdk/dart", "sdk/dart")} ترسل الترويسات وتتولى البث والأخطاء عنك:</p>
{code(_dart, "Dart", "ar")}
<p>ولـ React Native والمتصفح وNode المكتبة نفسها بلغة JavaScript في {ext("https://github.com/FirasMzoughi/tokenfair/tree/main/sdk/js", "sdk/js")}:</p>
{code(_jslib, "JavaScript", "ar")}
{h2("server", "من خادمك")}
<p>أي مكتبة OpenAI تعمل. وجّهها إلى عنوان Tokenfair وأرسل معرّف المستخدم في <code>X-Tokenfair-User</code>.</p>
{code(_js, "Node.js", "ar")}
{code(_py, "Python", "ar")}
{code(_curl, "curl", "ar")}
<p>إذا كان عند خادمك رمز جلسة Supabase للمستخدم، أرسله في <code>X-User-Token</code> بدلًا من ذلك، فيتحقق منه Tokenfair ويستعمل معرّف Supabase.</p>
{h2("login", "حصة لكل مستخدم مع Supabase")}
<p>ضع <code>SUPABASE_URL</code> في ملف <code>.env</code>. يقرأ Tokenfair منه مفاتيح التوقيع العامة لمشروعك ويتحقق من كل جلسة. المشاريع التي ما زالت تستعمل السر المشترك القديم تضع <code>SUPABASE_JWT_SECRET</code> أيضًا. ومع <code>require_login = true</code> في مفتاح المتصفح، لا يستعمله إلا من سجّل الدخول.</p>
{h2("routes", "النماذج والمسارات")}
<p>أرسل <code>"model": "auto"</code> فيجرب Tokenfair مزودي مسار <code>default</code> بالترتيب. الطلبات المكتوبة بالعربية في أغلبها تذهب إلى مسار <code>arabic</code>. ويمكنك طلب مسار باسمه (<code>"fast"</code>) أو مزود واحد (<code>"gemini"</code>).</p>
{h2("limits", "حين تنتهي الحصة")}
<p>لا يرى أحد الخطأ 429 وحده. يجيب Tokenfair برسالة قصيرة بلغة الشخص مع وقت تجدد الحصة. ومع <code>quota_reply = "message"</code> في مفتاح المتصفح، تصل الرسالة كرد عادي في المحادثة. وإلا فهي خطأ بهذا الشكل:</p>
{code(_err, "HTTP 429", "ar")}
<p>اللغة تؤخذ من <code>X-Tokenfair-Lang</code>، ثم من لغة المتصفح، ثم من نص الطلب نفسه. وكل رد يحمل <code>X-Tokenfair-Requests-Remaining</code> و<code>X-Tokenfair-Provider</code>.</p>
{h2("media", "الصوت والصور")}
<p>شغّل <code>[media]</code> لتضيف ثلاث نقاط اتصال بصيغ OpenAI، فتعمل معها مكتبات OpenAI نفسها: <code>/v1/audio/transcriptions</code> يحوّل التسجيل إلى نص، و<code>/v1/audio/speech</code> يقرأ النص بصوت، و<code>/v1/images/generations</code> يصنع صورة. تستعمل المفاتيح والحصص وفلتر المحتوى والانتقال بين المزودين كما في المحادثة، ولها حصة يومية خاصة لكل مستخدم.</p>
{table(["ماذا", "المصدر المجاني (فُحص يوم 18 ديسمبر 2026)", "الحد المجاني"], [["تحويل الكلام إلى نص", "Groq <code>whisper-large-v3-turbo</code>", "100 في اليوم، 10 في الدقيقة"], ["تحويل الكلام إلى نص، احتياطي", "Cloudflare <code>whisper-large-v3-turbo</code>", "نحو 47 وحدة لكل دقيقة صوت"], ["قراءة النص بصوت", "أصوات Orpheus من Groq بالإنجليزية والعربية السعودية", "100 في اليوم، 3,600 حرف في اليوم، 200 لكل طلب، بصيغة WAV"], ["الصور", "Cloudflare <code>flux-1-schnell</code>", "نحو 58 وحدة للصورة، من 10,000 في اليوم"]])}
{code(_media, "tokenfair.toml", "ar")}
{code(_media_curl, "curl", "ar")}
<p>النص العربي يذهب إلى صوت فيه <code>lang = "ar"</code>، وغيره إلى الأصوات الأخرى. والنص الأطول مما يقبله كل صوت يتلقى رسالة واضحة (<code>text_too_long</code>). محادثة Cloudflare وWhisper وFLUX تتقاسم الوحدات المجانية نفسها (10,000 في اليوم)، فخفّض <code>daily_requests</code> لمزود المحادثة حين تضيفها. وقد أوقفت Cloudflare نموذجها لقراءة النص، لذلك يستعمل الصوت Groq.</p>
{h2("alerts", "تنبيه قبل نفاد حصة المزود")}
<p>يراسلك Tokenfair مرة في اليوم لكل مزود حين يستعمل 80% من يومه، أو قبل ذلك إذا كانت السرعة تنذر بنفاد حصته قبل منتصف الليل. استعمل تيليغرام (أنشئ بوتًا عبر ‎@BotFather، وأرسل له رسالة واحدة، واملأ القيمتين)، أو webhook، أو كليهما.</p>
{code(_tg, "tokenfair.toml", "ar")}
<p>webhook من Discord أو Slack يتلقى رسالة في المحادثة، وموضوع {ext("https://ntfy.sh", "ntfy")} يصل إشعارًا إلى الهاتف، وأي عنوان آخر يتلقى JSON بهذا الشكل:</p>
{code(_hook, "POST webhook_url", "ar")}
<p>تأكد أنه يعمل بالأمر <code>tokenfair alert-test</code>، أو بزر <b>إرسال تنبيه تجريبي</b> في <a href="/admin">‎/admin</a>.</p>
{h2("dashboard", "لوحة التحكم وصفحة الحالة")}
<p>تعرض <a href="/admin">‎/admin</a> طلبات اليوم وكلماته والأشخاص وكل مزود، بمفتاح الإدارة من <code>.env</code>. وصفحة <a href="/status">‎/status</a> عامة، تبيّن هل البوابة ومزودوها جاهزون، دون أي أرقام عن مستخدميك.</p>
{h2("upstream", "فوق LiteLLM أو FreeLLMAPI")}
<p>عندك بوابة أصلًا؟ أضفها كمزود واحد. يبقى Tokenfair مسؤولًا عن حصص المستخدمين ورسائلهم، وتبقى بوابتك تعمل كما هي.</p>
{code(_litellm, "tokenfair.toml", "ar")}
{h2("extras", "إضافات لتطبيقاتك")}
<p>أربعة أقسام اختيارية، كل واحد متوقف حتى تشغّله. ويستطيع كل تطبيق تغييرها لنفسه في قسم <code>[[keys]]</code> الخاص به.</p>
{table(["القسم", "ماذا يفعل"], [["<code>[cache]</code>", "السؤال نفسه للتطبيق نفسه يُجاب من الذاكرة طوال <code>ttl_secs</code>، فلا تُصرف حصة أي مزود ولا حصة المستخدم. الإجابات تبقى في الذاكرة فقط ولا تُكتب على القرص. ويتجاوزها العميل بالترويسة <code>X-Tokenfair-Cache: off</code>."], ["<code>[style]</code>", "رسالة <code>system_prompt</code> واحدة في بداية كل محادثة، فتتشابه الردود أيًا كان المزود. ويمكن لكل تطبيق أن يضع رسالته، أو <code>\"\"</code> لإلغائها."], ["<code>[moderation]</code>", "تُفحص كل رسالة بنموذج Groq المجاني <code>openai/gpt-oss-safeguard-20b</code> قبل أن يراها أي مزود، ويُرفض الطلب المؤذي برسالة واضحة رمزها <code>content_blocked</code>. يتوقف وحده إذا كان مفتاح Groq فارغًا، ويمرر الرسائل إذا تعذر الفحص إلا مع <code>on_unavailable = \"block\"</code>."], ["<code>[byok]</code>", "يستطيع المستخدم إرسال مفتاحه لدى المزود، فلا تمس طلباته أي حصة مجانية ولا تكلفك شيئًا. يُمرَّر المفتاح إلى ذلك المزود فقط، ولا يُسجَّل ولا يُحفظ."]])}
{code(_extras, "tokenfair.toml", "ar")}
<p>لكل تطبيق مفتاحه وحصته اليومية، والآن مساره <code>route</code> وإضافاته أيضًا. وتعرض لوحة التحكم كم استعمل كل تطبيق من يومه. ومفتاح المستخدم الخاص يُرسل في ترويستين:</p>
{code(_byok, "curl", "ar")}
{h2("config", "كل الإعدادات")}
<p>كل إعداد في ملف واحد، مشروح سطرًا سطرًا في {ext("https://github.com/FirasMzoughi/tokenfair/blob/main/tokenfair.example.toml", "tokenfair.example.toml")}. العدادات تتجدد كل يوم عند منتصف الليل بتوقيت UTC وتُحفظ في <code>state_file</code>، فإعادة التشغيل لا تعيد حصة أحد.</p>
''')

# ---------------------------------------------------------------- Lovable & Bolt
_prompt = '''Add an AI assistant to this app using Tokenfair.

1. In index.html, inside <head>, add exactly:
   <script src="https://ai.example.com/sdk.js" data-key="tf_pk_your_browser_key"></script>
2. Call it with: const reply = await window.tokenfair.chat(messages, { onToken })
   - messages is an array of { role: "user" | "assistant", content: string }
   - onToken(text) is called for each streamed piece; append it to the reply on screen
3. The signed-in user's Supabase session is sent automatically. Do not add any other AI API key.
4. If the call throws, show error.message to the user as it is: it is already written for them, in their language.'''
_origins = '''allowed_origins = [
  "https://myapp.lovable.app",     # your published Lovable app
  "https://*.lovable.app",         # Lovable previews
  "https://*.bolt.new",            # Bolt previews
  "https://myapp.com",             # your own domain
  "http://localhost:*",            # local development
]'''
_react = '''// src/lib/ai.ts
declare global { interface Window { tokenfair: any } }

export async function ask(messages, onToken) {
  try {
    return await window.tokenfair.chat(messages, { onToken });
  } catch (e) {
    return e.message; // already written for the user, in their language
  }
}'''

PAGES["lovable"] = dict(
    num="02", kicker_key="nav.lovable", kicker="Lovable & Bolt", active="/lovable",
    title="Free AI in your Lovable or Bolt app",
    lead="Paste one prompt. Your app gets AI with no backend of its own, and every user gets a fair daily share.",
    en=f'''
{h2("before", "Before you start")}
<p>You need a Tokenfair server that is running and has at least one free provider key. If you don't have one yet, follow <a href="/self-host">Self-hosting</a> and <a href="/keys">Free API keys</a> first. It takes about 20 minutes.</p>
{steps([("Find your browser key", "<p>It is the <code>TOKENFAIR_BROWSER_KEY</code> line in your server's <code>.env</code>. It starts with <code>tf_pk_</code>. This key is safe to put in a web page.</p>"),
        ("Allow your app's address", "<p>In <code>tokenfair.toml</code>, add your app's address to the browser key's <code>allowed_origins</code>, then restart with <code>docker compose up -d</code>.</p>" + code(_origins, "tokenfair.toml")),
        ("Paste the prompt", "<p>Copy the prompt below, replace the key, and paste it in Lovable's or Bolt's chat. The address is already filled in with this server.</p>")])}
{h2("prompt", "The prompt")}
{code(_prompt, "Prompt for Lovable or Bolt")}
{note("Nothing else is needed. The builder adds the script tag and a chat box. Your users sign in with your app's Supabase login, and Tokenfair counts each of them on their own.")}
{h2("bolt", "Bolt, v0 and plain HTML")}
<p>The same prompt works in Bolt. In v0, Cursor or a hand-written page, add the script tag yourself and call <code>tokenfair.chat()</code>. In a React or Vite project, a small helper keeps it tidy:</p>
{code(_react, "TypeScript")}
{h2("login", "Signed-in users and visitors")}
<p>If your app uses Supabase Auth (Lovable apps do), the script sends the user's session by itself. Each signed-in user gets <code>user_daily_requests</code>. People who are not signed in share a smaller allowance per IP, <code>anon_daily_requests</code>. Set <code>require_login = true</code> to turn visitors off.</p>
{h2("trouble", "If something doesn't work")}
{table(["What you see", "What to do"], [["This key only works on the website it was made for", "Add the exact address in the browser's address bar to <code>allowed_origins</code>, then restart."], ["All free AI sources are busy", "Every provider is out for the day or down. Add another free key on the <a href=\"/keys\">keys page</a>."], ["The reply never arrives", "Open <a href=\"/status\">/status</a> on your server and check that at least one provider is ready."], ["The builder added an OpenAI key", "Tell it: remove the OpenAI key, use window.tokenfair.chat only."]])}
''',
    ar=f'''
{h2("before", "قبل أن تبدأ")}
<p>تحتاج خادم Tokenfair يعمل وفيه مفتاح مجاني واحد على الأقل. إن لم يكن عندك بعد، اتبع <a href="/self-host">الاستضافة الذاتية</a> ثم <a href="/keys">مفاتيح API المجانية</a> أولًا. يأخذ ذلك نحو 20 دقيقة.</p>
{steps([("جد مفتاح المتصفح", "<p>هو سطر <code>TOKENFAIR_BROWSER_KEY</code> في ملف <code>.env</code> على خادمك، ويبدأ بـ <code>tf_pk_</code>. هذا المفتاح آمن داخل صفحة الويب.</p>"),
        ("اسمح بعنوان تطبيقك", "<p>في <code>tokenfair.toml</code>، أضف عنوان تطبيقك إلى <code>allowed_origins</code> في مفتاح المتصفح، ثم أعد التشغيل بالأمر <code>docker compose up -d</code>.</p>" + code(_origins, "tokenfair.toml", "ar")),
        ("الصق الأمر", "<p>انسخ الأمر أدناه، وضع مفتاحك مكان المفتاح المكتوب، والصقه في محادثة Lovable أو Bolt. العنوان معبأ مسبقًا بعنوان هذا الخادم.</p>")])}
{h2("prompt", "الأمر الجاهز")}
<p>الأمر بالإنجليزية لأن أدوات البناء تفهمه أدق بها.</p>
{code(_prompt, "Prompt for Lovable or Bolt", "ar")}
{note("لا تحتاج شيئًا آخر. تضيف أداة البناء وسم السكربت ونافذة المحادثة. يسجّل مستخدموك الدخول بحساب Supabase في تطبيقك، ويعدّ Tokenfair كل واحد منهم وحده.")}
{h2("bolt", "Bolt وv0 وصفحات HTML العادية")}
<p>الأمر نفسه يعمل في Bolt. في v0 أو Cursor أو صفحة تكتبها بنفسك، أضف وسم السكربت واستدعِ <code>tokenfair.chat()</code>. وفي مشروع React أو Vite، دالة صغيرة ترتب الأمر:</p>
{code(_react, "TypeScript", "ar")}
{h2("login", "المستخدمون المسجلون والزوار")}
<p>إذا كان تطبيقك يستعمل Supabase Auth (وتطبيقات Lovable تستعمله)، يرسل السكربت جلسة المستخدم وحده. كل مستخدم مسجّل يأخذ <code>user_daily_requests</code>. ومن لم يسجّل الدخول يأخذ حصة أصغر لكل عنوان IP، هي <code>anon_daily_requests</code>. ضع <code>require_login = true</code> لإيقاف الزوار.</p>
{h2("trouble", "إذا لم يعمل شيء")}
{table(["ما تراه", "ما تفعله"], [["هذا المفتاح لا يعمل إلا على الموقع الذي صُنع له", "أضف العنوان الظاهر في شريط المتصفح كما هو إلى <code>allowed_origins</code>، ثم أعد التشغيل."], ["كل مصادر الذكاء الاصطناعي المجانية مشغولة", "كل المزودين انتهت حصتهم اليوم أو متوقفون. أضف مفتاحًا مجانيًا آخر من <a href=\"/keys\">صفحة المفاتيح</a>."], ["الرد لا يصل", "افتح <a href=\"/status\">‎/status</a> على خادمك وتأكد أن مزودًا واحدًا على الأقل جاهز."], ["أضافت أداة البناء مفتاح OpenAI", "قل لها: احذف مفتاح OpenAI، واستعمل window.tokenfair.chat فقط."]])}
''')

# ---------------------------------------------------------------- Free API keys
_restart = "docker compose up -d"
_check = "curl -s https://ai.example.com/api/status"


def _key_page(slug, name, num, en_facts, ar_facts, en_steps, ar_steps, env, toml, en_extra="", ar_extra="", en_src="", ar_src=""):
    PAGES["keys/" + slug] = dict(
        num=num, kicker_key="nav.keys", kicker="Free API keys", active="/keys", parent=("/keys", "nav.keys", "Free API keys"),
        title=f"Get a free {name} API key", lead=f"Where to click, what the free plan gives you, and where the key goes.",
        en=f'''
{h2("free", "What is free")}
{facts(en_facts)}
<p class="checked mono">Checked on {CHECKED}. {en_src}</p>
{h2("steps", "Get the key")}
{steps(en_steps)}
{h2("paste", "Put it in Tokenfair")}
<p>Open <code>.env</code> on your server and fill in the line. Leave the others empty if you don't have them.</p>
{code(env, ".env")}
<p>The provider is already in <code>tokenfair.toml</code>. Set its daily numbers to the ones your account shows, so Tokenfair moves on just before the provider says no:</p>
{code(toml, "tokenfair.toml")}
<p>Restart, then check that the provider shows as ready:</p>
{code(_restart, "shell")}
{code(_check, "shell")}
{en_extra}
''',
        ar=f'''
{h2("free", "ما المجاني فيه")}
{facts(ar_facts)}
<p class="checked">تحققت منه في {CHECKED_AR}. {ar_src}</p>
{h2("steps", "احصل على المفتاح")}
{steps(ar_steps)}
{h2("paste", "ضعه في Tokenfair")}
<p>افتح ملف <code>.env</code> على خادمك واملأ السطر. اترك الأسطر الأخرى فارغة إن لم تكن عندك مفاتيحها.</p>
{code(env, ".env", "ar")}
<p>المزود موجود أصلًا في <code>tokenfair.toml</code>. ضع أرقامه اليومية كما تظهر في حسابك، لينتقل Tokenfair إلى غيره قبل أن يرفض المزود الطلب:</p>
{code(toml, "tokenfair.toml", "ar")}
<p>أعد التشغيل، ثم تأكد أن المزود ظاهر كجاهز:</p>
{code(_restart, "shell", "ar")}
{code(_check, "shell", "ar")}
{ar_extra}
''')


_key_page("groq", "Groq", "03.1",
    [("Card needed", "No"), ("Free limit", "100 requests a day and 10 a minute for <code>openai/gpt-oss-120b</code> and <code>gpt-oss-20b</code>, up to 200,000 tokens a day"), ("Your own numbers", ext("https://console.groq.com/settings/limits", "console.groq.com/settings/limits")), ("Key looks like", "<code>gsk_...</code>")],
    [("بطاقة بنكية", "لا"), ("الحد المجاني", "100 طلب في اليوم و10 في الدقيقة لنموذجي <code>openai/gpt-oss-120b</code> و<code>gpt-oss-20b</code>، حتى 200,000 كلمة في اليوم"), ("أرقام حسابك", ext("https://console.groq.com/settings/limits", "console.groq.com/settings/limits")), ("شكل المفتاح", "<code>gsk_...</code>")],
    [("Sign in", f"<p>Open {ext('https://console.groq.com')} and sign in with Google, GitHub or your email.</p>"),
     ("Create the key", f"<p>Open {ext('https://console.groq.com/keys', 'API Keys')} and press <b>Create API Key</b>. Name it <code>tokenfair</code>.</p>"),
     ("Copy it now", "<p>Groq shows the key only once. Copy it before you close the window.</p>")],
    [("سجّل الدخول", f"<p>افتح {ext('https://console.groq.com')} وسجّل الدخول بحساب Google أو GitHub أو بريدك.</p>"),
     ("أنشئ المفتاح", f"<p>افتح {ext('https://console.groq.com/keys', 'API Keys')} واضغط <b>Create API Key</b>. سمّه <code>tokenfair</code>.</p>"),
     ("انسخه فورًا", "<p>يعرض Groq المفتاح مرة واحدة فقط. انسخه قبل أن تغلق النافذة.</p>")],
    "GROQ_API_KEY=gsk_your_key_here",
    '''[[providers]]
name = "groq"
model = "openai/gpt-oss-120b"
daily_requests = 100
rpm = 10''',
    en_src=f"Source: {ext('https://console.groq.com/docs/rate-limits', 'Groq rate limits')}. Groq lowered these numbers before, so check your own page.",
    ar_src=f"المصدر: {ext('https://console.groq.com/docs/rate-limits', 'صفحة حدود Groq')}. خفّض Groq هذه الأرقام من قبل، فراجع صفحة حسابك.")

_key_page("gemini", "Google Gemini", "03.2",
    [("Card needed", "No"), ("Free models", "Gemini 3.8 Flash, 3.5 Flash-Lite, 2.5 Flash and more, marked free on Google's pricing page"), ("Free limit", "Different for each model and project. Google shows yours in AI Studio. Flash-Lite models have the most room."), ("Resets", "Midnight, Pacific time"), ("Good to know", "Google may use free-tier prompts to improve its products"), ("Key looks like", "<code>AIza...</code>")],
    [("بطاقة بنكية", "لا"), ("النماذج المجانية", "Gemini 3.8 Flash و3.5 Flash-Lite و2.5 Flash وغيرها، مكتوب بجانبها مجاني في صفحة أسعار Google"), ("الحد المجاني", "يختلف لكل نموذج ومشروع، ويعرضه Google لك في AI Studio. نماذج Flash-Lite أوسعها."), ("يتجدد", "منتصف الليل بتوقيت المحيط الهادئ"), ("للعلم", "قد يستعمل Google طلبات الخطة المجانية لتحسين منتجاته"), ("شكل المفتاح", "<code>AIza...</code>")],
    [("Open AI Studio", f"<p>Go to {ext('https://aistudio.google.com/apikey', 'aistudio.google.com/apikey')} and sign in with a Google account.</p>"),
     ("Create the key", "<p>Press <b>Create API key</b>. Pick an existing Google Cloud project or let AI Studio make one.</p>"),
     ("See your limits", f"<p>Open {ext('https://aistudio.google.com/rate-limit', 'the rate-limit page')} in AI Studio to see your numbers for each model.</p>")],
    [("افتح AI Studio", f"<p>اذهب إلى {ext('https://aistudio.google.com/apikey', 'aistudio.google.com/apikey')} وسجّل الدخول بحساب Google.</p>"),
     ("أنشئ المفتاح", "<p>اضغط <b>Create API key</b>. اختر مشروع Google Cloud موجودًا أو اترك AI Studio ينشئ واحدًا.</p>"),
     ("اعرف حدودك", f"<p>افتح {ext('https://aistudio.google.com/rate-limit', 'صفحة الحدود')} في AI Studio لترى أرقامك لكل نموذج.</p>")],
    "GEMINI_API_KEY=AIza_your_key_here",
    '''[[providers]]
name = "gemini"
model = "gemini-3.5-flash-lite"
daily_requests = 500   # use the number AI Studio shows you
rpm = 15''',
    en_src=f"Sources: {ext('https://ai.google.dev/gemini-api/docs/rate-limits', 'Gemini rate limits')} and Google's pricing page. Google does not publish fixed free numbers.",
    ar_src=f"المصادر: {ext('https://ai.google.dev/gemini-api/docs/rate-limits', 'صفحة حدود Gemini')} وصفحة الأسعار. لا ينشر Google أرقامًا ثابتة للخطة المجانية.",
    en_extra=note("If AI Studio says the API is not available in your country, skip Gemini. The other providers are enough to start."),
    ar_extra=note("إذا قال AI Studio إن الخدمة غير متاحة في بلدك، تجاوز Gemini. المزودون الآخرون يكفون للبداية."))

_key_page("cloudflare", "Cloudflare Workers AI", "03.3",
    [("Card needed", "No, on the Workers Free plan"), ("Free limit", "10,000 neurons a day, about 280 short replies with Llama 3.1 8B"), ("Resets", "00:00 UTC"), ("You need", "An Account ID and an API token")],
    [("بطاقة بنكية", "لا، في خطة Workers Free"), ("الحد المجاني", "10,000 وحدة (neuron) في اليوم، أي نحو 280 ردًا قصيرًا بنموذج Llama 3.1 8B"), ("يتجدد", "منتصف الليل بتوقيت UTC"), ("تحتاج", "معرّف الحساب (Account ID) ورمز API")],
    [("Create an account", f"<p>Sign up at {ext('https://dash.cloudflare.com/sign-up', 'dash.cloudflare.com')}. No domain is needed.</p>"),
     ("Copy your Account ID", "<p>In the dashboard, open <b>Workers &amp; Pages</b> (or <b>AI → Workers AI</b>). The Account ID is on the right side of the page. Copy it.</p>"),
     ("Make an API token", f"<p>Open {ext('https://dash.cloudflare.com/profile/api-tokens', 'My Profile → API Tokens')}, press <b>Create Token</b> and pick the <b>Workers AI</b> template. Create it and copy the token.</p>")],
    [("أنشئ حسابًا", f"<p>سجّل في {ext('https://dash.cloudflare.com/sign-up', 'dash.cloudflare.com')}. لا تحتاج نطاقًا.</p>"),
     ("انسخ معرّف الحساب", "<p>في لوحة التحكم، افتح <b>Workers &amp; Pages</b> (أو <b>AI ← Workers AI</b>). معرّف الحساب (Account ID) على يمين الصفحة. انسخه.</p>"),
     ("أنشئ رمز API", f"<p>افتح {ext('https://dash.cloudflare.com/profile/api-tokens', 'My Profile ← API Tokens')}، اضغط <b>Create Token</b> واختر قالب <b>Workers AI</b>. أنشئه وانسخ الرمز.</p>")],
    "CLOUDFLARE_ACCOUNT_ID=your_account_id\nCLOUDFLARE_API_TOKEN=your_token",
    '''[[providers]]
name = "cloudflare"
model = "@cf/meta/llama-3.1-8b-instruct"
daily_requests = 280    # Tokenfair counts requests; Cloudflare counts neurons''',
    en_src=f"Source: {ext('https://developers.cloudflare.com/workers-ai/platform/pricing/', 'Workers AI pricing')}.",
    ar_src=f"المصدر: {ext('https://developers.cloudflare.com/workers-ai/platform/pricing/', 'صفحة أسعار Workers AI')}.",
    en_extra=note("Neurons depend on the model and the reply length. Llama 3.1 8B costs 25,608 neurons per million input tokens and 75,147 per million output tokens, about 35 for a short reply, so 280 requests fit in a day. The 10,000 neurons are shared by everything on your account: lower the number if you also use Cloudflare for speech or images, or if Cloudflare refuses early."),
    ar_extra=note("عدد الوحدات يتغير حسب النموذج وطول الرد. يكلّف Llama 3.1 8B نحو 25,608 وحدة لكل مليون رمز داخل و75,147 لكل مليون رمز خارج، أي نحو 35 وحدة للرد القصير، فيتسع اليوم لـ 280 طلبًا. الوحدات العشرة آلاف مشتركة بين كل ما في حسابك: أنقص الرقم إذا استعملت Cloudflare للصوت أو الصور أيضًا، أو إذا رفض Cloudflare مبكرًا."))

_key_page("openrouter", "OpenRouter", "03.4",
    [("Card needed", "No"), ("Free limit", "50 requests a day and 20 a minute on free models. 1,000 a day once you have bought 10 credits in total."), ("Free model", "<code>openrouter/free</code> picks one of OpenRouter's free models for each request"), ("Key looks like", "<code>sk-or-...</code>")],
    [("بطاقة بنكية", "لا"), ("الحد المجاني", "50 طلبًا في اليوم و20 في الدقيقة على النماذج المجانية. و1,000 في اليوم إذا اشتريت 10 أرصدة أو أكثر في المجموع."), ("النموذج المجاني", "<code>openrouter/free</code> يختار أحد نماذج OpenRouter المجانية لكل طلب"), ("شكل المفتاح", "<code>sk-or-...</code>")],
    [("Sign in", f"<p>Open {ext('https://openrouter.ai')} and sign in.</p>"),
     ("Create the key", f"<p>Open {ext('https://openrouter.ai/settings/keys', 'Settings → Keys')} and press <b>Create Key</b>. You can set its credit limit to 0, so it can only use free models.</p>"),
     ("Copy it", "<p>Copy the key. It is shown once.</p>")],
    [("سجّل الدخول", f"<p>افتح {ext('https://openrouter.ai')} وسجّل الدخول.</p>"),
     ("أنشئ المفتاح", f"<p>افتح {ext('https://openrouter.ai/settings/keys', 'Settings ← Keys')} واضغط <b>Create Key</b>. يمكنك وضع حد الرصيد 0، فلا يستعمل إلا النماذج المجانية.</p>"),
     ("انسخه", "<p>انسخ المفتاح، فهو يظهر مرة واحدة.</p>")],
    "OPENROUTER_API_KEY=sk-or-your_key_here",
    '''[[providers]]
name = "openrouter"
model = "openrouter/free"
daily_requests = 50
rpm = 20''',
    en_src=f"Sources: {ext('https://openrouter.ai/docs/api_reference/limits', 'OpenRouter limits')} and the {ext('https://openrouter.ai/models/openrouter/free', 'openrouter/free')} page.",
    ar_src=f"المصادر: {ext('https://openrouter.ai/docs/api_reference/limits', 'صفحة حدود OpenRouter')} وصفحة {ext('https://openrouter.ai/models/openrouter/free', 'openrouter/free')}.",
    en_extra=note("Some free models are run by companies that may keep prompts. If a free model returns an error about data policy, check the privacy settings in your OpenRouter account."),
    ar_extra=note("بعض النماذج المجانية تشغّلها شركات قد تحتفظ بالطلبات. إذا أرجع نموذج مجاني خطأً عن سياسة البيانات، راجع إعدادات الخصوصية في حسابك على OpenRouter."))

_key_page("mistral", "Mistral", "03.5",
    [("Card needed", "No"), ("Plan", "Experiment, free"), ("You need", "A verified phone number, one free plan per number"), ("Free limit", "1 request a second, 500,000 tokens a minute, 1 billion tokens a month, no daily cap"), ("Good to know", "Requests on this plan may be used to train Mistral's models")],
    [("بطاقة بنكية", "لا"), ("الخطة", "Experiment، مجانية"), ("تحتاج", "رقم هاتف موثّق، وخطة مجانية واحدة لكل رقم"), ("الحد المجاني", "طلب واحد في الثانية، 500,000 رمز في الدقيقة، مليار رمز في الشهر، بلا حد يومي"), ("للعلم", "قد تُستعمل الطلبات في هذه الخطة لتدريب نماذج Mistral")],
    [("Create an account", f"<p>Sign up at {ext('https://console.mistral.ai')}.</p>"),
     ("Choose Experiment", "<p>Open <b>Subscription</b> and press <b>Experiment for free</b>. Mistral asks you to verify a phone number, then to accept its terms. That step is yours to read and accept.</p>"),
     ("Create the key", "<p>Open <b>API Keys</b>, press <b>Create new key</b> and copy it.</p>")],
    [("أنشئ حسابًا", f"<p>سجّل في {ext('https://console.mistral.ai')}.</p>"),
     ("اختر Experiment", "<p>افتح <b>Subscription</b> واضغط <b>Experiment for free</b>. يطلب Mistral توثيق رقم هاتف ثم الموافقة على شروطه، وهذه خطوة تقرؤها وتوافق عليها أنت.</p>"),
     ("أنشئ المفتاح", "<p>افتح <b>API Keys</b>، اضغط <b>Create new key</b> وانسخه.</p>")],
    "MISTRAL_API_KEY=your_key_here",
    '''[[providers]]
name = "mistral"
model = "mistral-small-latest"
rpm = 60   # 1 request a second; your console's Limits page shows your own numbers''',
    en_src=f"Sources: {ext('https://help.mistral.ai/en/articles/450104-how-can-i-try-the-api-for-free-with-the-experiment-plan', 'Mistral help: the Experiment plan')} and {ext('https://help.mistral.ai/en/articles/225174-what-are-the-limits-of-the-free-tier', 'the limits of the free tier')}.",
    ar_src=f"المصادر: {ext('https://help.mistral.ai/en/articles/450104-how-can-i-try-the-api-for-free-with-the-experiment-plan', 'مساعدة Mistral: خطة Experiment')} و{ext('https://help.mistral.ai/en/articles/225174-what-are-the-limits-of-the-free-tier', 'حدود الخطة المجانية')}.")

_key_page("ollama", "Ollama (local)", "03.6",
    [("Card needed", "No"), ("Free limit", "None. The model runs on your own server."), ("You need", "Enough memory: about 4 GB for a 3B model"), ("Key", "None")],
    [("بطاقة بنكية", "لا"), ("الحد المجاني", "لا حد. النموذج يعمل على خادمك."), ("تحتاج", "ذاكرة كافية: نحو 4 GB لنموذج بحجم 3B"), ("المفتاح", "لا يوجد")],
    [("Start Ollama", "<p>It is already in <code>docker-compose.yml</code>, turned off. Start it:</p>" + code("docker compose --profile ollama up -d", "shell")),
     ("Download a model", "<p>A small model answers in a few seconds on a 4-core Arm server:</p>" + code("docker compose exec ollama ollama pull llama3.2", "shell")),
     ("Turn it on", "<p>In <code>tokenfair.toml</code>, change <code>enabled = false</code> to <code>true</code> under <code>ollama</code>. It is last in the default route, so it answers when every free provider is out.</p>")],
    [("شغّل Ollama", "<p>هو موجود في <code>docker-compose.yml</code> لكنه متوقف. شغّله:</p>" + code("docker compose --profile ollama up -d", "shell", "ar")),
     ("نزّل نموذجًا", "<p>النموذج الصغير يجيب في ثوانٍ على خادم Arm بأربع أنوية:</p>" + code("docker compose exec ollama ollama pull llama3.2", "shell", "ar")),
     ("فعّله", "<p>في <code>tokenfair.toml</code>، غيّر <code>enabled = false</code> إلى <code>true</code> تحت <code>ollama</code>. هو آخر المسار الافتراضي، فيجيب حين تنفد حصص كل المزودين المجانيين.</p>")],
    "# Ollama needs no key",
    '''[[providers]]
name = "ollama"
base_url = "http://ollama:11434/v1"
model = "llama3.2"
enabled = true''',
    en_src="Ollama is open source and runs offline.", ar_src="Ollama مفتوح المصدر ويعمل دون إنترنت.")

_kc = [("/keys/groq", "Groq", "Fast replies. No card."), ("/keys/gemini", "Google Gemini", "Strong in Arabic. No card."), ("/keys/cloudflare", "Cloudflare Workers AI", "10,000 neurons a day. No card."), ("/keys/openrouter", "OpenRouter", "Many free models behind one key."), ("/keys/mistral", "Mistral", "Free plan with a phone number."), ("/keys/ollama", "Ollama", "A local model, no limits, no key.")]
_kc_ar = [("/keys/groq", "Groq", "ردود سريعة، بلا بطاقة."), ("/keys/gemini", "Google Gemini", "قوي بالعربية، بلا بطاقة."), ("/keys/cloudflare", "Cloudflare Workers AI", "10,000 وحدة يوميًا، بلا بطاقة."), ("/keys/openrouter", "OpenRouter", "نماذج مجانية كثيرة بمفتاح واحد."), ("/keys/mistral", "Mistral", "خطة مجانية برقم هاتف."), ("/keys/ollama", "Ollama", "نموذج محلي، بلا حدود وبلا مفتاح.")]
PAGES["keys"] = dict(
    num="03", kicker_key="nav.keys", kicker="Free API keys", active="/keys",
    title="Get free AI API keys", lead="Six providers, step by step. Each one takes a few minutes, and none needs a card.",
    en=f'''
{h2("pick", "Pick a provider")}
{cards(_kc)}
{h2("how", "How many do I need?")}
<p>One is enough to start. Each extra key adds its free quota to the pool, and Tokenfair moves to the next one when a provider runs out or fails. Groq, Gemini and Cloudflare together cover most small apps.</p>
{note("Free limits change often. Every guide says when it was checked and links to the provider's own page. The numbers in your account are the ones that count.")}
{h2("rules", "Use your own keys")}
<p>Each person who installs Tokenfair uses their own keys, and each provider's terms still apply. Tokenfair never sends your keys anywhere except to the provider they belong to.</p>
''',
    ar=f'''
{h2("pick", "اختر مزودًا")}
{cards(_kc_ar)}
{h2("how", "كم مفتاحًا أحتاج؟")}
<p>مفتاح واحد يكفي للبداية. كل مفتاح إضافي يضيف حصته المجانية إلى المخزون، وينتقل Tokenfair إلى التالي حين تنفد حصة مزود أو يتعطل. Groq وGemini وCloudflare معًا تكفي أغلب التطبيقات الصغيرة.</p>
{note("الحدود المجانية تتغير كثيرًا. كل دليل يذكر متى تحققت منه ويضع رابط صفحة المزود نفسه. والأرقام التي في حسابك هي المعتمدة.")}
{h2("rules", "استعمل مفاتيحك أنت")}
<p>كل من يثبّت Tokenfair يستعمل مفاتيحه، وشروط كل مزود تبقى سارية. لا يرسل Tokenfair مفاتيحك إلى أي مكان غير المزود صاحب المفتاح.</p>
''')

# ---------------------------------------------------------------- Providers
_prov_en = [
    ["<a href=\"/keys/groq\">Groq</a>", "100 a day, 10 a minute (gpt-oss)", "Rolling, per minute and per day", "No"],
    ["<a href=\"/keys/gemini\">Gemini</a>", "Set per model in AI Studio", "Midnight Pacific", "No"],
    ["<a href=\"/keys/cloudflare\">Cloudflare</a>", "10,000 neurons a day", "00:00 UTC", "No"],
    ["<a href=\"/keys/openrouter\">OpenRouter</a>", "50 a day, 20 a minute", "Daily", "No"],
    ["<a href=\"/keys/mistral\">Mistral</a>", "1 a second, 1 billion tokens a month", "Monthly", "No, phone number"],
    ["<a href=\"/keys/ollama\">Ollama</a>", "No limit, your hardware", "Never", "No"],
]
_prov_ar = [
    ["<a href=\"/keys/groq\">Groq</a>", "100 في اليوم و10 في الدقيقة (gpt-oss)", "متجدد كل دقيقة وكل يوم", "لا"],
    ["<a href=\"/keys/gemini\">Gemini</a>", "يحدده AI Studio لكل نموذج", "منتصف الليل بتوقيت المحيط الهادئ", "لا"],
    ["<a href=\"/keys/cloudflare\">Cloudflare</a>", "10,000 وحدة في اليوم", "منتصف الليل UTC", "لا"],
    ["<a href=\"/keys/openrouter\">OpenRouter</a>", "50 في اليوم و20 في الدقيقة", "يوميًا", "لا"],
    ["<a href=\"/keys/mistral\">Mistral</a>", "طلب في الثانية، مليار رمز في الشهر", "شهريًا", "لا، رقم هاتف"],
    ["<a href=\"/keys/ollama\">Ollama</a>", "بلا حد، حسب جهازك", "لا يتجدد", "لا"],
]
_any = '''[[providers]]
name = "my-provider"
base_url = "https://api.example.com/v1"   # any OpenAI-compatible address
api_key = "${MY_PROVIDER_KEY}"
model = "model-name"
daily_requests = 500
rpm = 20'''
PAGES["providers"] = dict(
    num="04", kicker_key="nav.providers", kicker="Providers", active=None,
    title="Free AI providers", lead="Which free sources Tokenfair pools, what each one gives, and how it picks between them.",
    en=f'''
{h2("table", "At a glance")}
{table(["Provider", "Free limit", "Resets", "Card"], _prov_en)}
<p class="checked mono">Checked on {CHECKED} on each provider's own page. Free limits change, so the guides link to the source.</p>
{h2("order", "How Tokenfair picks one")}
<p>Each request goes through a route: a list of providers in order. Tokenfair skips a provider that has reached the daily numbers you set, one that is resting after an error, and one without a key. If the chosen one fails, the next one answers in the same request, so the person never sees the failure.</p>
{steps([("Out of quota", "<p>The provider said 429 or reached your daily number. It rests until it renews.</p>"), ("Down or slow", "<p>A 5xx or a timeout. It rests for a short while, then Tokenfair tries it again.</p>"), ("Key refused", "<p>A 401 or 403. It rests for 10 minutes and the dashboard shows why.</p>")])}
{h2("others", "Other providers")}
<p>Any service that speaks the OpenAI API can be added in a few lines. Cerebras, for example, gives new accounts trial credits that run out after 30 days, so it is not in the default list.</p>
{code(_any, "tokenfair.toml")}
''',
    ar=f'''
{h2("table", "نظرة سريعة")}
{table(["المزود", "الحد المجاني", "يتجدد", "بطاقة"], _prov_ar)}
<p class="checked">تحققت منها في {CHECKED_AR} من صفحة كل مزود. الحدود المجانية تتغير، لذلك تضع الأدلة رابط المصدر.</p>
{h2("order", "كيف يختار Tokenfair مزودًا")}
<p>كل طلب يمر عبر مسار: قائمة مزودين بالترتيب. يتخطى Tokenfair المزود الذي بلغ الأرقام اليومية التي وضعتها، والذي يستريح بعد خطأ، والذي بلا مفتاح. وإذا تعطل المزود المختار، يجيب التالي في الطلب نفسه، فلا يرى الشخص العطل.</p>
{steps([("نفدت الحصة", "<p>أرجع المزود 429 أو بلغ رقمك اليومي. يستريح حتى تتجدد حصته.</p>"), ("متوقف أو بطيء", "<p>خطأ 5xx أو انتهاء المهلة. يستريح قليلًا ثم يجربه Tokenfair من جديد.</p>"), ("رُفض المفتاح", "<p>خطأ 401 أو 403. يستريح 10 دقائق وتبيّن لوحة التحكم السبب.</p>")])}
{h2("others", "مزودون آخرون")}
<p>أي خدمة تتكلم بواجهة OpenAI تضاف في بضعة أسطر. Cerebras مثلًا يعطي الحسابات الجديدة رصيدًا تجريبيًا ينتهي بعد 30 يومًا، لذلك ليس في القائمة الافتراضية.</p>
{code(_any, "tokenfair.toml", "ar")}
''')

# ---------------------------------------------------------------- Self-hosting
_ports = '''sudo iptables -I INPUT 6 -m state --state NEW -p tcp --dport 80 -j ACCEPT
sudo iptables -I INPUT 6 -m state --state NEW -p tcp --dport 443 -j ACCEPT
sudo netfilter-persistent save'''
_docker = '''curl -fsSL https://get.docker.com | sudo sh
sudo usermod -aG docker $USER && newgrp docker'''
_install = '''git clone https://github.com/FirasMzoughi/tokenfair
cd tokenfair
./install.sh'''
_update = '''cd tokenfair
git pull
docker compose up -d --build'''
_backup = '''docker compose cp tokenfair:/data/usage.json ./usage-backup.json'''
_bare = '''cargo build --release
./target/release/tokenfair tokenfair.toml'''
PAGES["self-host"] = dict(
    num="05", kicker_key="nav.selfhost", kicker="Self-hosting", active=None,
    title="Run Tokenfair on a free server", lead="From an empty server to HTTPS and a working gateway, with one command in the middle.",
    en=f'''
{h2("server", "1. Get a server")}
<p>Any Linux server with 1 GB of memory works; Tokenfair itself uses about 6 MB. Oracle Cloud's {ext("https://www.oracle.com/cloud/free/", "Always Free tier")} includes Arm servers at no cost. Check the allowance on that page when you sign up, and if Oracle asks for a card, that is between you and Oracle.</p>
{steps([("Create the instance", "<p>In Oracle Cloud, open <b>Compute → Instances → Create instance</b>. Pick <b>Ubuntu</b> and the <b>Ampere</b> (Arm) shape marked Always Free. Add your SSH key.</p>"),
        ("Open ports 80 and 443", "<p>In the instance's <b>Virtual Cloud Network → Security List</b>, add ingress rules for TCP 80 and 443 from <code>0.0.0.0/0</code>. Oracle's Ubuntu images also block them inside the server:</p>" + code(_ports, "shell")),
        ("Connect", "<p>Connect with <code>ssh ubuntu@YOUR_IP</code>.</p>")])}
{h2("install", "2. Install")}
<p>Install Docker, then run the installer. It creates <code>.env</code> with new Tokenfair keys, asks for your domain, and starts Tokenfair with Caddy for HTTPS.</p>
{code(_docker, "shell")}
{code(_install, "shell")}
{h2("domain", "3. Your address and HTTPS")}
<p>Point a domain or subdomain (for example <code>ai.yoursite.com</code>) to the server's IP with an <b>A</b> record. Put the same name in <code>TOKENFAIR_DOMAIN</code> in <code>.env</code>. Caddy gets and renews the certificate by itself.</p>
{note("No domain yet? Free subdomain services work too. Or test on the server's IP first: set TOKENFAIR_DOMAIN=:80 and Tokenfair answers over plain HTTP on any address.")}
{h2("keys", "4. Add free keys")}
<p>Follow the <a href="/keys">free API keys</a> guides and fill in <code>.env</code>. Then run <code>docker compose up -d</code> and open your address. The home page shows whether each provider is ready.</p>
{h2("update", "Update and back up")}
{code(_update, "shell")}
<p>Counters live in one JSON file in the <code>tokenfair-data</code> volume. Copy it out if you want a backup:</p>
{code(_backup, "shell")}
{h2("bare", "Without Docker")}
<p>Tokenfair is a single program. Build it with Rust and run it with your config file. Put any HTTPS proxy in front of it.</p>
{code(_bare, "shell")}
''',
    ar=f'''
{h2("server", "١. احصل على خادم")}
<p>أي خادم Linux فيه 1 GB من الذاكرة يكفي، فـ Tokenfair نفسه يستعمل نحو 6 MB. خطة {ext("https://www.oracle.com/cloud/free/", "Always Free")} في Oracle Cloud تشمل خوادم Arm مجانًا. راجع حدودها في تلك الصفحة عند التسجيل، وإن طلبت Oracle بطاقة فذلك قرارك معها.</p>
{steps([("أنشئ الخادم", "<p>في Oracle Cloud، افتح <b>Compute ← Instances ← Create instance</b>. اختر <b>Ubuntu</b> وشكل <b>Ampere</b> (Arm) المكتوب بجانبه Always Free. أضف مفتاح SSH الخاص بك.</p>"),
        ("افتح المنفذين 80 و443", "<p>في <b>Virtual Cloud Network ← Security List</b> الخاصة بالخادم، أضف قواعد دخول لـ TCP 80 و443 من <code>0.0.0.0/0</code>. وصور Ubuntu في Oracle تغلقهما داخل الخادم أيضًا:</p>" + code(_ports, "shell", "ar")),
        ("اتصل بالخادم", "<p>اتصل بالأمر <code>ssh ubuntu@YOUR_IP</code>.</p>")])}
{h2("install", "٢. التثبيت")}
<p>ثبّت Docker، ثم شغّل سكربت التثبيت. يصنع ملف <code>.env</code> بمفاتيح Tokenfair جديدة، ويسألك عن نطاقك، ويشغّل Tokenfair مع Caddy لـ HTTPS.</p>
{code(_docker, "shell", "ar")}
{code(_install, "shell", "ar")}
{h2("domain", "٣. عنوانك وHTTPS")}
<p>وجّه نطاقًا أو نطاقًا فرعيًا (مثل <code>ai.yoursite.com</code>) إلى عنوان IP الخادم بسجل <b>A</b>. وضع الاسم نفسه في <code>TOKENFAIR_DOMAIN</code> داخل <code>.env</code>. يحصل Caddy على الشهادة ويجددها وحده.</p>
{note("ليس عندك نطاق بعد؟ خدمات النطاقات الفرعية المجانية تعمل أيضًا. أو جرّب على عنوان IP الخادم أولًا: ضع TOKENFAIR_DOMAIN=:80 فيجيب Tokenfair عبر HTTP العادي على أي عنوان.")}
{h2("keys", "٤. أضف المفاتيح المجانية")}
<p>اتبع أدلة <a href="/keys">مفاتيح API المجانية</a> واملأ ملف <code>.env</code>. ثم شغّل <code>docker compose up -d</code> وافتح عنوانك. الصفحة الرئيسية تبيّن هل كل مزود جاهز.</p>
{h2("update", "التحديث والنسخ الاحتياطي")}
{code(_update, "shell", "ar")}
<p>العدادات في ملف JSON واحد داخل وحدة التخزين <code>tokenfair-data</code>. انسخه إن أردت نسخة احتياطية:</p>
{code(_backup, "shell", "ar")}
{h2("bare", "دون Docker")}
<p>Tokenfair برنامج واحد. ابنه بـ Rust وشغّله بملف الإعدادات، وضع أي وسيط HTTPS أمامه.</p>
{code(_bare, "shell", "ar")}
''')


def faq(items):
    return '<div class="faq">' + "".join(f'<details><summary>{q}</summary><div>{a}</div></details>' for q, a in items) + "</div>"


# ---------------------------------------------------------------- FAQ
PAGES["faq"] = dict(
    num="06", kicker_key="nav.faq", kicker="FAQ", active=None,
    title="Questions and answers", lead="Short answers to what people ask before they install Tokenfair.",
    en=f'''
{h2("basics", "The basics")}
{faq([("Is it really free?", "<p>Tokenfair is free and open source under the MIT license. The AI comes from the providers' free plans, with your own keys. You pay nothing unless you choose a paid plan with a provider.</p>"),
      ("Is pooling free plans allowed?", "<p>You use your own keys for your own app, and each provider's terms still apply. Tokenfair does not collect other people's keys and does not resell anything. Read each provider's terms before you launch.</p>"),
      ("Can I run a real product on it?", "<p>Free plans can change or shrink without notice, so treat them as a way to start and to test. When your app grows, add a paid key as one more provider and keep the same per-user shares.</p>"),
      ("What happens when every provider is out?", "<p>The person gets a short, kind message in their language with the time it renews. Add Ollama as the last provider and there is always an answer.</p>")])}
{h2("apps", "Your app")}
{faq([("Do I need Supabase?", "<p>No. With Supabase, each signed-in user gets their own share. Without it, use a server key and send your own user id, or let visitors share a per-IP allowance.</p>"),
      ("Does it work outside Lovable and Bolt?", "<p>Yes. Any app that can call the OpenAI API works: Node, Python, Go, PHP, mobile apps, n8n and more. See the <a href=\"/docs\">docs</a>.</p>"),
      ("Can people steal the browser key?", "<p>They can read it, but it only works from the sites in its allowed list, and every user and visitor has a daily cap. The providers' keys never leave your server.</p>"),
      ("Which languages do the messages use?", "<p>The pages come in 20 languages. The messages people see when a share runs out come in the same 20, picked from their browser or their prompt.</p>")])}
{h2("compare", "Compared with others")}
{faq([("How is it different from LiteLLM or OpenRouter?", "<p>Those serve one developer. Tokenfair serves the people using your app: each signed-in person has their own daily share, and the browser key is safe in a web page. You can also put Tokenfair in front of LiteLLM.</p>"),
      ("Will there be a hosted version?", "<p>Maybe later, for people who don't want a server. For now everything runs on your own machine.</p>")])}
''',
    ar=f'''
{h2("basics", "الأساسيات")}
{faq([("هل هو مجاني فعلًا؟", "<p>Tokenfair مجاني ومفتوح المصدر برخصة MIT. والذكاء الاصطناعي يأتي من الخطط المجانية للمزودين، بمفاتيحك أنت. لا تدفع شيئًا إلا إذا اخترت خطة مدفوعة عند مزود.</p>"),
      ("هل تجميع الخطط المجانية مسموح؟", "<p>أنت تستعمل مفاتيحك لتطبيقك، وشروط كل مزود تبقى سارية. لا يجمع Tokenfair مفاتيح الآخرين ولا يعيد بيع أي شيء. اقرأ شروط كل مزود قبل الإطلاق.</p>"),
      ("هل أبني عليه منتجًا حقيقيًا؟", "<p>الخطط المجانية قد تتغير أو تصغر دون إنذار، فاعتبرها طريقة للبداية والتجربة. حين يكبر تطبيقك، أضف مفتاحًا مدفوعًا كمزود إضافي وتبقى حصص المستخدمين كما هي.</p>"),
      ("ماذا يحدث حين تنفد حصص كل المزودين؟", "<p>يرى الشخص رسالة قصيرة ولطيفة بلغته مع وقت التجدد. أضف Ollama كآخر مزود فيبقى هناك جواب دائمًا.</p>")])}
{h2("apps", "تطبيقك")}
{faq([("هل أحتاج Supabase؟", "<p>لا. مع Supabase يأخذ كل مستخدم مسجّل حصته. ودونه استعمل مفتاح الخادم وأرسل معرّف المستخدم بنفسك، أو اترك الزوار يتشاركون حصة لكل عنوان IP.</p>"),
      ("هل يعمل خارج Lovable وBolt؟", "<p>نعم. أي تطبيق يستطيع استدعاء واجهة OpenAI يعمل: Node وPython وGo وPHP وتطبيقات الهاتف وn8n وغيرها. انظر <a href=\"/docs\">التوثيق</a>.</p>"),
      ("هل يمكن سرقة مفتاح المتصفح؟", "<p>يمكن قراءته، لكنه لا يعمل إلا من المواقع المسموحة، ولكل مستخدم وزائر حد يومي. ومفاتيح المزودين لا تغادر خادمك أبدًا.</p>"),
      ("بأي لغة تظهر الرسائل؟", "<p>الصفحات بعشرين لغة، ورسائل انتهاء الحصة بالعشرين نفسها، تُختار من لغة المتصفح أو من نص الطلب.</p>")])}
{h2("compare", "مقارنة بغيره")}
{faq([("ما الفرق بينه وبين LiteLLM أو OpenRouter؟", "<p>تلك تخدم مطورًا واحدًا. Tokenfair يخدم من يستعمل تطبيقك: لكل شخص مسجّل حصته اليومية، ومفتاح المتصفح آمن داخل الصفحة. ويمكنك وضع Tokenfair أمام LiteLLM أيضًا.</p>"),
      ("هل ستكون هناك نسخة مستضافة؟", "<p>ربما لاحقًا، لمن لا يريد خادمًا. الآن كل شيء يعمل على جهازك أنت.</p>")])}
''')

# ---------------------------------------------------------------- Changelog
PAGES["changelog"] = dict(
    num="07", kicker_key="nav.changelog", kicker="Changelog", active=None,
    title="Changelog", lead="What changed in each version. Newest first.",
    en=f'''
{h2("v010", "0.1.0 · December 2026")}
<p class="mono checked">First version, not tagged yet.</p>
<ul>
<li>One Rust program, about 5 MB, with an OpenAI-compatible <code>/v1/chat/completions</code> and streaming.</li>
<li>Pools Groq, Gemini, Cloudflare Workers AI, OpenRouter, Mistral and Ollama, and moves to the next provider on 429, 5xx or a timeout.</li>
<li>Daily request and token shares for each signed-in Supabase user, each visitor and the whole app.</li>
<li>Browser keys locked to your domains, and a one-line SDK for Lovable and Bolt.</li>
<li>Kind messages in 20 languages when a share runs out, with the time it renews.</li>
<li>An Arabic route, Telegram alerts before a provider runs dry, a dashboard and a public status page.</li>
<li>A website in 20 languages, with guides for free API keys and self-hosting.</li>
<li>Optional extras: an answer cache for repeated questions, one reply style for all providers, a route and settings for each app, a content filter with Groq's free safety model, and users' own provider keys.</li>
<li>Mobile keys for phone apps, which send no <code>Origin</code>, counted per signed-in user or per install.</li>
<li>Speech to text, text to speech and images on free quotas (Groq Whisper and Orpheus, Cloudflare Whisper and FLUX.1 schnell), off until you turn them on.</li>
<li>Quota alerts by webhook too (Discord, Slack, ntfy or any JSON URL), with a test button and <code>tokenfair alert-test</code>.</li>
<li>Ready libraries for Flutter (Dart) and JavaScript.</li>
<li>Corrected free limits: Cloudflare gives about 280 short chat replies a day, not 1,000, and Mistral's free plan allows 1 request a second.</li>
</ul>
{h2("next", "Next")}
<ul><li>Arabic model tests, to pick the best free model for Arabic.</li><li>A pre-built Docker image and release files.</li><li>A hosted version, later, for people who don't want a server.</li></ul>
''',
    ar=f'''
{h2("v010", "0.1.0 · ديسمبر 2026")}
<p class="checked">الإصدار الأول، لم يُوسم بعد.</p>
<ul>
<li>برنامج Rust واحد، نحو 5 MB، بواجهة <code>/v1/chat/completions</code> متوافقة مع OpenAI مع البث المباشر.</li>
<li>يجمع Groq وGemini وCloudflare Workers AI وOpenRouter وMistral وOllama، وينتقل للمزود التالي عند 429 أو 5xx أو انتهاء المهلة.</li>
<li>حصص يومية من الطلبات والكلمات لكل مستخدم Supabase مسجّل، ولكل زائر، وللتطبيق كله.</li>
<li>مفاتيح متصفح مقفلة على نطاقاتك، ومكتبة بسطر واحد لـ Lovable وBolt.</li>
<li>رسائل لطيفة بعشرين لغة حين تنفد الحصة، مع وقت تجددها.</li>
<li>مسار للعربية، وتنبيهات تيليغرام قبل أن تنفد حصة مزود، ولوحة تحكم، وصفحة حالة عامة.</li>
<li>موقع بعشرين لغة، مع أدلة لمفاتيح API المجانية والاستضافة الذاتية.</li>
<li>إضافات اختيارية: ذاكرة للأسئلة المتكررة، وأسلوب رد واحد لكل المزودين، ومسار وإعدادات لكل تطبيق، وفلتر محتوى بنموذج Groq المجاني للسلامة، ومفاتيح المستخدمين الخاصة.</li>
<li>مفاتيح هاتف لتطبيقات الجوال التي لا ترسل <code>Origin</code>، تُحسب لكل مستخدم مسجّل أو لكل تثبيت.</li>
<li>تحويل الكلام إلى نص وقراءة النص بصوت والصور بحصص مجانية (Whisper وOrpheus من Groq، وWhisper وFLUX.1 schnell من Cloudflare)، متوقفة حتى تشغّلها.</li>
<li>تنبيهات الحصة عبر webhook أيضًا (Discord أو Slack أو ntfy أو أي عنوان JSON)، مع زر تجربة والأمر <code>tokenfair alert-test</code>.</li>
<li>مكتبات جاهزة لـ Flutter (Dart) وJavaScript.</li>
<li>تصحيح الحدود المجانية: Cloudflare يعطي نحو 280 ردًا قصيرًا في اليوم لا 1,000، وخطة Mistral المجانية تسمح بطلب واحد في الثانية.</li>
</ul>
{h2("next", "القادم")}
<ul><li>اختبار النماذج بالعربية لاختيار أفضل نموذج مجاني لها.</li><li>صورة Docker جاهزة وملفات إصدار.</li><li>نسخة مستضافة لاحقًا لمن لا يريد خادمًا.</li></ul>
''')

# ---------------------------------------------------------------- Privacy
PAGES["privacy"] = dict(
    num="08", kicker_key="nav.privacy", kicker="Privacy", active=None,
    title="Privacy", lead="What Tokenfair keeps, what it sends, and what it never does.",
    en=f'''
{h2("never", "What it never does")}
<ul><li>No analytics, no tracking, no cookies, no calls home. The project counts downloads only from GitHub and Docker numbers.</li><li>It does not store prompts or replies on disk. With <code>[cache]</code> on, answers to repeated questions stay in memory for <code>ttl_secs</code> and are gone on restart.</li><li>It never logs or keeps a user's own provider key.</li><li>It does not send your keys anywhere except to the provider they belong to.</li></ul>
{h2("keeps", "What it keeps, for one day")}
{table(["Data", "Why", "How long"], [["Request and token counts per user id", "To give each person their share", "Until midnight UTC"], ["The IP address of visitors who are not signed in", "To give visitors a share", "Until midnight UTC"], ["Each provider's counts and last error", "To pick a provider and show the dashboard", "Until midnight UTC"]])}
<p>All of it sits in one JSON file on the server of whoever runs Tokenfair.</p>
{h2("sends", "Where prompts go")}
<p>A prompt goes to one provider, which answers it. That provider's privacy policy applies. On free plans, Google (Gemini) and Mistral say they may use prompts to improve their models. Use Ollama if prompts must stay on your server. With <code>[moderation]</code> on, each message is also sent to Groq to be checked. With <code>[media]</code> on, recordings, texts to read aloud and image prompts go the same way to the speech or image provider, and are not stored. Alerts carry only provider names and counts, never prompts or user ids.</p>
{h2("browser", "In your browser")}
<p>This website keeps your chosen language in your browser. The playground keeps the key you paste only in the current tab, and the dashboard does the same with the admin key.</p>
''',
    ar=f'''
{h2("never", "ما لا يفعله أبدًا")}
<ul><li>لا إحصاءات ولا تتبع ولا ملفات تعريف ارتباط ولا اتصال بنا. يعدّ المشروع التحميلات من أرقام GitHub وDocker فقط.</li><li>لا يحفظ الطلبات ولا الردود على القرص. ومع تشغيل <code>[cache]</code> تبقى إجابات الأسئلة المتكررة في الذاكرة طوال <code>ttl_secs</code> وتزول عند إعادة التشغيل.</li><li>لا يسجّل مفتاح المستخدم الخاص ولا يحفظه أبدًا.</li><li>لا يرسل مفاتيحك إلى أي مكان غير المزود صاحب المفتاح.</li></ul>
{h2("keeps", "ما يحفظه ليوم واحد")}
{table(["البيانات", "لماذا", "إلى متى"], [["عدد الطلبات والكلمات لكل معرّف مستخدم", "ليأخذ كل شخص حصته", "حتى منتصف الليل UTC"], ["عنوان IP للزوار غير المسجلين", "ليأخذ الزوار حصة", "حتى منتصف الليل UTC"], ["أرقام كل مزود وآخر خطأ له", "لاختيار المزود وعرض لوحة التحكم", "حتى منتصف الليل UTC"]])}
<p>كل ذلك في ملف JSON واحد على خادم من يشغّل Tokenfair.</p>
{h2("sends", "أين تذهب الطلبات")}
<p>يذهب الطلب إلى مزود واحد يجيب عنه، وتنطبق سياسة خصوصية ذلك المزود. في الخطط المجانية، يقول Google (Gemini) وMistral إنهما قد يستعملان الطلبات لتحسين نماذجهما. استعمل Ollama إذا يجب أن تبقى الطلبات على خادمك. ومع تشغيل <code>[moderation]</code> تُرسل كل رسالة أيضًا إلى Groq لفحصها. ومع تشغيل <code>[media]</code> تذهب التسجيلات والنصوص المقروءة ووصف الصور بالطريقة نفسها إلى مزود الصوت أو الصور، ولا تُحفظ. والتنبيهات لا تحمل إلا أسماء المزودين والأعداد، ولا تحمل الطلبات ولا معرّفات المستخدمين.</p>
{h2("browser", "في متصفحك")}
<p>يحفظ هذا الموقع اللغة التي اخترتها في متصفحك. وصفحة التجربة تحفظ المفتاح الذي تلصقه في التبويب الحالي فقط، ولوحة التحكم تفعل الشيء نفسه بمفتاح الإدارة.</p>
''')

# ---------------------------------------------------------------- About
PAGES["about"] = dict(
    num="09", kicker_key="nav.about", kicker="About", active=None,
    title="About Tokenfair", lead="An open-source project, built in public, so small apps can offer AI before they can pay for it.",
    en=f'''
{h2("why", "Why it exists")}
<p>People who build with Lovable or Bolt want AI in their app on day one, but they don't want to pay before they know the app will work. Free AI plans exist, but they are made for one developer. Tokenfair turns them into something an app with many users can share fairly.</p>
{h2("open", "Open source")}
<p>The code is under the MIT license: use it, change it, sell what you build with it. The name Tokenfair and its logo are not part of the license.</p>
{cards([("https://github.com/FirasMzoughi/tokenfair", "Code on GitHub", "Read it, star it, open an issue."), ("https://github.com/FirasMzoughi/tokenfair/blob/main/CONTRIBUTING.md", "Contribute", "Small first tasks are listed for new contributors.")])}
{h2("compare", "Where it sits")}
{table(["Kind of tool", "Examples", "What Tokenfair adds"], [["Gateways for one developer", "LiteLLM, Portkey, Helicone", "A daily share for each user of your app, and a key that is safe in a browser"], ["Pools of free APIs", "FreeLLMAPI, freellmpool", "Many users instead of one developer"], ["Hosted routers", "OpenRouter", "Runs on your server and pools several providers"], ["Billing tools", "Stripe, Polar", "Stops a user at their share; billing can be added later"]])}
<p class="checked mono">From each tool's public pages. If something here is out of date, please open an issue.</p>
{h2("who", "Who makes it")}
<p>Tokenfair is built by Firas Mzoughi, in public, one day at a time.</p>
''',
    ar=f'''
{h2("why", "لماذا وُجد")}
<p>من يبني بـ Lovable أو Bolt يريد الذكاء الاصطناعي في تطبيقه من اليوم الأول، لكنه لا يريد أن يدفع قبل أن يعرف هل سينجح التطبيق. الخطط المجانية موجودة، لكنها مصممة لمطور واحد. يحوّلها Tokenfair إلى شيء يتشاركه تطبيق فيه مستخدمون كثيرون بعدل.</p>
{h2("open", "مفتوح المصدر")}
<p>الكود برخصة MIT: استعمله وعدّله وبع ما تبنيه به. أما اسم Tokenfair وشعاره فليسا ضمن الرخصة.</p>
{cards([("https://github.com/FirasMzoughi/tokenfair", "الكود على GitHub", "اقرأه، ضع نجمة، افتح مشكلة."), ("https://github.com/FirasMzoughi/tokenfair/blob/main/CONTRIBUTING.md", "ساهم", "مهام أولى صغيرة للمساهمين الجدد.")])}
{h2("compare", "أين يقف")}
{table(["نوع الأداة", "أمثلة", "ما يضيفه Tokenfair"], [["بوابات لمطور واحد", "LiteLLM وPortkey وHelicone", "حصة يومية لكل مستخدم في تطبيقك، ومفتاح آمن في المتصفح"], ["مجمّعات الواجهات المجانية", "FreeLLMAPI وfreellmpool", "مستخدمون كثيرون بدل مطور واحد"], ["موجّهات مستضافة", "OpenRouter", "يعمل على خادمك ويجمع عدة مزودين"], ["أدوات الفوترة", "Stripe وPolar", "يوقف المستخدم عند حصته، والفوترة تضاف لاحقًا"]])}
<p class="checked">من الصفحات العامة لكل أداة. إن كان شيء هنا قديمًا، افتح مشكلة من فضلك.</p>
{h2("who", "من يصنعه")}
<p>يبني Tokenfair فراس المزوغي، أمام الناس، يومًا بيوم.</p>
''')

# ---------------------------------------------------------------- Status
PAGES["status"] = dict(
    num="10", kicker_key="nav.status", kicker="Status", active=None, page="status",
    title="Status", lead="Live state of this Tokenfair server and the providers behind it.",
    widget='''<div class="st-board" data-status-board aria-live="polite">
  <div class="st-top"><span class="st-dot" data-st-dot></span><p class="st-head" data-st-head data-i18n="st.loading">Checking…</p><p class="mono st-meta" dir="ltr" data-st-meta></p></div>
  <ul class="st-list" data-st-list></ul>
  <p class="mono st-foot" data-i18n="st.auto">Updates every 15 seconds.</p>
</div>''',
    en=f'''
{h2("read", "How to read it")}
<ul><li><b>Ready</b> means the provider has a key and is not cooling down.</li><li><b>Resting</b> means the provider refused a request or ran out, and Tokenfair is waiting before it tries again.</li><li><b>Off</b> means the provider has no key or is turned off in the config.</li></ul>
<p>The same data is at <code>{origin("/api/status")}</code> as JSON, so you can point an uptime monitor at it.</p>
''',
    ar=f'''
{h2("read", "كيف تقرؤها")}
<ul><li><b>جاهز</b> يعني أن للمزود مفتاحًا وليس في فترة راحة.</li><li><b>يستريح</b> يعني أن المزود رفض طلبًا أو نفدت حصته، وTokenfair ينتظر قبل أن يحاول من جديد.</li><li><b>متوقف</b> يعني أن المزود بلا مفتاح أو موقوف في الإعدادات.</li></ul>
<p>البيانات نفسها في <code>{origin("/api/status")}</code> بصيغة JSON، فيمكنك ربط أداة مراقبة بها.</p>
''')

PAGES["keys/ollama"].update(title="Run Ollama for free on your server",
                            lead="Models that run on your own machine, with no key and no daily limits.")
