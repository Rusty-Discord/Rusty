# Fetch: `phoenix.fetch`

Needs `http`. Where: all.

```ts
fetch(url: string, init?: { method?: string; headers?: Record<string, string>; body?: string | object }): Promise<{
  status: number; ok: boolean; text(): string; json<T>(): T;
}>
```

HTTP to any host. A non-string `body` is sent as JSON. The same permission lets Rusty draw images and open links from any host for the plugin (without it, only Discord's own hosts).

```ts
async function translate(text: string, to: string): Promise<string | null> {
  try {
    const res = await phoenix.fetch("https://api.example.com/translate", {
      method: "POST",
      body: { text, to },
    });
    return res.ok ? res.json<{ text: string }>().text : null;
  } catch (err) {
    phoenix.log.warn("translate failed", String(err));
    return null;
  }
}
```

## Pitfalls

- There is no global `fetch`, no streaming, no `Blob`, `FormData`, `AbortController`, `URLSearchParams` or `TextEncoder`. Build query strings with `encodeURIComponent`.
- `text()` and `json()` are synchronous, unlike the browser's.
- Requests to Discord's API go through [`phoenix.discord`](discord.md), which adds the session; `fetch` never carries it.
- Say in the plugin's description which service it talks to, and send only what the feature needs.
- Sending data to Discord webhooks is blocked by Rusty's scanner.
