# UI: `phoenix.ui`

No permission needed, except the raw view tree ([Bridge and raw view tree](bridge.md), `hooks`). Everything a plugin adds goes away when it stops.

## Shared types

```ts
type Rendered = string | { text?: string; color?: number; tint?: number; icons?: RenderedIcon[] } | null | undefined | false;
type RenderedIcon = { color?: number; uri?: string; radius?: number } & ({ svg: string } | { frames: string[]; frameMs?: number });
interface Remover { (): void; update?(id?: string): void }
interface ButtonRemover { (): void; update(patch: { icon?: Icon; label?: string; tint?: number | null }): void }
interface UiContext { channelId: string | null; currentUserId: string | null; reply(text: string): string }
interface MessageContext extends UiContext { messageId: string; message?: Phoenix.Message }
```

- `Rendered`: plain text, colored text, `tint` (under a message, also colors its author and text), or `icons`. Return `null`/`false` to draw nothing.
- Icons on phones: Android and iOS draw no SVG; they show the `uri` image (PNG, WebP or a `data:` URI). Give both `svg` and `uri` when a plugin runs everywhere.

## Buttons

| Member | Where | Notes |
| --- | --- | --- |
| `addHeaderButton({ icon, label, tint?, priority?, onPress(ctx) })` | all | Chat header, left of search. Desktop: channel toolbar, `label` as tooltip, `tint` ignored. |
| `addComposerButton(options)` | all | Message box, left of the emoji button. Desktop draws it only with SVG source as `icon`. |
| `addAccountButton(options)` | desktop | Account row, left of Mute. Does nothing on phones. |
| `addServerListButton?({ label, onPress })` | desktop | Under Home in the server list. |

```ts
const button = phoenix.ui.addComposerButton({
  icon: "res://ic_mana_chat",
  label: "Quiet",
  onPress: (ctx) => {
    quiet = !quiet;
    button.update({ tint: quiet ? 0xffed4245 : null });
    phoenix.ui.toast(`Quiet in ${ctx.channelId}: ${quiet}`);
  },
});
```

## Text and icons next to Discord's

| Member | Where | Runs | Redraw |
| --- | --- | --- | --- |
| `addMessageAccessory({ placement?: "content" \| "header", priority?, render(ctx: MessageContext) })` | all | once per message and place (may be async) | `update(messageId)` or `update()` |
| `addMessageHeaderDecoration?({ priority?, render({ userId }) })` | all | once per author | `update(userId)` |
| `addMemberDecoration?({ priority?, render({ userId }) })` | all | once per user (member list, DM list) | `update(userId)` |
| `addChannelDecoration?({ priority?, side?, render({ channelId }) })` | desktop (Windows) | once per channel | `update(channelId)` |
| `addServerTooltip?({ priority?, render({ guildId }) })` | desktop | once per server | `update(guildId)` |
| `addProfileSection({ title, priority?, render(ctx) })` | all | when a profile opens | `update()` |
| `addProfileTab({ title, priority?, render(ctx): ProfileBlock[] })` | all | when a profile opens | `update(userId)` |
| `addUserPanel(panel)` | desktop | | `handle.update(panel \| null)` |
| `patchView?(name, { before?, after?, hidden? })` | desktop x86-64 | | `handle.update(patch)` |

Header decorations draw only `icons` (desktop Windows and Linux also draw `text`). Member decorations draw `icons` in place of `text` where they can.

```ts
phoenix.ui.addMessageAccessory({
  render: (ctx) => {
    const edited = ctx.message?.edited_timestamp;
    return edited ? { text: `edited ${new Date(edited).toLocaleTimeString()}`, color: 0xff949ba4 } : null;
  },
});

const badges = phoenix.ui.addMessageHeaderDecoration?.({
  render: ({ userId }) => (supporters.has(userId) ? { icons: [{ uri: "https://example.com/badge.png" }] } : null),
});
// later, when the list changes:
badges?.update?.();
```

Profile tabs are built from blocks: `{ type: "text", text, title?, color? }`, `{ type: "entry", avatar?, title, subtitle?, text, badges?, images?, actions?, side?, onLongPress? }`, `{ type: "input", placeholder?, onSubmit(text), sendButton? }`, `{ type: "button", label, danger?, onPress }`, `{ type: "buttons", buttons }`.

## Menus, sheets, dialogs

| Member | Where | Returns |
| --- | --- | --- |
| `addMessageAction({ label, icon?, danger?, priority?, visible?(ctx), onPress?(ctx), children? })` | all (submenus desktop) | remover. A row in the message long-press menu, above Delete. |
| `addMenuAction?({ target: "user" \| "channel" \| "guild", label, ..., visible?, onPress?, children?, relabel? })` | desktop | remover. Context menu rows. |
| `choose({ title?, message?, options? })` | all | `Promise<number>`: the index picked, or `-1`. Without `message`: a bottom sheet like Discord's; with it: a dialog with up to three buttons (`options[0]` is the main one). |
| `showSheet({ title?, text, monospace?, highlight?, options? })` | all | `Promise<number>`. A scrollable text or code sheet with action rows. |
| `toast(text)` | all | Short message (a top banner on iOS). |
| `notify({ title, body?, icon?, accent?, durationMs?, onPress?, image?, imageShape? })` | all | dismiss function. Discord's in-app banner. `image` desktop only. |
| `copy(text)` | all | Clipboard write. |
| `openUrl?(url)` | desktop | Opens `https`/`http`/`discord` links. Off-Discord links need `http`. |

```ts
phoenix.ui.addMessageAction({
  label: "Translate",
  icon: "res://ic_mana_globe_earth",
  visible: (ctx) => !!ctx.message?.content,
  onPress: async (ctx) => {
    const picked = await phoenix.ui.choose({ title: "Translate to", options: ["English", "Romanian"] });
    if (picked >= 0) phoenix.ui.toast(`Translating to ${["en", "ro"][picked]}`);
  },
});
```

An option's `icon` may be a message-menu accessibility id to borrow its icon: `"message.actions.delete"`.

## Pages

| Member | Where |
| --- | --- |
| `openPage({ title, root: UiNode })` returns `{ update(root), close() }` | mobile |
| `openPage({ title, sections: PageSection[] })` returns `{ close() }` | all (the one desktop draws) |
| `render?(title, Component, props?)` returns `{ update(), close() }`, with `h`, `Fragment`, `components`, `icon`, `useState`, `useReducer`, `useRef`, `useEffect`, `useMemo`, `useCallback` | mobile |

Node types, components and full examples: [Pages](../pages.md); Valenced's Design props: [Valenced migration](../valenced-migration.md#design-components).

## App tweaks

| Member | Where | What |
| --- | --- | --- |
| `hide(accessibilityId)` | all (desktop knows a few ids) | Hides every view with that id, like `"composer.gift"`. Returns a remover. |
| `hideCount?("friendRequests" \| "messageRequests")` | desktop | |
| `disableCallIdle?("dmCall" \| "guildAfk")` | desktop | |
| `disableHaptics?()` | mobile | |
| `unlockStreamQuality?()`, `unlockAvatarViewer?()`, `collapseChannels?()`, `stayAfterForward?()` | desktop | |
| `addShortcut?({ key, ctrl?, shift?, alt?, run })` | desktop | |
| `importFont?()`, `setDefaultFont?("discord" \| "system" \| "imported")` | mobile | See [Themes](../themes.md#fonts). |
| `restart?()` | Android | Relaunches Discord; throws if it couldn't. |

Find accessibility ids in `accessibilityIds` of [`docs/phoenix-356207.json`](../../phoenix-356207.json), or with `phoenix.ui.find({ prefix: "" })` in the Console prompt.

## Pitfalls

- `render` callbacks run for every message or user on screen: no network calls inside without a cache. Fetch once, store the result, then `update(id)`.
- Results are kept until `update`: a decoration that depends on a setting must call `update()` in that setting's `onChange`.
- Phones draw no SVG: an icon without `uri` is invisible there.
- Optional members (`addMemberDecoration?`) may be missing on older Rusty builds: use `?.`.
- Desktop-only members do nothing on phones; don't build a phone feature on them.
