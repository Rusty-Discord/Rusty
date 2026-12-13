# Component plugins (Rust and WebAssembly)

A component plugin is Rust compiled to a WebAssembly component. It reaches the app through the `sunbird:plugin` WIT package in [`wit/`](../../wit) instead of the `phoenix` global. Most of Rusty's own plugins are components: they are smaller, faster to start and typed end to end. Pick one when you know Rust; otherwise a [script plugin](getting-started.md) does the same things with less setup.

## Setup

Component plugins build inside the Rusty repository, whose `plugins/` folder is a Cargo workspace with `sunbird-sdk`:

```sh
git clone https://github.com/Rusty-Discord/Rusty
cd Rusty
rustup target add wasm32-unknown-unknown       # plugins/rust-toolchain.toml pins the toolchain
```

`binaryen` (`wasm-opt`) shrinks the module; with Nix, `nix develop` provides everything.

## A first component

`plugins/hello-component/Cargo.toml`, and the crate's name added to `members` in `plugins/Cargo.toml`:

```toml
[package]
name              = "hello-component"
version           = "0.1.0"
edition.workspace = true
publish.workspace = true

[lib]
crate-type = [ "cdylib" ]

[dependencies]
sunbird-sdk = { workspace = true }
```

`plugins/hello-component/src/lib.rs`:

```rust
use sunbird::plugin::{
   gateway::{Filter, Payload, subscribe},
   log::{self, Level},
};
use sunbird_sdk::Event;

struct HelloComponent;

#[sunbird_sdk::plugin(
   grants: [gateway],
   description: "Says hello when Discord connects",
   version: "0.1.0",
   author: "You <123456789012345678>",
)]
impl Plugin for HelloComponent {
   async fn init() -> Result<(), String> {
      let all = Filter { channel: None, guild: None, author: None };
      subscribe(0, Event::Ready.name(), all)?;
      Ok(())
   }

   async fn gateway_event(_tag: u32, payload: &Payload) {
      if payload.event() == Event::Ready.name() {
         log::write(Level::Info, "hello from Rusty");
      }
   }
}
```

Build it with the repository's bundler, which runs `crates/plugin-pack`: it compiles for `wasm32-unknown-unknown`, shrinks the module with `wasm-opt`, wraps it as a component and writes the manifest into a `sunbird:manifest` custom section:

```sh
node web/tools/bundle-plugins.ts --out dist hello-component
```

`dist/hello-component.wasm` installs like a script plugin (file, link or repository). On Windows, `.\scripts\dev.ps1 -HotReload hello-component` builds and reloads it over adb.

## The macro

`#[sunbird_sdk::plugin(...)]` on `impl Plugin for X` generates the world, the bindings, the manifest section and the `Plugin` trait.

| Field | Meaning |
| --- | --- |
| `grants: [..]` | `gateway`, `rewrite`, `discord_read`, `discord_write`, `http`, `messages`, `native`. Each adds its `with-*` world, so the component imports only what it may use. |
| `description`, `version`, `author` | Like the script manifest's (required). |
| `platform` | Like the script manifest's. |
| `enabled`, `warning`, `min_sunbird`, `unlisted` | Like the script manifest's. |
| `tags: Type` | An enum deriving `sunbird_sdk::Tag`, so handlers receive your tag type instead of `u32`. |
| `settings: Type` | A struct deriving `sunbird_sdk::Settings`, which defines the settings page. |

Settings come from a struct:

```rust
#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(key = "shout", title = "Shout", description = "Upper-case incoming messages", default = true)]
   shout: bool,
   #[setting(key = "prefix", title = "Prefix", default = "", group = "Appearance", note = "How it looks.")]
   prefix: String,
}
```

`#[setting(..)]` takes `key`, `title`, `description`, `default`, `multiline`, `secret`, `group` and `note` (start a titled group), and `tweak` or `hide` (a switch that holds a built-in tweak or hides a view while on).

## Handlers

Implement the `Plugin` methods you need; the macro exports a WIT handler for each one implemented:

| Method | Export | Runs when |
| --- | --- | --- |
| `init()` | `lifecycle.init` | The plugin starts. |
| `deferred(tag, id)` | `lifecycle.deferred` | A `host::defer` you asked for comes due. |
| `setting_changed`, `setting_pressed` | `settings-handler` | A setting changes, a button setting is pressed. |
| `ui_event`, `render`, `action_visible`, `message_action`, `double_tapped` | `ui-handler` | Your views get events, decorations draw, message actions show or are pressed. |
| `menu_action_visible`, `menu_children`, `menu_action` | `menu-handler` | Context menu rows (desktop). |
| `command`, `command_with` | `commands-handler`, `arguments-handler` | A slash command runs. |
| `gateway_event` | `gateway-handler` | A subscribed gateway event arrived. |
| `rewrite` | `rewrite-handler` | An intercepted event can be changed or dropped. |
| `discord_response` | `discord-handler` | An observed API response. |
| `discord_request`, `discord_rewrite_response` | `discord-write-handler` | An intercepted API request or response. |
| `send`, `emoji_picked`, `sticker_picked` | `messages-handler` | Message box sends, picker presses. |
| `gif_action` | `gif-handler` | A GIF action row is pressed. |

## Interfaces

Every component imports the `base` world. A grant adds more.

| Interface | World | What it has |
| --- | --- | --- |
| `host` | base | `running-on`, `sunbird-version`, `current-user`, `now`, `local-offset`, `sleep`, `defer` |
| `log` | base | `write(level, text)` to the console |
| `storage` | base | `get`, `set`, `delete`, `keys` |
| `settings` | base | `define`, `define-groups`, `get` |
| `ui` | base | Nodes (`create`, `insert`, `update`, `remove`), `mount`, `open-page`, `decorate`, `add-message-action`, `add-menu-action`, `add-gif-action`, `add-completions`, `add-profile-tab`, `add-profile-section`, `choose`, `insert-composer`, `add-shortcut`, `add-double-tap`, `add-user-panel`, `set-folder-icon`, `toast`, `notify`, `copy`, `open-url` |
| `design` | base | Discord's settings components: `group`, `row`, `button`, `set-group`, `set-row`, `set-button` (see [Pages](pages.md#component-plugins)) |
| `tweaks` | base | `take(tweak)` built-in behavior switches, `hide(accessibility-id)` |
| `appearance` | base | Desktop themes and fonts, mobile font import and face, `restart` |
| `commands` | base | `register`, `declare` (with typed parameters) |
| `regex` | base | `find`, `replace`, run by the host |
| `json` | base | Read and edit JSON values without a JSON crate |
| `gateway`, `stores` | `with-gateway` | `subscribe(tag, event, filter)`, payload accessors, `stores.sql` |
| `rewrite` | `with-rewrite` | `intercept`, `set-content`, `set-raw-json`, `enqueue`, `enqueue-update` |
| `discord`, `entities` | `with-discord-read` | `get`, `observe`; message, user and attachment accessors |
| `discord-write` | `with-discord-write` | `send`, `command`, `authorize`, `intercept-requests`, `intercept-responses` |
| `http` | `with-http` | `fetch`, `open-url` |
| `messages` | `with-messages` | `hook-send`, `hook-emoji-picks`, `hook-sticker-picks` |
| `native` | `with-native` | `load`, `call` |

The `.wit` files document every function and record. `plugins/example` uses most of them; `plugins/call-timer`, `plugins/clear-urls` and `plugins/translate` are small complete plugins to copy from.

## Publishing a component

A `.wasm` goes in a repository index like a `.js` (`"format": "wasm"`, or a `url` ending in `.wasm`), see [Repositories](repositories.md). The community repository builds script plugins from source; for a component, open a pull request on the Rusty repository, or serve it from your own repository's release.
