# Discord API: `phoenix.discord`

Needs `discord`. `discord-read` is enough for `GET` requests; `discord-write` (also in `discord`) covers other methods and the interceptors. Where: all unless noted.

Requests go through the app's own HTTP client with the app's session. The plugin never sees the token or headers.

| Member | Type | Notes |
| --- | --- | --- |
| `request(path, init?)` | `Promise<FetchResponse>` | `path` relative to the API base, like `/users/@me`. `init` is `{ method?, headers?, body? }`; a non-string body is sent as JSON. |
| `get`, `delete(path, init?)`; `post`, `put`, `patch(path, body?, init?)` | `Promise<FetchResponse>` | |
| `me()` | `Promise<CurrentUser \| null>` | from the cache; `null` before the first login synced |
| `onRequest(filter, handler)` | `Remover` | intercepts the app's outgoing calls |
| `onResponse(filter, handler)` | `Remover` | intercepts responses |
| `authorize({ clientId, redirectUri, scopes?, responseType? })` | `Promise<string>` | Discord's OAuth2 screen; resolves to the redirect URL with the code |
| `command(name, args?)` | `Promise<T>` | desktop only: one of the client's named commands |

`FetchResponse` is `{ status, ok, text(), json() }`. Requests reject until the app has made one of its own (right after start).

## Interceptors

`filter` is `{ method?, pathPrefix?, pathSuffix?, pathIncludes? }`, checked in Rust, so other calls never enter JavaScript. Paths are API-relative, without the query.

- `onRequest` handler gets `{ method, path, body, json() }`. Return `false` to drop the request (a dropped message send or edit shows as failed), `{ body }` to replace the body, or nothing to pass it on. On phones a returned Promise does **not** hold the request (it goes on unchanged); desktop waits up to 60 s.
- `onResponse` handler gets `{ method, path, status, body, json() }`. Return `{ body }` (desktop also `{ status }`), sync or as a Promise; after 4 s the original reply is used.

```ts
// Drop the typing indicator.
phoenix.discord.onRequest({ method: "POST", pathSuffix: "/typing" }, () => false);

// Edit what you send.
phoenix.discord.onRequest({ method: "POST", pathSuffix: "/messages" }, (req) => {
  const body = req.json<{ content?: string }>();
  if (!body?.content) return;
  return { body: { ...body, content: body.content.trim() } };
});

// Read a profile when the app loads it.
phoenix.discord.onResponse({ method: "GET", pathSuffix: "/profile" }, (res) => {
  const profile = res.json<{ user?: { id: string } }>();
  if (profile?.user) phoenix.log.debug("profile", profile.user.id);
});

// A request the user asked for.
const res = await phoenix.discord.get(`/channels/${channelId}/pins`);
if (res.ok) phoenix.ui.toast(`${res.json<unknown[]>().length} pins`);
```

## Pitfalls

- Only send a request because the user did something that asks for it. No automation, polling, mass requests or self-bot behavior: that is what gets accounts banned, and the community repository refuses it.
- Never ask for, store or log a token; `authorize` URLs hold a credential too.
- Keep interceptor filters narrow; a handler on every request slows the app.
- Endpoint and payload shapes: https://docs.discord.food/.
