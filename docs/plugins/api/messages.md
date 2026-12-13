# Messages: `phoenix.messages`

Needs `messages`. Where: all unless noted.

| Member | Type | Notes |
| --- | --- | --- |
| `addLocal(channelId, content, { author?, guildId?, embeds? })` | `string` (the new id) | A message only this device shows; nothing reaches Discord. `author` defaults to "Phoenix". It lands just before the next gateway event Phoenix handles. |
| `updateLocal(message)` | `boolean` | `message` needs `id` and `channel_id`. |
| `deleteLocal(channelId, id)` | `boolean` | |
| `onSend((text, ctx) => string \| false \| void)` | `Remover` | Runs before a message from the message box is sent, after slash commands. Return new text, `false` to cancel, nothing to keep it. |
| `onEmojiPick((emojiId, ctx) => string \| void)` | `Remover` | A custom emoji pressed in the message-box picker: return text to append instead. While a handler exists, emojis that need Nitro show unlocked in that picker and autocomplete. Desktop never calls it (only the unlock applies). |
| `onStickerPick((stickerId, ctx) => boolean \| void)` | `Remover` | A sticker pressed in the picker: return `true` to take the press (Phoenix neither sends it nor shows an ad). |

`ctx` is a `UiContext`: `channelId` (the open channel), `currentUserId`, `reply(text)`.

```ts
phoenix.messages.onSend((text) => {
  if (text.startsWith("!shrug")) return text.replace("!shrug", "¯\\_(ツ)_/¯");
});

phoenix.messages.onEmojiPick((id) => `https://cdn.discordapp.com/emojis/${id}.webp?size=48`);

const id = phoenix.messages.addLocal(channelId, "Saved 3 messages.", { author: "My Plugin" });
```

## Pitfalls

- `onSend` sees what the user typed; don't log it.
- Local messages are only on this device and vanish on restart; never use `dispatch`/`enqueue` to fake real messages.
- An emoji link as text is sent as the user's message: only do it when the user picked that emoji.
