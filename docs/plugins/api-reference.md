# API reference (script plugins)

Every script plugin gets one global, `phoenix`, typed as `Phoenix.Api` in [`crates/runtime/phoenix.d.ts`](../../crates/runtime/phoenix.d.ts). This page lists all of it, grouped by what it's for. The `.d.ts` is the source of truth: when this page and it disagree, the `.d.ts` wins (and please fix this page).

Conventions used below:

- **Needs** is the [permission](manifest.md#permissions) a member needs. Without it the member is `undefined` or throws.
- **Where** says which hosts draw or run it: `mobile` (Android and iOS), `desktop` (Desktop Phoenix), or `all`. A member marked optional in the `.d.ts` (`?`) can be missing on some builds: feature-detect it (`phoenix.ui.addMemberDecoration?.(...)`).
- A `Remover` is a function that undoes the registration. Some have `update(id?)` to draw again. Everything a plugin registers is also removed when it stops, so keep removers only when you undo something yourself.
- Colors are 32-bit ARGB numbers: `0xff5865f2` is opaque blurple.
- Icons (`Phoenix.Icon`) are `res://` drawables from Phoenix, like `res://ic_mana_bell`. Rusty's own code uses these, so they are known to exist: `ic_mana_bell`, `ic_mana_chat`, `ic_mana_checkmark_large`, `ic_mana_circle_check`, `ic_mana_circle_information`, `ic_mana_circle_x`, `ic_mana_copy`, `ic_mana_download`, `ic_mana_flag`, `ic_mana_globe_earth`, `ic_mana_hammer`, `ic_mana_heart`, `ic_mana_home`, `ic_mana_link`, `ic_mana_lock`, `ic_mana_more_vertical`, `ic_mana_paint_palette`, `ic_mana_paper`, `ic_mana_play`, `ic_mana_plus_large`, `ic_mana_puzzle_piece`, `ic_mana_refresh`, `ic_mana_send_message`, `ic_mana_settings`, `ic_mana_shield`, `ic_mana_tag`, `ic_mana_trash`, `ic_mana_user`, `ic_mana_wrench`. `manaIcons` in [`docs/phoenix-356207.json`](../phoenix-356207.json) lists 286 more extracted from the APK (that list is not complete). `phoenix.ui.icon("CopyIcon")` turns a Discord/Valenced icon name into one.

## Core

| Member | Needs | Where | What it does |
| --- | --- | --- | --- |
| `phoenix.platform` | - | all | `"android"`, `"ios"`, `"windows"`, `"linux"` or `"macos"`. |
| `phoenix.log.debug/info/warn/error(...args)` | - | all | Lines in **Settings > Rusty > Console**. Values of `secret` settings are replaced with `[redacted]`. |
| `phoenix.sleep(ms)` | - | all | Promise that resolves after `ms`, at most one hour. Works on every Rusty version. |
| `phoenix.onUnload(fn)` | - | all | Runs when the plugin is turned off, reloaded or removed. Stop loops and undo state here. |
| `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval` (globals) | - | all | Browser-style timers. Each plugin's are its own and are cleared when it is turned off, reloaded or removed; one plugin can't clear another's. The callback must be a function (strings are never run), and intervals run at most every 10 ms. Builds older than the timers lack them: use `phoenix.sleep` to support those. |

```ts
let running = true;
phoenix.onUnload(() => (running = false));
(async () => {
  while (running) {
    await phoenix.sleep(60_000);
    phoenix.log.debug("tick");
  }
})();
```

## Storage and settings

| Member | Needs | What it does |
| --- | --- | --- |
| `phoenix.storage.get<T>(key)` | - | The stored JSON value, or `undefined`. |
| `phoenix.storage.set(key, value)` | - | Stores any JSON value; written to disk on every change. |
| `phoenix.storage.delete(key)`, `keys()` | - | Removes one key; lists keys. |
| `phoenix.settings.define(schema)` | - | Draws the plugin's settings page and returns an object whose properties read the current values. See [Settings](settings.md). |

Setting types: `switch`, `text` (`multiline` on desktop), `secret`, `select`, `multiselect`, `number`, `button` (`onPress`), `notice` (`variant: "danger"`), `heading` (starts a titled group, phones). Each value setting takes `title`, `description`, `default` and `onChange(value)`. A `select` setting can also be assigned (`settings.mode = "all"`) to move its checkmark without calling `onChange`.

## Gateway events

Needs `gateway`.

`phoenix.gateway` holds one opaque handle per event in the client's registry, read from the running binary: `phoenix.gateway.messageCreate`, `messageUpdate`, `messageDelete`, `messageDeleteBulk`, `ready`, `userUpdate`, `guildCreate`, `guildEmojisUpdate` are typed; any other event is there by its camel-case name (`phoenix.gateway.typingStart`) as `Sig<unknown>`, and can be missing on a build, so check it.

| Member | What it does |
| --- | --- |
| `phoenix.on(sig, listener)` | Observes the payload after the client handled it. |
| `phoenix.hook(sig, { before?, after? })` | `before(payload)` runs before the client: return a new payload to replace it, `false` to drop the event, nothing to pass it on (mutations included). `after(payload, ok)` runs after the client's handler. Replacements are re-serialized with `JSON.stringify` (integers above 2^53 lose precision; snowflakes are strings, so they're fine). |
| `phoenix.dispatch(sig, payload)` | Feeds a payload to the client's own handler for `sig`, skipping plugins. Only inside a gateway hook; returns whether the client accepted it. |
| `phoenix.enqueue(sig, payload)` | Like `dispatch` from anywhere: it lands just before the next gateway event the client handles. |
| `phoenix.gateway.onSend(op, handler)` | Desktop only, needs `hooks`. Intercepts outgoing gateway frames by numeric opcode (3 presence, 4 voice state, ...): return a new `d` payload, `false` to drop the frame, or nothing. Identify (2) and Resume (6) carry credentials and can't be hooked. |

```ts
phoenix.hook(phoenix.gateway.messageCreate, {
  before(msg) {
    if (msg.content.includes("spoiler")) msg.content = "||" + msg.content + "||";
  },
});

phoenix.on(phoenix.gateway.messageDelete, (del) => {
  phoenix.log.info(`deleted ${del.id} in ${del.channel_id}`);
});
```

`READY` is applied outside the registry on mobile: its `after` hooks run before the app has applied it, and it can't be dropped. Payload shapes follow https://docs.discord.food/.

## Stores (the cache)

Needs `gateway`.

`phoenix.stores.sql<Row>(query, ...args)` runs read-only SQL over Phoenix's own cache (`cache.sqlite`), at most 10000 rows. Arguments bind to `?` as text. Tables hold a key `k` and a JSON blob `v`; read JSON with SQLite's `json_extract`.

```ts
const rows = await phoenix.stores.sql<{ name: string }>(
  "select json_extract(v, '$.name') as name from guilds limit 10",
);
```

Table and column layouts change with Discord builds: list them first with `phoenix.stores.sql("select name from sqlite_master").then((r) => phoenix.log.info(JSON.stringify(r)))` in the Console prompt. Known tables and keys: `users` (`k` is the user id zero-padded to 20 digits), `members` (`<guild>:<user>`, both padded), `channels` (`<guild>:<channel>`, guild `0` for DMs), `messages` (`<channel>:<message>`), `guilds`, and `meta` (`me` is the signed-in user, `selected` the open channel). Values are JSON blobs: `json_extract(CAST(v AS TEXT), '$.username')`.

## Discord's API

Needs `discord` (`discord-read` is enough for `GET`).

Requests go through the app's own HTTP client with the app's session. The plugin never sees the token or headers. Paths are relative to the API base. Requests reject until the app has made one request of its own (right after start).

| Member | What it does |
| --- | --- |
| `request(path, init?)`, `get`, `delete`, `post(path, body?)`, `put`, `patch` | Returns `{ status, ok, text(), json() }`. A non-string `body` is sent as JSON. |
| `me()` | The signed-in user from the cache, or `null`. |
| `onRequest(filter, handler)` | Intercepts the app's outgoing API calls matching `filter` (`method`, `pathPrefix`, `pathSuffix`, `pathIncludes`, checked in Rust). Return `false` to drop, `{ body }` to replace the body, nothing to pass. On mobile a returned Promise doesn't hold the request. |
| `onResponse(filter, handler)` | Intercepts responses. Return `{ body }` (desktop also `{ status }`), sync or as a Promise, with a 4 s fallback to the original. |
| `authorize({ clientId, redirectUri, scopes?, responseType? })` | Opens Discord's own OAuth2 authorize screen and resolves to the redirect URL with the code. Never log the URL. |
| `command(name, args?)` | Desktop only: runs one of the client's named commands. Many act as the account: treat like `post`. |

```ts
phoenix.discord.onRequest({ method: "POST", pathSuffix: "/messages" }, (req) => {
  const body = req.json<{ content?: string }>();
  if (body?.content) return { body: { ...body, content: body.content.replaceAll("teh", "the") } };
});
```

Only send a request because the user did something that asks for it. No automation, ever (see [Safety](safety.md)).

## HTTP

Needs `http`.

`phoenix.fetch(url, { method?, headers?, body? })` returns `{ status, ok, text(), json() }`. There is no streaming, `Blob`, `FormData` or `AbortController`. The same permission lets Rusty draw images and open links from any host for the plugin.

## Messages

Needs `messages`.

| Member | What it does |
| --- | --- |
| `addLocal(channelId, content, { author?, guildId?, embeds? })` | A message only this device shows; returns its id. Nothing reaches Discord. |
| `updateLocal(message)`, `deleteLocal(channelId, id)` | Change or remove a local message. |
| `onSend((text, ctx) => string \| false \| void)` | Runs before a message from the message box is sent, after slash commands. Return new text, `false` to cancel, or nothing. |
| `onEmojiPick((emojiId, ctx) => string \| void)` | A custom emoji pressed in the message box picker: return text to append instead. While a handler exists, emojis that need Nitro show unlocked in that picker. |
| `onStickerPick((stickerId, ctx) => boolean \| void)` | A sticker pressed in the picker: return `true` to take the press. |

`ctx` is a `UiContext`: `channelId` (the open channel), `currentUserId`, and `reply(text)` which posts a local message there.

## Slash commands

No permission.

```ts
phoenix.commands.register({
  name: "roll",
  description: "Rolls a die",
  options: [{ name: "sides", type: "integer", description: "How many sides" }],
  execute(args, ctx) {
    const sides = Number(ctx.options?.sides ?? 6);
    return `rolled ${1 + Math.floor(Math.random() * sides)}`; // returned text is sent
  },
});
```

`execute(args, ctx)` gets the text after `/name` and the parsed `ctx.options`. Return text (or `{ content }`) to send it as the user's message, or nothing; `ctx.reply(text)` shows text only to the user. Option types: `text`, `integer`, `number`, `boolean`, `user`, `channel`, `role`; required options come first. Mobile reads options from the words typed after the name (a `"quoted run"` is one word, a last `text` option takes the rest). `phoenix.commands.list()` lists every plugin's commands.

## UI

No permission unless noted. Callbacks run off the UI thread, so results land a moment later. Everything goes away when the plugin stops.

### Buttons

| Member | Where | What it does |
| --- | --- | --- |
| `addHeaderButton({ icon, label, tint?, priority?, onPress(ctx) })` | all | A button in the chat header, left of search (desktop: channel toolbar). Returns a remover with `update({ icon?, label?, tint? })`. |
| `addComposerButton(options)` | all | In the message box, left of the emoji button. Desktop draws it when `icon` is SVG source. |
| `addAccountButton(options)` | desktop | In the account row at the foot of the channel list. |
| `addServerListButton?({ label, onPress })` | desktop | A button under Home in the server list. |

### Text and icons next to Discord's

`render` returns a `Rendered`: a string, `{ text?, color?, tint?, icons? }`, or nothing. `icons` are `{ svg }` or `{ frames, frameMs }` with optional `color`, `uri` (PNG, WebP or `data:` URI, which phones draw since they don't draw SVG) and `radius`.

| Member | Where | What it does |
| --- | --- | --- |
| `addMessageAccessory({ placement?: "content" \| "header", priority?, render(ctx) })` | all | A line under each message (or after its timestamp). `ctx` is a `MessageContext` with `messageId` and, when cached, `message`. `tint` colors the author and text. `update(messageId)` redraws one. |
| `addMemberDecoration?({ render({ userId }) })` | all | After names in the member list and DM list. `update(userId)`. |
| `addMessageHeaderDecoration?({ render({ userId }) })` | all | Icons after the author's name in message headers (desktop Windows/Linux also draw `text`). |
| `addChannelDecoration?({ side?, render({ channelId }) })` | desktop (Windows) | Before or after a channel's name in the channel list. |
| `addServerTooltip?({ render({ guildId }) })` | desktop | A row at the bottom of a server's tooltip. |
| `addProfileSection({ title, render(ctx) })` | all | A section at the end of a profile's main tab. |
| `addProfileTab({ title, render(ctx) })` | all | A tab of its own on profiles, built from `ProfileBlock`s: `text`, `entry` (a post with avatar, badges, images, actions), `input`, `button`, `buttons`. |
| `addUserPanel(panel)` | desktop | A panel above the account row (cover image, title, progress bar, buttons). |
| `patchView?(name, { before?, after?, hidden? })` | desktop x86-64 | Draws above/below a view found by its Rust type name. |

### Menus, sheets, dialogs, notifications

| Member | Where | What it does |
| --- | --- | --- |
| `addMessageAction({ label, icon?, danger?, visible?(ctx), onPress(ctx), children? })` | all | A row in the message long-press menu, above Delete. `children` (a submenu) is desktop only for now. |
| `addMenuAction?({ target: "user" \| "channel" \| "guild", ... })` | desktop | A row in a person's, channel's or server's context menu. |
| `choose({ title?, message?, options? })` | all | Without `message`: a bottom sheet of options like Discord's. With `message`: a dialog with up to three buttons. Resolves to the index, or -1. |
| `showSheet({ title?, text, monospace?, highlight?, options? })` | all | A scrollable text or code sheet with action rows. |
| `toast(text)` | all | A short message (a top banner on iOS). |
| `notify({ title, body?, icon?, accent?, durationMs?, onPress?, image? })` | all | Discord's in-app notification banner. Returns a dismiss function. |
| `copy(text)` | all | Copies to the clipboard. |
| `openUrl?(url)` | desktop | Opens an `https`, `http` or `discord` link. Off-Discord links need `http`. |

### Pages

| Member | Where | What it does |
| --- | --- | --- |
| `openPage({ title, root })` | mobile | A full page built from `UiNode`s (Discord's groups, rows, buttons, inputs). `update(root)` redraws in place. |
| `openPage({ title, sections })` | all | An older page of `code`, `text` and `buttons` sections; the one desktop draws. |
| `render?(title, Component, props?)` | mobile | A page from function components and hooks, React-style, with `h`, `Fragment`, `components` (Valenced's Design names) and `useState`, `useReducer`, `useRef`, `useEffect`, `useMemo`, `useCallback`. |

All of it is in [Pages](pages.md).

### App tweaks

| Member | Where | What it does |
| --- | --- | --- |
| `hide(accessibilityId)` | all | Hides every view with that accessibility id (`"composer.gift"`). Desktop knows only a few ids. |
| `hideCount?("friendRequests" \| "messageRequests")` | desktop | Hides a pending count. |
| `disableCallIdle?("dmCall" \| "guildAfk")` | desktop | Turns off idle disconnects. |
| `disableHaptics?()` | mobile | Turns off haptic feedback. |
| `unlockAvatarViewer?()`, `unlockStreamQuality?()`, `collapseChannels?()`, `stayAfterForward?()` | desktop | Small behavior switches, each undone by its remover. |
| `addShortcut?({ key, ctrl?, shift?, alt?, run })` | desktop | A keyboard shortcut while Discord is focused. |
| `importFont?()`, `setDefaultFont?("discord" \| "system" \| "imported")` | mobile | Imports a TTF/OTF and puts it (or the system font) in place of gg sans. See [Themes](themes.md#fonts). |
| `restart?()` | Android | Relaunches Discord. |

### Raw view tree

Needs `hooks`. These reach Phoenix's views directly and break more easily across Discord updates; prefer everything above.

`onEvent(event, handler, { intercept? })`, `dispatch(node, event, payload?)`, `onNode(match, handler)`, `patchProps(match, patch, { target?, once?, timeoutMs? })`, `update(node, props)`, `find(match)`, `findDown(root, match, maxDepth?)`, `node(id)`, `root()`, `mount(parentId, node, { before? })`. A `match` is an accessibility id string, `{ exact }` or `{ prefix }`. Prop names come from [`crates/ui-mobile/src/props.in`](../../crates/ui-mobile/src/props.in) and [`docs/phoenix-356207.md`](../phoenix-356207.md).

`phoenix.bridge.invoke(moduleId, methodId, args?, body?)` calls a Phoenix host module directly (Android). Module and method numbers change between Discord builds.

## Themes and fonts

| Member | Needs | Where | What it does |
| --- | --- | --- | --- |
| `phoenix.themePacks.register({ colors?, iconPacks?, emojiPacks? })`, `clear()` | - | mobile | Color themes, icon packs and emoji packs for the Themes screen. See [Themes](themes.md). |
| `phoenix.themes?` | - | desktop | `.theme.css` themes: `supported`, `list`, `apply`, `setCss`, `reload`, `quickCss`, `clear`, `openThemesDir`. |
| `phoenix.fonts?` | - | desktop | Installed fonts in place of Discord's: `supported`, `list`, `set({ main?, mono? })`, `clear`. |
| `phoenix.spotify?` | - | desktop | `keepPlayingInVoice?()`, `keepActivityWhenIdle?()`. |

## Native code

Needs `native` (and the user's consent). Android and Desktop only; iOS can't load native code.

`phoenix.native.load(url, sha256)` downloads the library for this platform, checks its SHA-256 and runs its `sunbird_native_init`; it resolves to an id. `phoenix.native.call(id, name, arg?)` runs one of its exports and returns what it replied. The C ABI is described in the `.d.ts` and in `crates/runtime/src/native.rs`.

## Types you'll meet

`Phoenix.Message`, `GatewayMessage`, `User`, `CurrentUser`, `GuildMember`, `Channel`, `Role`, `Emoji`, `Sticker`, `Attachment`, `Embed`, `Component` (message components), `Poll`, and the gateway payloads in `GatewayPayloads`. They follow Discord's documented shapes (https://docs.discord.food/), with the quirks noted in the `.d.ts` comments.
