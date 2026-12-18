// Tokenfair web pages: language switch, home snippets, playground chat, admin dashboard.
(() => {
  "use strict";
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
  const ORIGIN = location.origin;

  // Languages: English is built into the pages; the others load from /assets/i18n/{code}.json when chosen.
  const LANGS = [["en", "English"], ["ar", "العربية"], ["fr", "Français"], ["es", "Español"], ["it", "Italiano"],
    ["hi", "हिन्दी"], ["tr", "Türkçe"], ["de", "Deutsch"], ["pt", "Português"], ["ru", "Русский"], ["zh", "简体中文"],
    ["ja", "日本語"], ["ko", "한국어"], ["id", "Bahasa Indonesia"], ["vi", "Tiếng Việt"], ["pl", "Polski"],
    ["nl", "Nederlands"], ["uk", "Українська"], ["fa", "فارسی"], ["ur", "اردو"]];
  const RTL = new Set(["ar", "fa", "ur"]);
  const EN = {
    "copied": "Copied", "hero.live": "Gateway is running", "hero.ready": "providers ready", "hero.none": "No provider is ready right now", "hero.down": "Cannot reach the gateway",
    "pg.haskey": "Key ready", "pg.nokey.short": "No key yet", "pg.ready": "ready", "pg.rest": "resting", "pg.off": "off",
    "pg.nokey": "Paste a Tokenfair key in Settings first.", "pg.via": "via", "pg.left": "left", "pg.neterr": "Cannot reach the gateway.",
    "ad.ok": "Ready", "ad.cool": "Resting", "ad.off": "Off", "ad.full": "Quota used", "ad.nolimit": "no limit", "ad.none": "Nobody yet today.", "ad.tk": "tokens", "ad.all": "Show all", "ad.less": "Show fewer", "ad.upd": "Updated",
    "ad.th.user": "User", "ad.th.key": "Key", "ad.th.req": "Requests", "ad.th.tok": "Tokens",
    "ad.bad": "Wrong admin key.", "ad.offapi": "The admin API is off. Set server.admin_key in the config.",
    "ad.route": "Route", "ad.f.style": "Reply style", "ad.f.cache": "Answer cache", "ad.f.mod": "Content filter", "ad.f.byok": "Own keys", "ad.on": "On", "ad.hits": "Answers reused", "ad.saved": "Answers saved", "ad.checked": "Messages checked", "ad.blocked": "Messages blocked", "ad.ownreq": "Requests with own keys",
    "dur.h": "h", "dur.m": "m",
    "stp.up": "All systems running", "stp.some": "Running, some providers resting", "stp.none": "No provider is ready",
    "stp.down": "Cannot reach this server", "stp.ok": "Ready", "stp.rest": "Resting", "stp.off": "Off", "stp.uptime": "Up for", "stp.ver": "Version",
  };
  const known = (c) => (c && LANGS.some((l) => l[0] === c) ? c : null);
  let lang = known(new URLSearchParams(location.search).get("lang")) || known(localStorage.getItem("tf.lang")) || "en";
  let DICT = {};
  const t = (k) => DICT[k] || EN[k] || k;
  const loaded = { en: {} };
  async function fetchLang(code) {
    if (loaded[code]) return loaded[code];
    try { const r = await fetch(`/assets/i18n/${code}.json`); if (r.ok) return (loaded[code] = await r.json()); } catch { /* offline */ }
    return null;
  }
  async function setLang(code, save) {
    const d = await fetchLang(code);
    if (!d) { code = "en"; }
    lang = code; DICT = d || {};
    if (save) localStorage.setItem("tf.lang", code);
    applyLang();
  }

  function applyLang() {
    const root = document.documentElement;
    root.lang = lang === "zh" ? "zh-Hans" : lang;
    root.dir = RTL.has(lang) ? "rtl" : "ltr";
    $$("[data-i18n]").forEach((el) => {
      if (el.dataset.en == null) el.dataset.en = el.textContent;
      el.textContent = DICT[el.dataset.i18n] || el.dataset.en;
    });
    $$("[data-i18n-ph]").forEach((el) => {
      if (el.dataset.enPh == null) el.dataset.enPh = el.placeholder;
      el.placeholder = DICT[el.dataset.i18nPh] || el.dataset.enPh;
    });
    const name = (LANGS.find((l) => l[0] === lang) || LANGS[0])[1];
    $$("[data-lang-name]").forEach((n) => (n.textContent = name));
    $$("[data-lang-list] button").forEach((b) => b.setAttribute("aria-current", String(b.lang === lang || (b.lang === "zh-Hans" && lang === "zh"))));
    docLang();
    document.dispatchEvent(new Event("tf:lang"));
  }

  // Guide pages: articles exist in English and Arabic; other languages read the English one with a short note.
  function docLang() {
    const arts = $$("[data-doc-lang]");
    if (!arts.length) return;
    const show = lang === "ar" ? "ar" : "en";
    arts.forEach((a) => (a.hidden = a.dataset.docLang !== show));
    $$("[data-doc-note]").forEach((n) => (n.hidden = lang === "en" || lang === "ar"));
    const toc = $("[data-toc]"), art = arts.find((a) => !a.hidden);
    if (toc && art) {
      toc.replaceChildren(...$$("h2[id]", art).map((h) => {
        const li = el("li"), a = el("a", null, h.textContent); a.href = "#" + h.id; li.append(a); return li;
      }));
      toc.closest(".toc").hidden = toc.children.length < 2;
    }
  }
  function docOrigin() {
    $$("[data-origin]").forEach((n) => (n.textContent = ORIGIN));
    $$(".doc pre code, .doc pre").forEach((n) => {
      if (n.children.length || !n.textContent.includes("https://ai.example.com")) return;
      n.textContent = n.textContent.replaceAll("https://ai.example.com", ORIGIN);
    });
  }

  // The language menu and the phone menu in the top bar.
  function chrome() {
    $$("[data-lang-list]").forEach((list) => {
      list.setAttribute("role", "menu");
      list.replaceChildren(...LANGS.map(([c, n]) => {
        const b = el("button", null, n); b.type = "button"; b.lang = c === "zh" ? "zh-Hans" : c; b.dir = RTL.has(c) ? "rtl" : "ltr";
        b.dataset.code = c; b.setAttribute("role", "menuitem"); return b;
      }));
    });
    const closeLang = () => $$("[data-lang-list]").forEach((l) => { l.hidden = true; l.previousElementSibling?.setAttribute("aria-expanded", "false"); });
    const closeMenu = () => $$("[data-menu-sheet]").forEach((s) => { s.hidden = true; document.body.classList.remove("menu-open"); $$("[data-menu]").forEach((b) => b.setAttribute("aria-expanded", "false")); });
    document.addEventListener("click", (e) => {
      const lb = e.target.closest("[data-lang-btn]");
      if (lb) {
        const list = lb.nextElementSibling, open = list.hidden;
        closeLang(); closeMenu();
        if (open) { list.hidden = false; lb.setAttribute("aria-expanded", "true"); list.querySelector('[aria-current="true"]')?.focus(); }
        return;
      }
      const pick = e.target.closest("[data-lang-list] button");
      if (pick) { closeLang(); setLang(pick.dataset.code, true); return; }
      const mb = e.target.closest("[data-menu]");
      if (mb) {
        const sheet = mb.closest(".bar").querySelector("[data-menu-sheet]"), open = sheet.hidden;
        closeLang(); closeMenu();
        if (open) { sheet.hidden = false; mb.setAttribute("aria-expanded", "true"); document.body.classList.add("menu-open"); }
        return;
      }
      if (!e.target.closest("[data-lang-list], [data-menu-sheet]")) { closeLang(); closeMenu(); }
      else if (e.target.closest("[data-menu-sheet] a")) closeMenu();
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") { closeLang(); closeMenu(); return; }
      const list = e.target.closest && e.target.closest("[data-lang-list]");
      if (list && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
        e.preventDefault();
        const bs = [...list.querySelectorAll("button")], i = bs.indexOf(e.target);
        bs[(i + (e.key === "ArrowDown" ? 1 : bs.length - 1)) % bs.length].focus();
      }
    });
  }

  const fmt = (n) => (n == null ? "–" : Number(n).toLocaleString(lang));
  const dur = (s) => {
    const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), sp = lang === "en" ? "" : " ";
    return `${h}${sp}${t("dur.h")} ${m}${sp}${t("dur.m")}`;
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
          const m = el("span", "meta"); m.dir = RTL.has(lang) ? "rtl" : "ltr";
          const name = document.createElement("bdi"); name.textContent = via;
          m.append(el("span", "dot ok"), document.createTextNode(t("pg.via") + " "), name);
          if (left != null) m.append(document.createTextNode(" · " + `${fmt(left)} ${t("pg.left")}`));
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
      $("#updated").textContent = `${t("ad.upd")} ${new Date().toLocaleTimeString(lang, { hour: "2-digit", minute: "2-digit", second: "2-digit" })}`;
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
      $("#apps").replaceChildren(...(data.keys || []).map((k) => {
        const card = el("article", "pcard");
        const kind = k.kind ? t("ad.kind." + k.kind) + " · " : "";
        const top = el("div", "pc-top"); const name = el("div"); name.append(el("div", "pc-name", k.name), el("div", "pc-model", `${kind}${t("ad.route")}: ${k.route}`));
        const full = (k.app_daily_requests && k.requests >= k.app_daily_requests) || (k.app_daily_tokens && k.tokens >= k.app_daily_tokens);
        const b = el("span", "badge " + (full ? "bad" : "ok")); b.append(el("span", "dot " + (full ? "bad" : "ok")), document.createTextNode(full ? t("ad.full") : t("ad.ok")));
        top.append(name, b); card.append(top, metric(t("ad.th.req"), k.requests, k.app_daily_requests), metric(t("ad.th.tok"), k.tokens, k.app_daily_tokens));
        const on = [["style", "ad.f.style"], ["cache", "ad.f.cache"], ["moderation", "ad.f.mod"], ["own_keys", "ad.f.byok"], ["media", "ad.f.media"]].filter(([f]) => k[f]).map(([, l]) => t(l));
        if (on.length) card.append(el("div", "pc-model", on.join(" · ")));
        return card;
      }));
      const f = data.features || {}, extras = [];
      const fact = (label, value) => { const row = el("div", "row"); const v = el("b", null, value); v.dir = "ltr"; row.append(el("span", null, label), v); return row; };
      const fcard = (title, sub, rows, err) => {
        const card = el("article", "pcard"); const top = el("div", "pc-top"); const name = el("div"); name.append(el("div", "pc-name", title), el("div", "pc-model", sub));
        const b = el("span", "badge ok"); b.append(el("span", "dot ok"), document.createTextNode(t("ad.on"))); top.append(name, b);
        const body = el("div", "pc-m"); body.append(...rows); card.append(top, body); if (err) card.append(el("div", "pc-err", err)); return card;
      };
      if (f.cache && f.cache.enabled) extras.push(fcard(t("ad.f.cache"), dur(f.cache.ttl_secs), [fact(t("ad.hits"), fmt(f.cache.hits)), fact(t("ad.saved"), fmt(f.cache.entries))]));
      if (f.moderation && f.moderation.enabled) extras.push(fcard(t("ad.f.mod"), f.moderation.model, [metric(t("ad.checked"), f.moderation.requests, f.moderation.daily_requests), fact(t("ad.blocked"), fmt(f.moderation.blocked))], f.moderation.last_error));
      if (f.own_keys && f.own_keys.enabled) extras.push(fcard(t("ad.f.byok"), (f.own_keys.providers || []).join(", "), [fact(t("ad.ownreq"), fmt(f.own_keys.requests))]));
      if (f.media && f.media.enabled) {
        const mp = (f.media.providers || []).filter((p) => p.enabled);
        const kinds = [...new Set(mp.map((p) => p.kind))].join(", ");
        const err = mp.map((p) => p.last_error && `${p.name}: ${p.last_error}`).filter(Boolean).join("\n");
        extras.push(fcard(t("ad.f.media"), kinds, mp.map((p) => metric(p.name, p.requests, p.daily_requests)), err));
      }
      if (f.alerts && (f.alerts.telegram || f.alerts.webhook)) {
        const ch = [f.alerts.telegram && "Telegram", f.alerts.webhook && "Webhook"].filter(Boolean).join(" · ");
        const card = fcard(t("ad.f.alerts"), ch, [fact(t("ad.warnat"), f.alerts.threshold_percent + "%")]);
        const btn = el("button", "btn btn-ghost btn-sm", t("ad.test")); btn.type = "button";
        const out = el("div", "pc-model");
        btn.addEventListener("click", async () => {
          btn.disabled = true; out.textContent = "…";
          try {
            const r = await fetch("/admin/api/test-alert", { method: "POST", headers: { Authorization: "Bearer " + key }, cache: "no-store" });
            const j = await r.json().catch(() => ({}));
            out.textContent = (j.channels || []).map((c) => `${c.channel}: ${c.ok ? t("ad.test.ok") : t("ad.test.fail") + (c.error ? ` (${c.error})` : "")}`).join(" · ") || t("ad.test.fail");
          } catch { out.textContent = t("ad.test.fail"); }
          btn.disabled = false;
        });
        card.append(btn, out); extras.push(card);
      }
      $("#extras").replaceChildren(...extras); $("#extras-sec").classList.toggle("hidden", !extras.length);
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

  // ---------- Status page ----------
  function statusPage() {
    const head = $("[data-st-head]"), dot = $("[data-st-dot]"), meta = $("[data-st-meta]"), list = $("[data-st-list]");
    if (!head) return;
    head.removeAttribute("data-i18n");
    let last;
    const up = (s) => { const d = Math.floor(s / 86400); return (d ? d + "d " : "") + dur(s % 86400 || 60); };
    const paint = () => {
      if (last === undefined) return;
      if (!last) { dot.className = "st-dot bad"; head.textContent = t("stp.down"); meta.textContent = ""; list.replaceChildren(); return; }
      const on = last.providers.filter((p) => p.enabled), ready = on.filter((p) => p.available).length;
      const state = !ready ? ["bad", "stp.none"] : ready < on.length ? ["warn", "stp.some"] : ["ok", "stp.up"];
      dot.className = "st-dot " + state[0]; head.textContent = t(state[1]);
      meta.textContent = `${t("stp.ver")} ${last.version} · ${t("stp.uptime")} ${up(last.uptime_seconds || 0)}`;
      list.replaceChildren(...last.providers.map((p, i) => {
        const st = !p.enabled ? ["off", "stp.off"] : p.available ? ["ok", "stp.ok"] : ["warn", "stp.rest"];
        const li = el("li", "st-row"); li.style.setProperty("--d", i * 60 + "ms");
        li.append(el("span", "st-ind " + st[0]), el("span", "st-name mono", p.name), el("span", "st-state " + st[0], t(st[1])));
        return li;
      }));
      setVersion(last.version);
    };
    const tick = async () => { last = await status(); paint(); };
    document.addEventListener("tf:lang", paint);
    tick(); setInterval(tick, 15000);
  }

  const page = document.body.dataset.page;
  chrome();
  docOrigin();
  motion();
  (lang === "en" ? Promise.resolve(applyLang()) : setLang(lang, false)).then(() => {
    if (page === "home") home();
    if (page === "playground") playground();
    if (page === "admin") admin();
    if (page === "status") statusPage();
    if (page !== "home" && page !== "admin") status().then((s) => s && setVersion(s.version));
  });
})();
