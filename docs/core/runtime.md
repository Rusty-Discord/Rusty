# Runtime

`crates/runtime` is the plugin runtime every platform shares. Platforms (`crates/runtime-mobile`, `crates/runtime-desktop`) implement the `Platform` trait (`platform.rs`) for what differs: HTTP, UI, files, notifications.

## Engines

- **Script plugins** run in **QuickJS** (`rquickjs` 0.14), one context per plugin (`src/js/`). There is no JS prelude: every `phoenix` member is a Rust function, typed in `phoenix.d.ts`. Timers are per plugin and cleared on unload. Mobile adds a small React-like layer (`runtime-mobile/src/js/react.js`) for `phoenix.ui.render`.
- **Component plugins** run in **wasmtime** with the Pulley interpreter (`src/wasm/`), against the `sunbird:plugin` WIT package. A component's imports are its grants.

## Loading a plugin

1. The bundle's `// @` lines are read without running it (`Header` in `lib.rs`): description, version, author, platform, `enabled`, `min-sunbird`. Components carry the same in a `sunbird:manifest` section.
2. `permissions.rs` parses `// @permissions` (`gateway` adds `rewrite`; `discord` adds `discord-read` and `discord-write`). The `phoenix` object is built with only what's granted; everything else is missing or throws naming the permission. `native` waits for the user's consent (`native.rs`).
3. The top level runs. Hooks, UI registrations, commands, interceptors and timers are recorded per plugin, so unload, reload and recovery drop them in one place.

## Permissions

| Permission | Grants |
| --- | --- |
| `gateway` (+ `rewrite`) | gateway handles, `on`/`hook`, `dispatch`/`enqueue`, `stores` |
| `discord-read`, `discord-write` (`discord`) | `phoenix.discord` reads; writes and interceptors |
| `http` | `fetch`, and images and links from any host (`permissions.rs` checks hosts in UI ops and rewrites) |
| `messages` | `phoenix.messages` |
| `hooks` | raw view tree, `bridge`, `gateway.onSend`, and the above |
| `native` | `phoenix.native`, after consent |

Session headers never reach plugins: `phoenix.discord` requests are sent by the platform with the app's session (`discord.rs`).

## Scanner

`scan.rs` reads a plugin's text (JS source, or the strings of a wasm component) before every install and update, and runs nothing.

- **Danger** (blocks): Discord webhook URLs, `getToken`, `webpackChunkdiscord_app`, `localStorage.token`, `"authorization"`, Discord's `Local Storage/leveldb`, `api.ipify.org`, and token-shaped strings.
- **Caution** (noted): `eval(`, `new Function(`, `atob(`, `String.fromCharCode(`, `/users/@me`, `pastebin.com`, and long runs of `\x` escapes.

Browse can let a blocked plugin through once (`allow_once`); links and files can't.

## Console

`console.rs` keeps the last log lines for **Settings > Rusty > Console**, scrubbing `secret` setting values. The Console prompt evaluates code with `Permissions::Console` (everything).

## Debug shell

`remote.rs` is an HTTP shell on `127.0.0.1:4242` (`/eval`, `/logs`, `PUT /plugins/<name>`, `/events`, `/http`). Desktop Phoenix starts it for development. On phones it is not offered: Rusty's page has no switch, and `runtime-mobile` turns off a switch an older build left on, at launch.

## Telemetry

`telemetry.rs` drops Discord's analytics uploads (`/science`, `/metrics`, `/track`) when **Block Telemetry** is on (the default; a `telemetry-allowed` file in Rusty's home turns it off).
