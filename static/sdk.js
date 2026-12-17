/*! Tokenfair browser SDK — MIT. One line:
 *  <script src="https://YOUR-GATEWAY/sdk.js" data-key="tf_pk_..."></script>
 *  const reply = await tokenfair.chat("Hello!");
 */
(function () {
  "use strict";
  var script = document.currentScript;
  var base = script ? new URL(script.src).origin : location.origin;
  var key = script && script.getAttribute("data-key");

  // Finds the signed-in user's Supabase access token (supabase-js keeps it in localStorage).
  function supabaseToken() {
    try {
      for (var i = 0; i < localStorage.length; i++) {
        var k = localStorage.key(i);
        if (!/^sb-.+-auth-token$/.test(k)) continue;
        var v = JSON.parse(localStorage.getItem(k));
        var t = v && (v.access_token || (v.currentSession && v.currentSession.access_token));
        if (t) return t;
      }
    } catch (e) {}
    return null;
  }

  function TokenfairError(message, status, body) {
    var err = new Error(message);
    err.name = "TokenfairError";
    err.status = status;
    err.code = body && body.error && body.error.code;
    err.retryAfter = body && body.error && body.error.retry_after_seconds;
    err.resetsAt = body && body.error && body.error.resets_at;
    return err;
  }

  /**
   * chat(input, options) -> Promise<string>
   *  input:   a string, or an array of { role, content } messages
   *  options: { model, maxTokens, onToken(text), token, signal, lang, providerKey, provider }
   *  providerKey: the user's own key for `provider`, when the server allows it (never stored)
   */
  async function chat(input, opts) {
    opts = opts || {};
    var messages = typeof input === "string" ? [{ role: "user", content: input }] : input;
    var headers = { "Content-Type": "application/json", Authorization: "Bearer " + (opts.key || key) };
    var token = opts.token === undefined ? supabaseToken() : opts.token;
    if (token) headers["X-User-Token"] = token;
    if (opts.lang) headers["X-Tokenfair-Lang"] = opts.lang;
    if (opts.providerKey) headers["X-Tokenfair-Provider-Key"] = opts.providerKey;
    if (opts.provider) headers["X-Tokenfair-Provider"] = opts.provider;
    var stream = typeof opts.onToken === "function";
    var body = { model: opts.model || "auto", messages: messages, stream: stream };
    if (opts.maxTokens) body.max_tokens = opts.maxTokens;

    var res = await fetch(base + "/v1/chat/completions", {
      method: "POST", headers: headers, body: JSON.stringify(body), signal: opts.signal,
    });
    chat.remaining = res.headers.get("x-tokenfair-requests-remaining");
    if (!res.ok) {
      var j = await res.json().catch(function () { return null; });
      throw TokenfairError((j && j.error && j.error.message) || "AI request failed (" + res.status + ")", res.status, j);
    }
    if (!stream) {
      var data = await res.json();
      return (data.choices && data.choices[0] && data.choices[0].message && data.choices[0].message.content) || "";
    }
    var reader = res.body.getReader(), dec = new TextDecoder(), buf = "", full = "";
    for (;;) {
      var r = await reader.read();
      if (r.done) break;
      buf += dec.decode(r.value, { stream: true });
      var i;
      while ((i = buf.indexOf("\n")) >= 0) {
        var line = buf.slice(0, i).trim();
        buf = buf.slice(i + 1);
        if (line.indexOf("data:") !== 0) continue;
        var d = line.slice(5).trim();
        if (d === "[DONE]") continue;
        try {
          var piece = JSON.parse(d).choices[0].delta.content;
          if (piece) { full += piece; opts.onToken(piece, full); }
        } catch (e) {}
      }
    }
    return full;
  }

  window.tokenfair = { chat: chat, version: "0.1.0" };
})();
