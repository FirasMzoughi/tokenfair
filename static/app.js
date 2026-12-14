// Tokenfair web pages: language switch, home snippets, playground chat, admin dashboard.
(() => {
  "use strict";
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
  const ORIGIN = location.origin;

  const AR = {
    "nav.try": "التجربة", "nav.dash": "لوحة التحكم", "copy": "نسخ", "copied": "تم النسخ",
    "hero.status": "جارٍ فحص البوابة…", "hero.live": "البوابة تعمل", "hero.ready": "مزودون جاهزون", "hero.none": "لا يوجد مزود جاهز الآن", "hero.down": "تعذّر الوصول إلى البوابة",
    "hero.t1": "ذكاء اصطناعي مجاني", "hero.t2": "لكل مستخدم في تطبيقك.",
    "hero.lead": "يجمع Tokenfair واجهات الذكاء الاصطناعي المجانية خلف عنوان واحد متوافق مع OpenAI، وينتقل لمزود آخر حين تنفد حصة، ويعطي كل مستخدم مسجّل حصة يومية عادلة. مفتوح المصدر، برنامج صغير واحد، وسطر كود واحد.",
    "hero.cta1": "أضفه إلى تطبيقك", "hero.cta2": "جرّبه الآن",
    "start.h": "سطر واحد للربط", "start.sub": "اختر طريقة تواصل تطبيقك مع الذكاء الاصطناعي. عنوان البوابة أدناه هو هذا الخادم، معبأ لك.",
    "tab.prompt": "أمر جاهز لـ Lovable وBolt",
    "feat.h": "مصمم لمن يستعمل تطبيقك", "feat.sub": "البوابات الأخرى تخدم مطورًا واحدًا. Tokenfair يخدم مستخدميك، فلا يستهلك مستخدم واحد حصة الجميع المجانية.",
    "f1.h": "حصة عادلة لكل مستخدم", "f1.p": "سقف يومي للطلبات والكلمات لكل مستخدم مسجّل، يُتحقق منه بتسجيل دخول Supabase في تطبيقك نفسه. والزوار يأخذون حصة أصغر.",
    "f2.h": "مصادر مجانية مجمّعة", "f2.p": "Cloudflare Workers AI وGroq وOpenRouter وGemini وOllama الخاص بك. إذا نفدت حصة أحدها أو تعطل، أجاب التالي.",
    "f3.h": "مفتاح آمن للمتصفح", "f3.p": "التطبيقات بلا خادم تستدعي الذكاء الاصطناعي من الصفحة مباشرة. المفتاح يعمل على نطاقاتك فقط، ومفاتيح المزودين لا تغادر الخادم.",
    "f4.h": "كلام واضح بدل 429", "f4.p": "حين تنفد الحصة، يقرأ المستخدم رسالة قصيرة بالعربية أو الإنجليزية أو الفرنسية، مع وقت تجددها.",
    "f5.h": "العربية في المقدمة", "f5.p": "الطلبات بالعربية تذهب للنموذج الذي اخترته للعربية، والتوثيق متوفر بالعربية أيضًا.",
    "f6.h": "صغير وسريع", "f6.p": "برنامج Rust واحد بحجم بضعة ميغابايتات، بلا قاعدة بيانات. يعمل على خادم مجاني بجانب تطبيقك، مع تنبيه على تيليغرام قبل نفاد الحصة.",
    "how.h": "يعمل في ثلاث خطوات", "how.sub": "كل شيء يبقى على خادمك، بمفاتيح المزودين الخاصة بك.",
    "s1.h": "شغّل البوابة", "s1.p": "شغّل سكربت التثبيت على أي خادم Linux صغير. يشغّل Tokenfair وHTTPS عبر Docker.",
    "s2.h": "أضف المفاتيح المجانية", "s2.p": "الصق مفاتيح المزودين المجانية التي تريدها في ملف ‎.env. كل مزود اختياري.",
    "s3.h": "الصق سطرًا واحدًا", "s3.p": "أضف وسم السكربت إلى تطبيقك، أو أعطِ الأمر الجاهز لـ Lovable أو Bolt.",
    "foot.lic": "برخصة MIT، بلا تتبع",
    "pg.key": "مفتاح Tokenfair", "pg.model": "النموذج", "pg.empty.h": "اسأل أي شيء",
    "pg.empty.p": "رسائلك تمر عبر هذه البوابة إلى أول مزود مجاني بقيت له حصة.",
    "pg.c1": "ما هي بوابة API؟", "pg.c2": "فكرة تطبيق بالعربية", "pg.c3": "قصيدة قصيرة عن الكلمات",
    "pg.msg": "الرسالة", "pg.ph": "اكتب رسالة…", "pg.send": "إرسال", "pg.nokey": "الصق مفتاح Tokenfair أولًا.",
    "pg.via": "عبر", "pg.left": "طلبات متبقية اليوم", "pg.neterr": "تعذّر الوصول إلى البوابة.",
    "ad.login.h": "لوحة التحكم", "ad.login.p": "أدخل مفتاح الإدارة من ملف tokenfair.toml. يبقى في هذا التبويب فقط.",
    "ad.key": "مفتاح الإدارة", "ad.open": "افتح اللوحة", "ad.today": "اليوم", "ad.lock": "قفل",
    "ad.req": "طلبات اليوم", "ad.tok": "كلمات اليوم", "ad.users": "مستخدمو اليوم", "ad.reset": "تتجدد الحصص بعد",
    "ad.prov": "المزودون", "ad.top": "أكثر المستخدمين اليوم", "ad.th.name": "المزود", "ad.th.state": "الحالة",
    "ad.th.req": "الطلبات", "ad.th.tok": "الكلمات", "ad.th.err": "آخر مشكلة", "ad.th.user": "المستخدم", "ad.th.key": "المفتاح",
    "ad.home": "الرئيسية", "ad.ok": "جاهز", "ad.cool": "استراحة", "ad.off": "متوقف", "ad.full": "نفدت الحصة",
    "ad.none": "لا أحد بعد اليوم.", "ad.upd": "حُدّث", "ad.bad": "مفتاح الإدارة غير صحيح.", "ad.offapi": "لوحة الإدارة متوقفة. أضف server.admin_key في الإعدادات.",
  };
  const EN = {
    "copied": "Copied", "hero.live": "Gateway is running", "hero.ready": "providers ready", "hero.none": "No provider is ready right now", "hero.down": "Cannot reach the gateway",
    "pg.nokey": "Paste a Tokenfair key first.", "pg.via": "via", "pg.left": "requests left today", "pg.neterr": "Cannot reach the gateway.",
    "ad.ok": "Ready", "ad.cool": "Cooling down", "ad.off": "Off", "ad.full": "Quota used", "ad.none": "Nobody yet today.", "ad.upd": "Updated",
    "ad.th.name": "Provider", "ad.th.state": "State", "ad.th.req": "Requests", "ad.th.tok": "Tokens", "ad.th.err": "Last problem",
    "ad.th.user": "User", "ad.th.key": "Key",
    "ad.bad": "Wrong admin key.", "ad.offapi": "The admin API is off. Set server.admin_key in the config.",
  };

  let lang = localStorage.getItem("tf.lang") || ((navigator.language || "").startsWith("ar") ? "ar" : "en");
  const t = (k) => (lang === "ar" ? AR[k] || EN[k] || k : EN[k] || k);

  function applyLang() {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
    $$("[data-i18n]").forEach((el) => {
      if (!el.dataset.en) el.dataset.en = el.textContent;
      const k = el.dataset.i18n;
      el.textContent = lang === "ar" && AR[k] ? AR[k] : el.dataset.en;
    });
    $$("[data-i18n-ph]").forEach((el) => {
      if (!el.dataset.enPh) el.dataset.enPh = el.placeholder;
      const k = el.dataset.i18nPh;
      el.placeholder = lang === "ar" && AR[k] ? AR[k] : el.dataset.enPh;
    });
    $$("[data-lang-toggle]").forEach((b) => (b.textContent = lang === "ar" ? "English" : "العربية"));
    document.dispatchEvent(new Event("tf:lang"));
  }
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-lang-toggle]");
    if (!b) return;
    lang = lang === "ar" ? "en" : "ar";
    localStorage.setItem("tf.lang", lang);
    applyLang();
  });

  const fmt = (n) => (n == null ? "–" : Number(n).toLocaleString(lang === "ar" ? "ar" : "en"));
  const dur = (s) => {
    const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60);
    return lang === "ar" ? `${h} س ${m} د` : `${h}h ${m}m`;
  };
  const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };

  async function copy(text, btn) {
    try { await navigator.clipboard.writeText(text); }
    catch { const ta = el("textarea"); ta.value = text; document.body.append(ta); ta.select(); document.execCommand("copy"); ta.remove(); }
    const old = btn.textContent; btn.textContent = t("copied"); setTimeout(() => (btn.textContent = old), 1400);
  }

  async function status() {
    try { const r = await fetch("/api/status", { cache: "no-store" }); return r.ok ? r.json() : null; } catch { return null; }
  }

  // ---------- Home ----------
  function home() {
    const S = {
      html: `<!-- 1. In index.html -->
<script src="${ORIGIN}/sdk.js" data-key="tf_pk_your_browser_key"></script>

// 2. Anywhere in your app
const reply = await tokenfair.chat("Hello!");

// Streaming, with your own message history
await tokenfair.chat(messages, { onToken: (t) => setText((s) => s + t) });`,
      prompt: `Add an AI assistant to this app using Tokenfair.

1. In index.html, inside <head>, add exactly:
   <script src="${ORIGIN}/sdk.js" data-key="tf_pk_your_browser_key"></script>
2. Call it with: const reply = await window.tokenfair.chat(messages, { onToken })
   - messages is an array of { role: "user" | "assistant", content: string }
   - onToken(text) is called for each streamed piece; append it to the reply on screen
3. The signed-in user's Supabase session is sent automatically. Do not add any other AI API key.
4. If the call throws, show error.message to the user as it is: it is already written for them, in their language.`,
      openai: `import OpenAI from "openai";

const ai = new OpenAI({
  baseURL: "${ORIGIN}/v1",
  apiKey: process.env.TOKENFAIR_KEY, // tf_sk_... (server key)
});

const res = await ai.chat.completions.create(
  { model: "auto", messages: [{ role: "user", content: "Hello!" }] },
  { headers: { "X-Tokenfair-User": user.id } } // one fair share per user
);`,
      curl: `curl ${ORIGIN}/v1/chat/completions \\
  -H "Authorization: Bearer $TOKENFAIR_KEY" \\
  -H "X-Tokenfair-User: user-42" \\
  -H "Content-Type: application/json" \\
  -d '{"model":"auto","messages":[{"role":"user","content":"Hello!"}]}'`,
    };
    const pre = $("#snippet");
    const show = (name) => {
      $$(".tab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
      pre.textContent = S[name];
    };
    $$(".tab").forEach((b) => b.addEventListener("click", () => show(b.dataset.tab)));
    show("html");
    $("[data-copy]").addEventListener("click", (e) => copy(pre.textContent, e.currentTarget));

    let last = null;
    const paint = () => {
      const dot = $("#live-dot"), txt = $("#live-text"), box = $("#providers");
      if (!last) { dot.className = "dot bad"; txt.textContent = t("hero.down"); return; }
      const on = last.providers.filter((p) => p.enabled);
      const ready = on.filter((p) => p.available).length;
      dot.className = "dot " + (ready ? "ok" : "warn");
      txt.textContent = ready ? `${t("hero.live")} · ${ready}/${on.length} ${t("hero.ready")}` : t("hero.none");
      box.replaceChildren(...on.map((p) => { const s = el("span", "pill"); s.append(el("span", "dot " + (p.available ? "ok" : "warn")), document.createTextNode(p.name)); return s; }));
      const v = $("#version"); if (v) v.textContent = "v" + last.version;
    };
    document.addEventListener("tf:lang", paint);
    status().then((s) => { last = s; paint(); });
  }

  // ---------- Playground ----------
  function playground() {
    const keyIn = $("#key"), log = $("#log"), form = $("#form"), prompt = $("#prompt"), send = $("#send"), model = $("#model");
    keyIn.value = sessionStorage.getItem("tf.key") || "";
    keyIn.addEventListener("change", () => sessionStorage.setItem("tf.key", keyIn.value.trim()));
    const history = [];
    status().then((s) => {
      if (!s) return;
      [...(s.routes || []).filter((r) => r !== "default"), ...s.providers.filter((p) => p.enabled).map((p) => p.name)]
        .forEach((n) => model.append(new Option(n, n)));
    });
    const grow = () => { prompt.style.height = "auto"; prompt.style.height = Math.min(prompt.scrollHeight, 180) + "px"; };
    prompt.addEventListener("input", grow);
    prompt.addEventListener("keydown", (e) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); form.requestSubmit(); } });
    $$("[data-ask]").forEach((c) => c.addEventListener("click", () => { prompt.value = c.dataset.ask; form.requestSubmit(); }));

    const bubble = (cls, text) => {
      $("#empty")?.remove();
      const b = el("div", "msg " + cls, text);
      b.dir = "auto";
      log.append(b); log.scrollTop = log.scrollHeight; return b;
    };

    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      const text = prompt.value.trim(); const key = keyIn.value.trim();
      if (!text) return;
      if (!key) { bubble("sys", t("pg.nokey")); keyIn.focus(); return; }
      sessionStorage.setItem("tf.key", key);
      history.push({ role: "user", content: text });
      bubble("user", text); prompt.value = ""; grow();
      send.disabled = true;
      const out = bubble("ai typing", "");
      let answer = "";
      try {
        const res = await fetch("/v1/chat/completions", {
          method: "POST",
          headers: { "Content-Type": "application/json", Authorization: "Bearer " + key, "X-Tokenfair-Lang": lang },
          body: JSON.stringify({ model: model.value, messages: history, stream: true }),
        });
        const left = res.headers.get("x-tokenfair-requests-remaining");
        const via = res.headers.get("x-tokenfair-provider");
        if (left != null) $("#quota").textContent = `${fmt(left)} ${t("pg.left")}`;
        if (!res.ok) {
          const j = await res.json().catch(() => ({}));
          out.className = "msg err"; out.textContent = (j.error && j.error.message) || res.statusText;
          history.pop(); return;
        }
        const reader = res.body.getReader(); const dec = new TextDecoder(); let buf = "";
        for (;;) {
          const { done, value } = await reader.read(); if (done) break;
          buf += dec.decode(value, { stream: true });
          let i;
          while ((i = buf.indexOf("\n")) >= 0) {
            const line = buf.slice(0, i).trim(); buf = buf.slice(i + 1);
            if (!line.startsWith("data:")) continue;
            const data = line.slice(5).trim(); if (data === "[DONE]") continue;
            try { const j = JSON.parse(data); const d = j.choices?.[0]?.delta?.content; if (d) { answer += d; out.textContent = answer; log.scrollTop = log.scrollHeight; } } catch {}
          }
        }
        out.classList.remove("typing");
        history.push({ role: "assistant", content: answer });
        if (via) out.append(el("span", "meta", `${t("pg.via")} ${via}`));
      } catch {
        out.className = "msg err"; out.textContent = t("pg.neterr"); history.pop();
      } finally {
        out.classList.remove("typing"); send.disabled = false; prompt.focus();
      }
    });
  }

  // ---------- Admin ----------
  function admin() {
    const login = $("#login"), dash = $("#dash"), err = $("#login-err");
    let key = sessionStorage.getItem("tf.admin") || "", timer = null, data = null;

    const td = (label, content, cls) => { const c = el("td", cls); c.dataset.label = label; if (content instanceof Node) c.append(content); else c.textContent = content; return c; };
    const meter = (used, limit) => {
      const wrap = el("div");
      const top = el("div", "row small"); top.append(el("span", null, fmt(used)), el("span", "muted", limit ? "/ " + fmt(limit) : ""));
      wrap.append(top);
      if (limit) {
        const pct = Math.min(100, (used / limit) * 100);
        const m = el("div", "meter" + (pct >= 95 ? " bad" : pct >= 80 ? " warn" : "")); const i = el("i"); i.style.width = pct + "%"; m.append(i);
        m.setAttribute("role", "progressbar"); m.setAttribute("aria-valuenow", String(Math.round(pct))); m.setAttribute("aria-valuemin", "0"); m.setAttribute("aria-valuemax", "100");
        wrap.append(m);
      }
      return wrap;
    };
    const paint = () => {
      if (!data) return;
      const reqs = data.providers.reduce((a, p) => a + (p.requests || 0), 0);
      const toks = data.providers.reduce((a, p) => a + (p.tokens || 0), 0);
      $("#s-req").textContent = fmt(reqs); $("#s-tok").textContent = fmt(toks);
      $("#s-users").textContent = fmt(data.users_today); $("#s-reset").textContent = dur(data.resets_in_seconds);
      $("#version").textContent = "v" + data.version;
      $("#updated").textContent = `${t("ad.upd")} ${new Date().toLocaleTimeString(lang === "ar" ? "ar" : "en", { hour: "2-digit", minute: "2-digit", second: "2-digit" })}`;
      const L = (k) => t(k);
      $("#providers").replaceChildren(...data.providers.map((p) => {
        const full = (p.daily_requests && p.requests >= p.daily_requests) || (p.daily_tokens && p.tokens >= p.daily_tokens);
        const [cls, word] = !p.enabled ? ["bad", L("ad.off")] : full ? ["bad", L("ad.full")] : p.cooldown_seconds > 0 ? ["warn", `${L("ad.cool")} ${p.cooldown_seconds}s`] : ["ok", L("ad.ok")];
        const name = el("div"); name.append(el("strong", null, p.name), el("div", "mono muted", p.model));
        const b = el("span", "badge " + cls); b.append(el("span", "dot " + cls), document.createTextNode(word));
        const tr = el("tr");
        tr.append(td(L("ad.th.name"), name), td(L("ad.th.state"), b), td(L("ad.th.req"), meter(p.requests, p.daily_requests), "cell-meter"),
          td(L("ad.th.tok"), meter(p.tokens, p.daily_tokens), "cell-meter"), td(L("ad.th.err"), p.last_error || "–", "small muted"));
        return tr;
      }));
      const users = data.top_users.length ? data.top_users.map((u) => {
        const tr = el("tr");
        tr.append(td(L("ad.th.user"), u.user, "mono"), td(L("ad.th.key"), u.key), td(L("ad.th.req"), fmt(u.requests)), td(L("ad.th.tok"), fmt(u.tokens)));
        return tr;
      }) : [(() => { const tr = el("tr"); const c = el("td", "muted", L("ad.none")); c.colSpan = 4; tr.append(c); return tr; })()];
      $("#users").replaceChildren(...users);
    };
    document.addEventListener("tf:lang", paint);

    async function load() {
      try {
        const r = await fetch("/admin/api/stats", { headers: { Authorization: "Bearer " + key }, cache: "no-store" });
        if (r.status === 401) {
          const j = await r.json().catch(() => ({}));
          lock(j.error && /off/.test(j.error.message) ? t("ad.offapi") : t("ad.bad")); return;
        }
        data = await r.json();
        login.classList.add("hidden"); dash.classList.remove("hidden"); paint();
      } catch { /* keep last view; retry on next tick */ }
    }
    function lock(msg) {
      clearInterval(timer); key = ""; sessionStorage.removeItem("tf.admin");
      dash.classList.add("hidden"); login.classList.remove("hidden");
      err.textContent = msg || ""; err.classList.toggle("hidden", !msg);
    }
    login.addEventListener("submit", (e) => {
      e.preventDefault(); key = $("#admin-key").value.trim(); sessionStorage.setItem("tf.admin", key);
      load(); clearInterval(timer); timer = setInterval(load, 10000);
    });
    $("#logout").addEventListener("click", () => lock());
    if (key) { load(); timer = setInterval(load, 10000); }
  }

  applyLang();
  const page = document.body.dataset.page;
  if (page === "home") home();
  if (page === "playground") playground();
  if (page === "admin") admin();
})();
