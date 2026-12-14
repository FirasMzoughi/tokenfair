# Prompt for Lovable, Bolt and similar builders

Replace `https://ai.example.com` with your Tokenfair address and `tf_pk_...` with your browser key
(add your app's domain to that key's `allowed_origins` first). Then paste this into the builder:

```text
Add an AI assistant to this app using Tokenfair.

1. In index.html, inside <head>, add exactly:
   <script src="https://ai.example.com/sdk.js" data-key="tf_pk_your_browser_key"></script>
2. Call it with: const reply = await window.tokenfair.chat(messages, { onToken })
   - messages is an array of { role: "user" | "assistant", content: string }
   - onToken(text) is called for each streamed piece; append it to the reply on screen
3. The signed-in user's Supabase session is sent automatically. Do not add any other AI API key.
4. If the call throws, show error.message to the user as it is: it is already written for them, in their language.
```

Your landing page (`/`) shows the same prompt with your real address filled in.
