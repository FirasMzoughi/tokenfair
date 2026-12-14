# Good first issues

Ready-to-post first tasks for new contributors. Each one is small and touches one area.

1. **Native check of one translation.** Pick a language in `static/i18n/` (not `en` or `ar`), read it in the site with `?lang=xx`, and fix anything that reads like a machine. Label: `translation`, `good first issue`.
2. **A provider guide for one more free tier.** Add a page under `/keys` in `tools/content.py` for a provider with a lasting free tier (for example Cohere's trial key or a GitHub Models key), with limits and the date checked from its own page. Label: `docs`.
3. **Show the wait in the playground.** When the gateway answers with `retry_after_seconds`, show a small countdown under the message in `static/app.js`. Label: `ui`.
4. **`tokenfair check` command.** A CLI command that reads the config, calls each enabled provider once with a one-word prompt and prints which keys work. Label: `cli`.
5. **Arabic model test.** Send the same 20 Arabic prompts to each free model in the `arabic` route and write a short table of results in `docs/arabic-models.md`, so the default order is based on evidence. Label: `research`, `arabic`.
