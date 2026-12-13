# WIT interfaces (component plugins)

Component plugins (Rust compiled to WebAssembly) reach Rusty through the `sunbird:plugin@0.1.0` package in [`wit/`](../../../wit). The `#[sunbird_sdk::plugin]` macro generates the bindings; setup, the macro's fields and handlers are in [Component plugins](../component-plugins.md).

## Worlds and grants

Every component imports `base`. Each grant adds a world, so a component's imports are its grants:

| Grant (macro) | World | Imports | Script equivalent |
| --- | --- | --- | --- |
| (always) | `base` | `host`, `log`, `storage`, `settings`, `ui`, `design`, `tweaks`, `appearance`, `commands`, `regex`, `json` | no permission |
| `gateway` | `with-gateway` | `gateway`, `stores` | `gateway` |
| `rewrite` | `with-rewrite` | `gateway`, `stores`, `rewrite` | `gateway` with `hook` |
| `discord_read` | `with-discord-read` | `discord`, `entities` | `discord-read` |
| `discord_write` | `with-discord-write` | `discord`, `entities`, `discord-write` | `discord` |
| `http` | `with-http` | `http` | `http` |
| `messages` | `with-messages` | `messages` | `messages` |
| `native` | `with-native` | `native` | `native` |

## Interfaces

| Interface | Functions |
| --- | --- |
| `host` | `running-on`, `sunbird-version`, `current-user`, `now`, `local-offset`, `sleep`, `defer` |
| `log` | `write` |
| `storage` | `get`, `set`, `delete`, `keys` |
| `settings` | `define`, `define-groups`, `get` |
| `ui` | nodes (`update`, `insert`, `remove`, `set-input`, `set-code-highlight`, `invalidate`), `show`, `mount`, `open-page`, `decorate`, `add-message-action`, `add-menu-action`, `add-gif-action`, `add-completions`, `add-profile-tab`, `add-profile-section`, `choose`, `current-place`, `insert-composer`, `add-shortcut`, `add-double-tap`, `add-double-tap-with-modifier`, `add-user-panel`, `set-folder-icon`, `toast`, `notify`, `notify-picture`, `copy`, `open-url` |
| `design` | `group`, `row`, `button`, `set-group`, `set-row`, `set-button` |
| `tweaks` | `take`, `hide` |
| `appearance` | `themes`, `apply-theme`, `theme-css`, `open-themes-folder`, `fonts`, `set-fonts`, `import-font`, `set-face`, `restart` |
| `commands` | `register`, `declare` |
| `regex` | `replace`, `find` |
| `json` | `kind`, `get`, `fields`, `items`, `entries`, `boolean`, `number`, `integer`, `unsigned`, `text`, `to-text`, `to-pretty-text`, `set`, `remove`, `remove-deep` |
| `gateway` | payload accessors (`event`, `id`, `channel`, `guild`, `author`, `content`, `message`, `channels`, `json`), `subscribe` |
| `stores` | `sql` |
| `rewrite` | `intercept`, `set-content`, `set-raw-json`, `enqueue`, `enqueue-update` |
| `discord` | `get`, `observe` |
| `discord-write` | `send`, `command`, `authorize`, `intercept-requests`, `intercept-responses` |
| `entities` | accessors and setters for messages, users, channels, embeds, attachments, uploads and request bodies |
| `http` | `require-grant`, `fetch`, `open-url` |
| `messages` | `hook-send`, `hook-emoji-picks`, `hook-sticker-picks` |
| `native` | `load`, `call` |

## Exports (handlers)

`lifecycle` (`init`, `deferred`) and, optionally, `settings-handler`, `ui-handler`, `menu-handler`, `commands-handler`, `arguments-handler`, `gateway-handler`, `rewrite-handler`, `discord-handler`, `discord-write-handler`, `messages-handler`, `gif-handler`. The macro exports the ones whose `Plugin` methods you implement.

Each `.wit` file documents its functions and records; `plugins/example` in the Rusty repository uses most of them.

Pitfalls: components can't export APIs to other plugins; `open-url` (Rust) works on phones, unlike the script API's `openUrl`.
