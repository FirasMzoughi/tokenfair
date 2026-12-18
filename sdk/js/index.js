/*! Tokenfair client — MIT.
 *  Works in browsers, Node 18+, Deno, Bun and React Native (anything with fetch).
 *
 *  import { Tokenfair } from "tokenfair";
 *  const ai = new Tokenfair({ baseUrl: "https://ai.example.com", key: "tf_pk_..." });
 *  const reply = await ai.chat("Hello!");
 */

export class TokenfairError extends Error {
  constructor(message, status, body) {
    super(message);
    this.name = "TokenfairError";
    const e = (body && body.error) || {};
    /** HTTP status, or 0 when the gateway could not be reached. */
    this.status = status;
    /** Tokenfair's code, such as "user_daily_limit" or "visitor_daily_limit". */
    this.code = e.code || null;
    /** Seconds until the user can try again, when the limit says so. */
    this.retryAfter = e.retry_after_seconds ?? null;
    /** When the daily share renews (ISO time). */
    this.resetsAt = e.resets_at || null;
    this.body = body || null;
  }

  /** True when the user has used today's share or is going too fast. */
  get isLimit() {
    return this.status === 429;
  }
}

function randomId() {
  const c = globalThis.crypto;
  if (c && typeof c.randomUUID === "function") return c.randomUUID();
  let s = "";
  for (let i = 0; i < 32; i++) s += Math.floor(Math.random() * 16).toString(16);
  return s;
}

export class Tokenfair {
  /**
   * @param {object} o
   * @param {string} o.baseUrl   your gateway, e.g. "https://ai.example.com"
   * @param {string} o.key       a Tokenfair key (browser tf_pk_, mobile tf_mk_, or server tf_sk_ on a server)
   * @param {string|(() => string|null|Promise<string|null>)} [o.userToken] the signed-in user's login token (Supabase or other JWT)
   * @param {string} [o.deviceId] a stable id for this install, for mobile keys without login
   * @param {string} [o.user]    the user's id, for server keys only
   * @param {string} [o.lang]    language of Tokenfair's own messages, such as "ar"
   * @param {typeof fetch} [o.fetch]
   */
  constructor(o) {
    if (!o || !o.baseUrl || !o.key) throw new TypeError("Tokenfair needs baseUrl and key");
    this.baseUrl = o.baseUrl.replace(/\/+$/, "");
    this.key = o.key;
    this.userToken = o.userToken ?? null;
    this.deviceId = o.deviceId ?? null;
    this.user = o.user ?? null;
    this.lang = o.lang ?? null;
    this._fetch = o.fetch || globalThis.fetch.bind(globalThis);
    /** Requests left today for this user, from the last answer (or null). */
    this.remaining = null;
    /** Provider that answered the last request (or null). */
    this.provider = null;
  }

  /** A random id to keep with the app's data and pass as deviceId. */
  static newDeviceId() {
    return randomId();
  }

  async _headers(extra) {
    const h = { Authorization: "Bearer " + this.key, ...extra };
    const token = typeof this.userToken === "function" ? await this.userToken() : this.userToken;
    if (token) h["X-User-Token"] = token;
    if (this.deviceId) h["X-Tokenfair-Device"] = this.deviceId;
    if (this.user) h["X-Tokenfair-User"] = this.user;
    if (this.lang) h["X-Tokenfair-Lang"] = this.lang;
    return h;
  }

  async _post(path, body, headers, signal) {
    let res;
    try {
      res = await this._fetch(this.baseUrl + path, {
        method: "POST",
        headers: await this._headers(headers),
        body,
        signal,
      });
    } catch (e) {
      if (e && e.name === "AbortError") throw e;
      throw new TokenfairError("Cannot reach the AI gateway.", 0, null);
    }
    const left = res.headers.get("x-tokenfair-requests-remaining");
    this.remaining = left === null ? null : Number(left);
    this.provider = res.headers.get("x-tokenfair-provider");
    if (!res.ok) {
      const j = await res.json().catch(() => null);
      const msg = (j && j.error && j.error.message) || `AI request failed (${res.status})`;
      throw new TokenfairError(msg, res.status, j);
    }
    return res;
  }

  /**
   * Ask for a reply. Pass onToken to get the text as it is written.
   * @param {string | {role: string, content: string}[]} input
   * @param {{model?: string, maxTokens?: number, onToken?: (piece: string, full: string) => void, signal?: AbortSignal}} [opts]
   * @returns {Promise<string>}
   */
  async chat(input, opts = {}) {
    const messages = typeof input === "string" ? [{ role: "user", content: input }] : input;
    const stream = typeof opts.onToken === "function";
    const body = { model: opts.model || "auto", messages, stream };
    if (opts.maxTokens) body.max_tokens = opts.maxTokens;
    const res = await this._post("/v1/chat/completions", JSON.stringify(body), { "Content-Type": "application/json" }, opts.signal);
    if (!stream) {
      const data = await res.json();
      return data?.choices?.[0]?.message?.content ?? "";
    }
    let full = "";
    for await (const piece of sse(res)) {
      full += piece;
      opts.onToken(piece, full);
    }
    return full;
  }

  /**
   * Speech to text.
   * @param {Blob | ArrayBuffer | Uint8Array} audio
   * @param {{filename?: string, language?: string, prompt?: string, model?: string, signal?: AbortSignal}} [opts]
   * @returns {Promise<string>} the text
   */
  async transcribe(audio, opts = {}) {
    const form = new FormData();
    const blob = audio instanceof Blob ? audio : new Blob([audio]);
    form.append("file", blob, opts.filename || "audio.m4a");
    form.append("model", opts.model || "auto");
    if (opts.language) form.append("language", opts.language);
    if (opts.prompt) form.append("prompt", opts.prompt);
    const res = await this._post("/v1/audio/transcriptions", form, {}, opts.signal);
    const data = await res.json();
    return data.text ?? "";
  }

  /**
   * Text to speech. Arabic text gets an Arabic voice when the gateway has one.
   * @param {string} text
   * @param {{voice?: string, model?: string, signal?: AbortSignal}} [opts]
   * @returns {Promise<{audio: ArrayBuffer, contentType: string}>}
   */
  async speak(text, opts = {}) {
    const body = { model: opts.model || "auto", input: text };
    if (opts.voice) body.voice = opts.voice;
    const res = await this._post("/v1/audio/speech", JSON.stringify(body), { "Content-Type": "application/json" }, opts.signal);
    return { audio: await res.arrayBuffer(), contentType: res.headers.get("content-type") || "audio/wav" };
  }

  /**
   * Make an image.
   * @param {string} prompt
   * @param {{model?: string, seed?: number, signal?: AbortSignal}} [opts]
   * @returns {Promise<{base64: string, dataUrl: string}>}
   */
  async image(prompt, opts = {}) {
    const body = { model: opts.model || "auto", prompt };
    if (opts.seed !== undefined) body.seed = opts.seed;
    const res = await this._post("/v1/images/generations", JSON.stringify(body), { "Content-Type": "application/json" }, opts.signal);
    const data = await res.json();
    const item = (data.data && data.data[0]) || {};
    let base64 = item.b64_json || "";
    let dataUrl = item.url || "";
    if (!base64 && dataUrl.startsWith("data:")) base64 = dataUrl.slice(dataUrl.indexOf(",") + 1);
    if (!dataUrl && base64) dataUrl = "data:image/jpeg;base64," + base64;
    return { base64, dataUrl };
  }
}

/** Text pieces from a server-sent events chat stream. */
async function* sse(res) {
  const dec = new TextDecoder();
  let buf = "";
  const lines = function* (flush) {
    let i;
    while ((i = buf.indexOf("\n")) >= 0 || (flush && buf)) {
      const line = (i >= 0 ? buf.slice(0, i) : buf).trim();
      buf = i >= 0 ? buf.slice(i + 1) : "";
      if (!line.startsWith("data:")) continue;
      const d = line.slice(5).trim();
      if (d === "[DONE]") continue;
      try {
        const piece = JSON.parse(d).choices?.[0]?.delta?.content;
        if (piece) yield piece;
      } catch {}
    }
  };
  if (res.body && typeof res.body.getReader === "function") {
    const reader = res.body.getReader();
    for (;;) {
      const r = await reader.read();
      if (r.done) break;
      buf += dec.decode(r.value, { stream: true });
      yield* lines(false);
    }
  } else {
    // React Native's fetch has no stream: read the whole answer.
    buf = await res.text();
  }
  yield* lines(true);
}

export default Tokenfair;
