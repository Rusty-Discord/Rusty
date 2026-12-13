# API reference

The reference is split into one page per part of `phoenix`, each with every member, its permission, types, an example and pitfalls: start at **[api/README.md](api/README.md)**.

| Page | Covers |
| --- | --- |
| [Core](api/core.md) | `platform`, `log`, `onUnload` |
| [Timers](api/timers.md) | `sleep`, `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval` |
| [Settings](api/settings.md) | `settings.define` |
| [Storage](api/storage.md) | `storage` |
| [UI](api/ui.md) | `ui`: buttons, decorations, accessories, menus, sheets, toasts, notifications, pages, tweaks |
| [Commands](api/commands.md) | `commands` |
| [Gateway](api/gateway.md) | `gateway`, `on`, `hook`, `dispatch`, `enqueue` |
| [Stores](api/stores.md) | `stores.sql` and the cache's tables |
| [Discord](api/discord.md) | `discord`: requests, interceptors, `me`, `authorize` |
| [Messages](api/messages.md) | `messages` |
| [Fetch](api/fetch.md) | `fetch` |
| [Theme packs and desktop look](api/theme-packs.md) | `themePacks`, `themes`, `fonts`, `spotify` |
| [Bridge and raw view tree](api/bridge.md) | `bridge`, `ui.onEvent`, `onNode`, `patchProps`, `mount`, `find` |
| [Native](api/native.md) | `native` |
| [WIT](api/wit.md) | the component plugin interfaces |

Conventions (permissions, where a member works, removers, colors, icon names) are on [api/README.md](api/README.md#conventions).
