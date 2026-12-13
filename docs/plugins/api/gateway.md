# Gateway: events, hooks, dispatch

Needs `gateway` (`rewrite`, included in `gateway`, is what lets `before` change or drop events). Where: all.

| Member | Type |
| --- | --- |
| `phoenix.gateway` | one opaque handle (`Sig<P>`) per event in the client's registry, read from the running binary |
| `phoenix.on(sig, listener)` | observes the payload after the client handled it |
| `phoenix.hook(sig, { before?, after? })` | `before(payload)`: return a payload to replace it, `false` to drop the event, nothing to pass it on (with your edits). `after(payload, ok)`: after the client's handler; `ok` is false when it failed |
| `phoenix.dispatch(sig, payload)` | feeds a payload to the client's handler, skipping plugins; only inside a gateway hook; returns whether it was accepted |
| `phoenix.enqueue(sig, payload)` | like `dispatch` from anywhere; lands just before the next event the client handles |
| `phoenix.gateway.onSend(op, handler)` | desktop, needs `hooks`: outgoing frames by opcode; Identify (2) and Resume (6) can't be hooked |

## Events

Names are the registry's event names in camel case: `MESSAGE_CREATE` is `phoenix.gateway.messageCreate`. Typed payloads (`Phoenix.GatewayPayloads`):

| Handle | Payload |
| --- | --- |
| `ready` | `{ v, user: CurrentUser, session_id }` |
| `userUpdate` | `CurrentUser` |
| `messageCreate`, `messageUpdate` | `GatewayMessage` (a `Message` with `guild_id`, `member`, `channel_type`) |
| `messageDelete` | `{ id, channel_id, guild_id? }` |
| `messageDeleteBulk` | `{ ids, channel_id, guild_id? }` |
| `guildCreate` | `{ id, emojis?, channels? }` (the parts plugins read) |
| `guildEmojisUpdate` | `{ guild_id, emojis }` |

Every other event in the registry is there as `Sig<unknown>` and may be missing on a build: check before use, and list a build's events with `Object.keys(phoenix.gateway)` in the Console prompt. Payload shapes: https://docs.discord.food/.

```ts
phoenix.on(phoenix.gateway.messageDelete, (e) => phoenix.log.info("deleted", e.id));

phoenix.hook(phoenix.gateway.messageCreate, {
  before(message) {
    if (blocked.has(message.author.id)) return false; // never shown
    message.content = message.content.replaceAll("teh", "the");
  },
});

const typing = phoenix.gateway.typingStart;
if (typing) phoenix.on(typing, (p) => phoenix.log.debug("typing", p));
```

## Pitfalls

- `READY` is applied outside the registry on mobile: its `after` hooks run before the app applied it, and it can't be dropped.
- Replacements are serialized with `JSON.stringify`: numbers above 2^53 lose precision (snowflakes are strings, so they're fine).
- Phoenix fills the edit box from the stored message: rewriting your own `messageCreate` changes what an edit posts.
- Keep `before` fast; it runs on every event of that kind.
- Never `enqueue` fake messages into real channels to test something. Use `phoenix.messages.addLocal`.
- Client-only Flux actions (Valenced's `CHANNEL_SELECT`, `TYPING_START_LOCAL`) don't exist here: see [Valenced migration](../valenced-migration.md#flux-events).
