# tokenfair (JavaScript)

A small client for a [Tokenfair](../../README.md) gateway. It works in browsers, Node 18+, Deno, Bun and React Native, with no dependencies.

```js
import { Tokenfair, TokenfairError } from "tokenfair";

const ai = new Tokenfair({
  baseUrl: "https://ai.example.com",
  key: "tf_pk_...",                                    // browser key on a website, tf_mk_ in a phone app
  userToken: async () => (await supabase.auth.getSession()).data.session?.access_token,
});

try {
  const reply = await ai.chat("Hello!");
  await ai.chat("Write a poem", { onToken: (piece) => output.append(piece) });
} catch (e) {
  if (e instanceof TokenfairError) showMessage(e.message); // already in the user's language
}
```

Until it is published, install it from the repository folder: `npm install ./sdk/js`, or copy `index.js` into your project.

## Options

| Option | What it is |
|---|---|
| `baseUrl` | Your gateway |
| `key` | A Tokenfair key. Never put a server key (`tf_sk_`) in a web page or an app |
| `userToken` | The signed-in user's login token, or a function that returns it |
| `deviceId` | For mobile keys without login: a random id you save once per install (`Tokenfair.newDeviceId()`) |
| `user` | The user's id, for server keys on your own server |
| `lang` | Language of Tokenfair's own messages, such as `"ar"` |

## Speech and images

These need `[media]` turned on in the gateway.

```js
const text = await ai.transcribe(recordedBlob, { language: "ar" });
const { audio, contentType } = await ai.speak("مرحبا بك");
new Audio(URL.createObjectURL(new Blob([audio], { type: contentType }))).play();
const { dataUrl } = await ai.image("a red fox in the snow");
```

After each call, `ai.remaining` holds the requests the user has left today, and `ai.provider` the provider that answered.

Errors are `TokenfairError` with `status`, `code` (such as `user_daily_limit`), `retryAfter` in seconds and `resetsAt`.

Run the tests with `npm test` (Node 18+).
