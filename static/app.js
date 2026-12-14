// Tokenfair web pages: language switch, home snippets, playground chat, admin dashboard.
(() => {
  "use strict";
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
  const ORIGIN = location.origin;

  const AR = {
    "skip": "انتقل إلى المحتوى", "nav.how": "كيف يعمل", "nav.try": "التجربة", "nav.dash": "لوحة التحكم", "nav.status": "الحالة",
    "copy": "نسخ", "copied": "تم النسخ",
    "hero.status": "جارٍ فحص البوابة…", "hero.live": "البوابة تعمل", "hero.ready": "مزودين جاهزين", "hero.none": "لا يوجد مزود جاهز الآن", "hero.down": "تعذّر الوصول إلى البوابة",
    "hero.t1": "ذكاء اصطناعي مجاني لكل مستخدم،", "hero.t2": "بحصة عادلة.",
    "hero.lead": "يجمع Tokenfair واجهات الذكاء الاصطناعي المجانية خلف عنوان واحد متوافق مع OpenAI، وينتقل إلى مزود آخر حين تنفد حصة، ويعطي كل شخص يستعمل تطبيقك حصته اليومية الخاصة.",
    "hero.cta1": "أضفه إلى تطبيقك", "hero.cta2": "جرّبه مباشرة",
    "fact.bin": "برنامج واحد", "fact.ram": "من الذاكرة", "fact.track": "تتبع", "fact.lic": "مفتوح المصدر",
    "pool.title": "مخزون اليوم", "pool.live": "مباشر", "pool.core": "حصة عادلة · تبديل تلقائي",
    "pool.msg.tag": "يرى عمر", "pool.msg": "استعملت حصتك اليومية من الذكاء الاصطناعي. تتجدد بعد 3 ساعات و12 دقيقة.",
    "strip": "يعمل مع", "st.in": "مزودون مجانيون", "st.out": "مستخدموك", "st.core": "مخزون واحد مشترك", "st.full": "ممتلئة", "st.renew": " · تتجدد بعد 3 س 12 د", "st.cap": "مزودو الذكاء الاصطناعي المجانيون يغذّون مخزونًا واحدًا مشتركًا. كل مستخدم يأخذ منه حصة يومية عادلة، ومن استعمل حصته ينتظر تجددها.", "end.k": "ابدأ",
    "how.k": "جاهز في دقائق", "how.h": "يعمل في ثلاث خطوات", "how.sub": "كل شيء يبقى على خادمك، بمفاتيح المزودين الخاصة بك.",
    "s1.h": "شغّل البوابة", "s1.p": "شغّل سكربت التثبيت على أي خادم Linux صغير. يشغّل Tokenfair وHTTPS عبر Docker.",
    "s2.h": "أضف المفاتيح المجانية", "s2.p": "الصق مفاتيح المزودين المجانية التي عندك في ملف ‎.env. كل مزود اختياري.",
    "s3.h": "الصق سطرًا واحدًا", "s3.p": "أضف وسم السكربت إلى تطبيقك، أو أعطِ الأمر الجاهز لـ Lovable أو Bolt.",
    "tab.prompt": "أمر Lovable", "start.sub": "العنوان في هذه الأمثلة هو هذا الخادم، معبأ لك.",
    "feat.k": "لماذا Tokenfair", "feat.h": "مصمم لمن يستعمل تطبيقك",
    "feat.sub": "البوابات الأخرى تخدم مطورًا واحدًا. Tokenfair يخدم مستخدميك، فلا يستهلك شخص واحد حصة الجميع المجانية.",
    "f1.h": "حصة عادلة لكل شخص", "f1.p": "حد يومي للطلبات والكلمات لكل مستخدم مسجّل، يُتحقق منه بتسجيل دخول Supabase في تطبيقك نفسه. والزوار يأخذون حصة أصغر، وللتطبيق كله سقف أيضًا.",
    "f4.h": "كلام واضح بدل الخطأ 429", "f4.p": "حين تنفد الحصة، يقرأ الشخص رسالة قصيرة بلغته مع وقت تجددها.",
    "f2.h": "مصادر مجانية مجمّعة", "f2.p": "إذا نفدت حصة مزود أو تعطل، أجاب التالي. ولا يرى أحد خطأ.",
    "f3.h": "مفتاح متصفح يبقى آمنًا", "f3.p": "التطبيقات بلا خادم تستدعي الذكاء الاصطناعي من الصفحة. والمفتاح لا يعمل إلا على نطاقاتك.",
    "f6.h": "صغير وسريع", "f6.p": "برنامج Rust واحد وملف JSON. بلا قاعدة بيانات وبلا تتبع.",
    "f5.h": "العربية أولًا", "f5.p": "الطلبات المكتوبة بالعربية تذهب إلى النماذج التي تختارها للعربية، وكل الرسائل والصفحات بالعربية أيضًا.",
    "f7.h": "تنبيه قبل أن تنفد الحصة", "f7.p": "يراسلك Tokenfair على تيليغرام حين يقترب مزود من حده اليومي، قبل أن يلاحظ مستخدموك.",
    "viz.visitor": "زائر", "viz.ask": "لخّص ملاحظاتي", "viz.alert": "استعمل groq ‏82% من حصة اليوم. بهذه الوتيرة تنفد نحو الساعة 18:40.",
    "end.h": "امنح مستخدميك ذكاءً اصطناعيًا مجانيًا اليوم.", "end.p": "أمر واحد على خادمك. مفاتيحك، قواعدك، مستخدموك.", "end.gh": "اقرأ الكود",
    "foot.lic": "برخصة MIT، بلا تتبع",
    "pg.settings": "الإعدادات", "pg.nokey.short": "لا يوجد مفتاح", "pg.haskey": "المفتاح جاهز",
    "pg.key": "مفتاح Tokenfair", "pg.model": "النموذج",
    "pg.keyhint": "المفتاح يبقى في هذا التبويب فقط. مفتاح المتصفح يعمل هنا إذا كان هذا العنوان ضمن مواقعه المسموحة.",
    "pg.share": "حصتك اليوم", "pg.sharehint": "الطلبات المتبقية لك اليوم. تتجدد كل يوم عند منتصف الليل بتوقيت UTC.",
    "pg.live": "المزودون", "pg.ready": "جاهز", "pg.rest": "استراحة", "pg.off": "متوقف",
    "pg.empty.h": "اسأل أي شيء", "pg.empty.p": "رسالتك تمر عبر هذه البوابة إلى أول مزود مجاني بقيت له حصة.",
    "pg.c1": "ما هي بوابة API؟", "pg.c1s": "في جملتين", "pg.c2s": "يجرب مسار العربية", "pg.c3": "قصيدة قصيرة عن الكلمات", "pg.c3s": "شاهد الرد يتدفق",
    "pg.c4": "اقترح اسمًا لتطبيقي", "pg.c4s": "ثلاث أفكار قصيرة",
    "pg.msg": "الرسالة", "pg.ph": "اكتب رسالة…", "pg.nokey": "الصق مفتاح Tokenfair أولًا من الإعدادات.",
    "pg.via": "عبر", "pg.left": "المتبقي", "pg.neterr": "تعذّر الوصول إلى البوابة.",
    "ad.login.h": "لوحة التحكم", "ad.login.p": "أدخل مفتاح الإدارة من ملف tokenfair.toml. يبقى في هذا التبويب فقط.",
    "ad.key": "مفتاح الإدارة", "ad.open": "افتح اللوحة", "ad.k": "نظرة على البوابة", "ad.today": "اليوم", "ad.lock": "قفل",
    "ad.pool": "من المخزون", "ad.req": "طلبات اليوم", "ad.tok": "كلمات اليوم", "ad.users": "أشخاص اليوم", "ad.reset": "تتجدد الحصص بعد",
    "ad.prov": "المزودون", "ad.top": "أكثر المستخدمين اليوم", "ad.th.user": "المستخدم", "ad.th.key": "المفتاح",
    "ad.th.req": "الطلبات", "ad.th.tok": "الكلمات", "ad.home": "الرئيسية",
    "ad.ok": "جاهز", "ad.cool": "استراحة", "ad.off": "متوقف", "ad.full": "نفدت الحصة", "ad.nolimit": "بلا حد",
    "ad.none": "لا أحد بعد اليوم.", "ad.tk": "كلمة", "ad.all": "عرض الكل", "ad.less": "عرض أقل", "ad.upd": "حُدّث", "ad.bad": "مفتاح الإدارة غير صحيح.", "ad.offapi": "لوحة الإدارة متوقفة. أضف server.admin_key في الإعدادات.",
  };
  const EN = {
    "copied": "Copied", "hero.live": "Gateway is running", "hero.ready": "providers ready", "hero.none": "No provider is ready right now", "hero.down": "Cannot reach the gateway",
    "pg.haskey": "Key ready", "pg.nokey.short": "No key yet", "pg.ready": "ready", "pg.rest": "resting", "pg.off": "off",
    "pg.nokey": "Paste a Tokenfair key in Settings first.", "pg.via": "via", "pg.left": "left", "pg.neterr": "Cannot reach the gateway.",
    "ad.ok": "Ready", "ad.cool": "Resting", "ad.off": "Off", "ad.full": "Quota used", "ad.nolimit": "no limit", "ad.none": "Nobody yet today.", "ad.tk": "tokens", "ad.all": "Show all", "ad.less": "Show fewer", "ad.upd": "Updated",
    "ad.th.user": "User", "ad.th.key": "Key", "ad.th.req": "Requests", "ad.th.tok": "Tokens",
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
    const old = btn.textContent; btn.textContent = t("copied"); btn.classList.add("done");
    setTimeout(() => { btn.textContent = old; btn.classList.remove("done"); }, 1400);
  }
  document.addEventListener("click", (e) => {
    const b = e.target.closest("[data-copy]");
    if (b) { const src = document.getElementById(b.dataset.copy); if (src) copy(src.textContent, b); }
  });

  async function status() {
    try { const r = await fetch("/api/status", { cache: "no-store" }); return r.ok ? r.json() : null; } catch { return null; }
  }
  const setVersion = (v) => { const n = $("#version"); if (n && v) n.textContent = "v" + v; };

  // ---------- Home ----------

  // ---------- Motion: reveals, counters, spotlight, marquee, header ----------
  function motion() {
    const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const root = document.documentElement;
    root.classList.add("js");
    // Stagger children of a group so they arrive one after another.
    $$("[data-stagger]").forEach((g) => [...g.querySelectorAll(":scope > [data-reveal]")].forEach((c, i) => c.style.setProperty("--d", i * 90 + "ms")));
    const count = (node) => {
      const to = parseFloat(node.dataset.count), dec = Number(node.dataset.dec || 0);
      if (calm || !isFinite(to)) return;
      const t0 = performance.now(), dur = 1400;
      const step = (now) => {
        const k = Math.min(1, (now - t0) / dur), e = 1 - Math.pow(1 - k, 4);
        node.textContent = (to * e).toFixed(dec);
        if (k < 1) requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
    };
    const show = (n) => { n.classList.add("in"); n.querySelectorAll("[data-count]").forEach(count); if (n.dataset.count) count(n); };
    const items = $$("[data-reveal]");
    if (calm || !("IntersectionObserver" in window)) items.forEach((n) => n.classList.add("in"));
    else {
      const io = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { show(e.target); io.unobserve(e.target); } }), { rootMargin: "0px 0px -8% 0px", threshold: 0.12 });
      items.forEach((n) => io.observe(n));
    }
    // A soft light that follows the pointer across grid cells and cards.
    document.addEventListener("pointermove", (e) => {
      const c = e.target.closest && e.target.closest(".cell, .pcard, .kpi, .sug, .doc-card");
      if (!c) return;
      const b = c.getBoundingClientRect();
      c.style.setProperty("--mx", e.clientX - b.left + "px");
      c.style.setProperty("--my", e.clientY - b.top + "px");
    }, { passive: true });
    // The logo strip loops forever: repeat its items once so the loop is seamless.
    $$("[data-marquee]").forEach((ul) => { if (!calm) { ul.append(...[...ul.children].map((li) => { const c = li.cloneNode(true); c.setAttribute("aria-hidden", "true"); return c; })); ul.classList.add("is-moving"); } });
    // The top bar gains a hairline and blur once the page scrolls.
    const bar = $(".bar");
    if (bar) { const f = () => bar.classList.toggle("scrolled", scrollY > 8); addEventListener("scroll", f, { passive: true }); f(); }
  }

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
      if (!pre.textContent) { pre.textContent = S[name]; return; }
      pre.classList.add("swap");
      setTimeout(() => { pre.textContent = S[name]; pre.classList.remove("swap"); }, 180);
    };
    $$(".tab").forEach((b) => b.addEventListener("click", () => show(b.dataset.tab)));
    show("html");

    let last;
    const paint = () => {
      const dot = $("#live-dot"), txt = $("#live-text");
      if (last === undefined) return;
      if (!last) { dot.className = "dot bad"; txt.textContent = t("hero.down"); return; }
      const on = last.providers.filter((p) => p.enabled);
      const ready = on.filter((p) => p.available).length;
      dot.className = "dot " + (ready ? "ok" : "warn");
      txt.textContent = ready ? `${t("hero.live")} · ${ready}/${on.length} ${t("hero.ready")}` : t("hero.none");
      if (on.length && $("#providers")) {
        $("#providers").replaceChildren(...on.map((p) => {
          const s = el("span", "chip-p"); s.append(el("span", "dot " + (p.available ? "ok" : "warn")), document.createTextNode(p.name)); return s;
        }));
      }
      setVersion(last.version);
    };
    document.addEventListener("tf:lang", paint);
    status().then((s) => { last = s; paint(); });
  }

  // ---------- Playground ----------
  function playground() {
    const keyIn = $("#key"), log = $("#log"), form = $("#form"), prompt = $("#prompt"), send = $("#send"), model = $("#model");
    const settings = $("#settings"), keyState = $("#key-state"), quota = $("#quota"), qMeter = $("#quota-meter");
    keyIn.value = sessionStorage.getItem("tf.key") || "";
    const narrow = matchMedia("(max-width: 720px)");
    const syncKey = () => {
      const has = !!keyIn.value.trim();
      keyState.textContent = has ? "● " + t("pg.haskey") : t("pg.nokey.short");
      keyState.className = "sum-state" + (has ? " ok" : "");
    };
    keyState.removeAttribute("data-i18n");
    syncKey();
    if (narrow.matches && keyIn.value.trim()) settings.open = false;
    if (narrow.matches && !keyIn.value.trim()) settings.open = false;
    keyIn.addEventListener("input", syncKey);
    keyIn.addEventListener("change", () => { sessionStorage.setItem("tf.key", keyIn.value.trim()); if (narrow.matches && keyIn.value.trim()) settings.open = false; });
    document.addEventListener("tf:lang", syncKey);
    document.addEventListener("click", (e) => { if (narrow.matches && settings.open && !settings.contains(e.target)) settings.open = false; });

    let peak = 0;
    const showQuota = (left) => {
      if (left == null) return;
      const n = Number(left); peak = Math.max(peak, n + 1);
      quota.textContent = fmt(n);
      const pct = peak ? (n / peak) * 100 : 0;
      qMeter.className = "meter big" + (pct <= 10 ? " bad" : pct <= 30 ? " warn" : "");
      qMeter.firstElementChild.style.width = pct + "%";
    };

    const history = [];
    status().then((s) => {
      if (!s) return;
      [...(s.routes || []).filter((r) => r !== "default"), ...s.providers.filter((p) => p.enabled).map((p) => p.name)]
        .forEach((n) => model.append(new Option(n, n)));
      const list = $("#plist");
      const paint = () => list && list.replaceChildren(...s.providers.map((p) => {
        const li = el("li"); const st = !p.enabled ? ["bad", t("pg.off")] : p.available ? ["ok", t("pg.ready")] : ["warn", t("pg.rest")];
        li.append(el("span", "dot " + st[0]), document.createTextNode(p.name), el("span", "st", st[1])); return li;
      }));
      paint(); document.addEventListener("tf:lang", paint);
    });
    const grow = () => { prompt.style.height = "auto"; prompt.style.height = Math.min(prompt.scrollHeight, 180) + "px"; };
    prompt.addEventListener("input", grow);
    prompt.addEventListener("keydown", (e) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing && !narrow.matches) { e.preventDefault(); form.requestSubmit(); } });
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
      if (!key) { bubble("sys", t("pg.nokey")); settings.open = true; keyIn.focus(); return; }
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
        showQuota(left);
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
        if (via) {
          const m = el("span", "meta"); m.dir = lang === "ar" ? "rtl" : "ltr";
          const name = document.createElement("bdi"); name.textContent = via;
          m.append(el("span", "dot ok"), document.createTextNode(t("pg.via") + " "), name);
          if (left != null) m.append(document.createTextNode(" · " + (lang === "ar" ? `${t("pg.left")} ${fmt(left)}` : `${fmt(left)} ${t("pg.left")}`)));
          out.append(m);
        }
      } catch {
        out.className = "msg err"; out.textContent = t("pg.neterr"); history.pop();
      } finally {
        out.classList.remove("typing"); send.disabled = false; if (!narrow.matches) prompt.focus();
        log.scrollTop = log.scrollHeight;
      }
    });
  }

  // ---------- Admin ----------
  function admin() {
    const login = $("#login"), dash = $("#dash"), err = $("#login-err");
    let key = sessionStorage.getItem("tf.admin") || "", timer = null, data = null, showAll = false;

    const metric = (label, used, limit) => {
      const wrap = el("div", "pc-m");
      const top = el("div", "row"); const v = el("b"); const n = el("span", null, fmt(used) + (limit ? " / " + fmt(limit) : "")); n.dir = "ltr"; v.append(n);
      top.append(el("span", null, label), v); wrap.append(top);
      const pct = limit ? Math.min(100, (used / limit) * 100) : 0;
      const m = el("div", "meter" + (pct >= 95 ? " bad" : pct >= 80 ? " warn" : "")); const i = el("i"); i.style.width = (limit ? pct : 0) + "%"; m.append(i);
      if (limit) { m.setAttribute("role", "progressbar"); m.setAttribute("aria-valuenow", String(Math.round(pct))); m.setAttribute("aria-valuemin", "0"); m.setAttribute("aria-valuemax", "100"); }
      else v.append(el("span", "muted", " · " + t("ad.nolimit")));
      wrap.append(m); return wrap;
    };
    const paint = () => {
      if (!data) return;
      const on = data.providers.filter((p) => p.enabled);
      const reqs = data.providers.reduce((a, p) => a + (p.requests || 0), 0);
      const toks = data.providers.reduce((a, p) => a + (p.tokens || 0), 0);
      const lim = on.filter((p) => p.daily_requests);
      const used = lim.reduce((a, p) => a + Math.min(p.requests, p.daily_requests), 0), cap = lim.reduce((a, p) => a + p.daily_requests, 0);
      const pct = cap ? Math.round((used / cap) * 100) : 0;
      $("#ring-fg").style.strokeDashoffset = String(314.16 * (1 - pct / 100));
      $("#ring").className = "ring" + (pct >= 95 ? " bad" : pct >= 80 ? " warn" : "");
      $("#ring-pct").textContent = cap ? pct + "%" : "–";
      $("#s-req").textContent = fmt(reqs); $("#s-tok").textContent = fmt(toks);
      $("#s-users").textContent = fmt(data.users_today); $("#s-reset").textContent = dur(data.resets_in_seconds);
      setVersion(data.version);
      $("#updated").textContent = `${t("ad.upd")} ${new Date().toLocaleTimeString(lang === "ar" ? "ar" : "en", { hour: "2-digit", minute: "2-digit", second: "2-digit" })}`;
      $("#providers").replaceChildren(...data.providers.map((p) => {
        const full = (p.daily_requests && p.requests >= p.daily_requests) || (p.daily_tokens && p.tokens >= p.daily_tokens);
        const [cls, word] = !p.enabled ? ["bad", t("ad.off")] : full ? ["bad", t("ad.full")] : p.cooldown_seconds > 0 ? ["warn", `${t("ad.cool")} ${p.cooldown_seconds}s`] : ["ok", t("ad.ok")];
        const card = el("article", "pcard" + (p.enabled ? "" : " off"));
        const top = el("div", "pc-top"); const name = el("div"); name.append(el("div", "pc-name", p.name), el("div", "pc-model", p.model));
        const b = el("span", "badge " + cls); b.append(el("span", "dot " + cls), document.createTextNode(word));
        top.append(name, b); card.append(top, metric(t("ad.th.req"), p.requests, p.daily_requests), metric(t("ad.th.tok"), p.tokens, p.daily_tokens));
        if (p.last_error) card.append(el("div", "pc-err", p.last_error));
        return card;
      }));
      const top = [...data.top_users].sort((a, b) => b.requests - a.requests || b.tokens - a.tokens), max = Math.max(1, ...top.map((u) => u.requests)), shown = showAll ? top : top.slice(0, 8);
      $("#users").replaceChildren(...(top.length ? shown.map((u, i) => {
        const li = el("li"); const who = el("div", "u-who"); who.append(el("span", "u-id", u.user), el("span", "u-key", u.key));
        const bar = el("span", "u-bar"); const fill = el("i"); fill.style.width = (u.requests / max) * 100 + "%"; bar.append(fill);
        const nums = el("div", "u-num"); nums.append(el("b", null, fmt(u.requests)), el("span", null, fmt(u.tokens) + " " + t("ad.tk")));
        li.append(el("span", "u-rank", String(i + 1)), who, bar, nums); return li;
      }) : [el("li", "u-none", t("ad.none"))]));
      const more = $("#more");
      more.classList.toggle("hidden", top.length <= 8);
      more.textContent = showAll ? t("ad.less") : `${t("ad.all")} (${fmt(top.length)})`;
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
      } catch { /* keep the last view; the next tick retries */ }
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
    $("#more").addEventListener("click", () => { showAll = !showAll; paint(); });
    if (key) { load(); timer = setInterval(load, 10000); }
    status().then((s) => s && setVersion(s.version));
  }

  applyLang();
  const page = document.body.dataset.page;
  motion();
  if (page === "home") home();
  if (page === "playground") playground();
  if (page === "admin") admin();
})();
