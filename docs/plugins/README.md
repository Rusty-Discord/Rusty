# Rusty plugin development

Rusty runs plugins inside Phoenix, Discord's native Rust client, on Android and iOS (and on Desktop Phoenix for Windows, Linux and macOS). There is no React Native, no Metro and no Discord JavaScript to patch: a plugin talks to the app only through the API Rusty gives it.

A plugin is one of two kinds:

| Kind | Language | Ships as | Reaches the app through |
| --- | --- | --- | --- |
| Script plugin | TypeScript (or JavaScript), bundled to one file | `<name>.js` | The `phoenix` global, typed in [`crates/runtime/phoenix.d.ts`](../../crates/runtime/phoenix.d.ts) |
| Component plugin | Rust, compiled to WebAssembly | `<name>.wasm` | The `sunbird:plugin` WIT interfaces in [`wit/`](../../wit) through `sunbird-sdk` |

Start with a script plugin unless you need Rust. Both install the same ways: from a repository on Browse, from a link, or from a file (`.js`, `.wasm`, or a `.zip` holding one, like Valenced's artifacts).

## Where to start

| You want to | Read |
| --- | --- |
| Write your first plugin in ten minutes | [Getting started](getting-started.md) (uses [rusty-plugin-template](https://github.com/Rusty-Discord/rusty-plugin-template)) |
| Know every manifest field and permission | [Manifest and permissions](manifest.md) |
| Look up a function | [API reference](api/README.md): one page per `phoenix.*` namespace, plus [WIT](api/wit.md); the one-page [API overview](api-overview.md) |
| Know when your code runs and what to clean up | [Lifecycle and cleanup](lifecycle.md) |
| Test and debug on a phone | [Testing and debugging](testing.md) |
| Use the template and its build | [The plugin template](template.md) |
| Share code between plugins | [Shared code](shared-code.md) |
| Add a settings page | [Settings, storage and cleanup](settings.md) |
| Draw a page of your own, React-style or as a tree | [Pages](pages.md) |
| Make color themes, icon packs, emoji packs or change fonts | [Themes, icons, emoji and fonts](themes.md) |
| Write the plugin in Rust | [Component plugins](component-plugins.md) |
| Publish it | [Publishing](publishing.md) (community pull requests, channels, versions, theme plugins) and the [index format](repositories.md) |
| Bring a Valenced plugin over | [Porting from Valenced](porting-with-ai.md) |
| Look up what a `@valenced/*` module, Design component, Flux event or store becomes | [Valenced migration reference](valenced-migration.md) (with three full worked ports) |
| Add themes without a plugin | [Theme sources](themes.md#theme-sources) |
| Have an AI model (any size) write a plugin | [Step by step for AI models](ai-step-by-step.md) |
| Know what Rusty blocks | [Safety](safety.md) |

## Links

- Rusty: https://github.com/Rusty-Discord/Rusty
- Plugin template: https://github.com/Rusty-Discord/rusty-plugin-template
- Community plugins (submit yours here): https://github.com/Rusty-Discord/rusty-community-plugins
- Community index for the app: `https://rusty-discord.github.io/rusty-community-plugins/index.json`, or `Rusty-Discord/rusty-community-plugins` in **Add repository**
- Discord API payload shapes: https://docs.discord.food/
- Phoenix's views, props, host modules and accessibility ids: [`docs/phoenix-356207.md`](../phoenix-356207.md)

## Rules every plugin follows

- No self-bots: a plugin never sends messages, reactions or requests the user didn't make. No automation of user actions, no scraping.
- No credentials: a plugin never reads, logs, stores or sends the user's token, password or session headers. Rusty keeps session headers out of plugins' reach, and its scanner blocks code that goes looking for them.
- Ask for the least: a script plugin lists only the `permissions` it uses, a component plugin only the `grants`. Anything left out is missing or refused.
- Clean up: every hook, button, decoration and subscription returns a remover or goes away with the plugin. Undo anything else in `phoenix.onUnload`.
- Readable source: no minified or obfuscated source in a repository, and no code downloaded and run at runtime.
- Never claim device testing you didn't do. A clean build proves nothing about the bridge: check Android and iOS separately.
