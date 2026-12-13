# API reference

One page per part of the `phoenix` global (script plugins) and one for the WIT interfaces (component plugins). The source of truth is [`crates/runtime/phoenix.d.ts`](../../../crates/runtime/phoenix.d.ts): when a page and the `.d.ts` disagree, the `.d.ts` wins.

| Page | Members | Permission |
| --- | --- | --- |
| [Core](core.md) | `platform`, `log`, `onUnload` | none |
| [Timers](timers.md) | `sleep`, `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval` | none |
| [Settings](settings.md) | `settings.define` | none |
| [Storage](storage.md) | `storage.get`, `set`, `delete`, `keys` | none |
| [UI](ui.md) | `ui.*`: buttons, decorations, accessories, menus, sheets, toasts, notifications, pages, tweaks | none (raw tree: `hooks`) |
| [Commands](commands.md) | `commands.register`, `list` | none |
| [Gateway](gateway.md) | `gateway`, `on`, `hook`, `dispatch`, `enqueue`, `gateway.onSend` | `gateway` |
| [Stores](stores.md) | `stores.sql` | `gateway` |
| [Discord](discord.md) | `discord.*`: requests, interceptors, `me`, `authorize`, `command` | `discord` |
| [Messages](messages.md) | `messages.*`: local messages, `onSend`, emoji and sticker picks | `messages` |
| [Fetch](fetch.md) | `fetch` | `http` |
| [Theme packs and desktop look](theme-packs.md) | `themePacks`, `themes`, `fonts`, `spotify` | none |
| [Bridge and raw view tree](bridge.md) | `bridge.invoke`, `ui.onEvent`, `onNode`, `patchProps`, `mount`, `find`, ... | `hooks` |
| [Native](native.md) | `native.load`, `call` | `native` |
| [WIT (component plugins)](wit.md) | every `sunbird:plugin` interface | grants |

## Conventions

- **Needs** is the [permission](../manifest.md#permissions) a member needs; without it the member is `undefined` or throws, naming the permission.
- **Where**: `all`, `mobile` (Android and iOS), `android`, `ios` or `desktop` (Desktop Phoenix). A member typed optional (`?`) can be missing on a build: call it with `?.`.
- A **remover** is the function a registration returns; calling it undoes the registration. Some have `update(id?)` to draw again. Everything a plugin registers goes away when it stops.
- **Colors** are 32-bit ARGB numbers: `0xff5865f2` is opaque blurple.
- **Icons** (`Phoenix.Icon`) are `res://` drawables like `res://ic_mana_bell`. Known to exist (Rusty uses them): `ic_mana_bell`, `chat`, `checkmark_large`, `circle_check`, `circle_information`, `circle_x`, `copy`, `download`, `flag`, `globe_earth`, `hammer`, `heart`, `home`, `id`, `link`, `lock`, `more_vertical`, `paint_palette`, `paper`, `play`, `plus_large`, `puzzle_piece`, `refresh`, `send_message`, `settings`, `shield`, `tag`, `trash`, `user`, `wrench` (each `ic_mana_<name>`). `manaIcons` in [`docs/phoenix-356207.json`](../../phoenix-356207.json) lists more. `phoenix.ui.icon("CopyIcon")` converts a Discord or Valenced icon name.
- **Threads**: callbacks run off Discord's UI thread, so what they draw lands a moment later. Keep callbacks short: `render` functions run for every message or user they decorate.
