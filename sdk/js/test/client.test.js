import { test } from "node:test";
import assert from "node:assert/strict";
import { Tokenfair, TokenfairError } from "../index.js";

function fakeFetch(handler) {
  const calls = [];
  const f = async (url, init) => {
    calls.push({ url, init });
    return handler(url, init);
  };
  f.calls = calls;
  return f;
}

const json = (v, status = 200, headers = {}) =>
  new Response(JSON.stringify(v), { status, headers: { "content-type": "application/json", ...headers } });

test("chat sends the key, device id and language", async () => {
  const f = fakeFetch(() => json({ choices: [{ message: { content: "hi" } }] }, 200, { "x-tokenfair-requests-remaining": "4", "x-tokenfair-provider": "groq" }));
  const ai = new Tokenfair({ baseUrl: "https://gw.test/", key: "tf_mk_x", deviceId: "dev-1", lang: "ar", fetch: f });
  assert.equal(await ai.chat("hello"), "hi");
  const { url, init } = f.calls[0];
  assert.equal(url, "https://gw.test/v1/chat/completions");
  assert.equal(init.headers.Authorization, "Bearer tf_mk_x");
  assert.equal(init.headers["X-Tokenfair-Device"], "dev-1");
  assert.equal(init.headers["X-Tokenfair-Lang"], "ar");
  assert.deepEqual(JSON.parse(init.body).messages, [{ role: "user", content: "hello" }]);
  assert.equal(ai.remaining, 4);
  assert.equal(ai.provider, "groq");
});

test("chat streams pieces", async () => {
  const sse = ["hel", "lo"].map((p) => `data: ${JSON.stringify({ choices: [{ delta: { content: p } }] })}\n\n`).join("") + "data: [DONE]\n\n";
  const f = fakeFetch(() => new Response(sse, { headers: { "content-type": "text/event-stream" } }));
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", fetch: f });
  const seen = [];
  const full = await ai.chat("x", { onToken: (p) => seen.push(p) });
  assert.equal(full, "hello");
  assert.deepEqual(seen, ["hel", "lo"]);
});

test("a token function is called each time", async () => {
  let n = 0;
  const f = fakeFetch(() => json({ choices: [{ message: { content: "ok" } }] }));
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", userToken: async () => `jwt-${++n}`, fetch: f });
  await ai.chat("a");
  await ai.chat("b");
  assert.equal(f.calls[1].init.headers["X-User-Token"], "jwt-2");
});

test("limits become a TokenfairError", async () => {
  const f = fakeFetch(() => json({ error: { message: "Used up", code: "user_daily_limit", retry_after_seconds: 60, resets_at: "2026-12-19T00:00:00Z" } }, 429));
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", fetch: f });
  await assert.rejects(ai.chat("x"), (e) => {
    assert.ok(e instanceof TokenfairError);
    assert.equal(e.message, "Used up");
    assert.equal(e.code, "user_daily_limit");
    assert.equal(e.retryAfter, 60);
    assert.ok(e.isLimit);
    return true;
  });
});

test("network failure has status 0", async () => {
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", fetch: async () => { throw new TypeError("fail"); } });
  await assert.rejects(ai.chat("x"), (e) => e instanceof TokenfairError && e.status === 0);
});

test("transcribe uploads a file", async () => {
  const f = fakeFetch(() => json({ text: "heard" }));
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", fetch: f });
  assert.equal(await ai.transcribe(new Uint8Array([1, 2, 3]), { language: "ar" }), "heard");
  const { url, init } = f.calls[0];
  assert.equal(url, "https://gw.test/v1/audio/transcriptions");
  assert.ok(init.body instanceof FormData);
  assert.equal(init.body.get("language"), "ar");
  assert.equal((await init.body.get("file").arrayBuffer()).byteLength, 3);
});

test("speak returns audio bytes", async () => {
  const f = fakeFetch(() => new Response(new Uint8Array([82, 73, 70, 70]), { headers: { "content-type": "audio/wav" } }));
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", fetch: f });
  const out = await ai.speak("hello", { voice: "troy" });
  assert.equal(out.contentType, "audio/wav");
  assert.equal(out.audio.byteLength, 4);
  assert.deepEqual(JSON.parse(f.calls[0].init.body), { model: "auto", input: "hello", voice: "troy" });
});

test("image gives base64 and a data URL", async () => {
  const f = fakeFetch(() => json({ data: [{ b64_json: "QUJD" }] }));
  const ai = new Tokenfair({ baseUrl: "https://gw.test", key: "k", fetch: f });
  const img = await ai.image("a fox");
  assert.equal(img.base64, "QUJD");
  assert.equal(img.dataUrl, "data:image/jpeg;base64,QUJD");
});

test("baseUrl and key are required", () => {
  assert.throws(() => new Tokenfair({ key: "k" }), TypeError);
});
