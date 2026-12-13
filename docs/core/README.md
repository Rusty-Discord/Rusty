# Core development

How Rusty itself works, for people changing the loader, the runtime, the patcher or the settings UI. Plugin authors don't need any of this: see the [plugin docs](../plugins/README.md). [AGENTS.md](../../AGENTS.md) holds the full map of crates, build commands, host facts and code style; these pages explain the pieces in order.

## Architecture

```text
            Android                                   iOS
 Rusty Manager / patcher                      assemble-ipa.py + patcher (ios.rs)
   merges Discord's splits,                     adds libphoenix.dylib to the IPA,
   renames DT_NEEDED liblog.so -> libplm.so      opens the access gate and the
   opens the access gate, forces Phoenix         Phoenix switch, Rusty's icon
             |                                            |
             v                                            v
   libplm.so = crates/loader  (constructor runs inside Discord's process)
             |
             v
   crates/runtime-mobile  ── bridge/ (JNI or iOS vtable swaps on every guest/host frame)
             |              ── settings/ (Rusty's pages, built as UI ops)
             |              ── theming.rs, capture.rs, gate.rs, staff.rs, manager.rs, ...
             v
   crates/runtime  ── QuickJS engine (script plugins) + wasmtime (component plugins)
                    ── permissions, scanner, repos, updates, recovery, console
             |
             v
   Phoenix (Discord's Rust client): gateway registry, UI-op batches, host modules
```

- **Phoenix** is Discord's client written in Rust. Its guest library (`libapp.so` on Android, the `PhoenixFatClient` framework on iOS) runs Discord's logic and sends **UI-op batches** to a thin native host (Java on Android, Swift on iOS) that draws them. Host calls (HTTP, files, clipboard) go the other way as **frames**.
- **Rusty's loader** is injected into that process. It starts the **mobile runtime**, which sits on the bridge between guest and host: it sees every frame and batch, and can pass, drop or replace them.
- **The runtime** runs plugins and exposes the `phoenix` API, built on gateway hooks (swapping handler pointers in Phoenix's event registry), bridge sinks (UI ops, host calls) and inline hooks (ShadowHook through `crates/hook`).
- **Rusty's settings** are drawn by Rusty itself as UI ops, using Discord's own components and layouts.

## Pages

| Page | What |
| --- | --- |
| [Loader](loader.md) | How Rusty gets into Discord on Android and iOS. |
| [Patcher](patcher.md) | APK merge and patches, icons, the iOS framework and jsbundle patches, signing. |
| [Runtime](runtime.md) | QuickJS and wasmtime, permissions, the scanner, the console. |
| [Mobile UI ops and capture](ui-ops.md) | How Rusty reads and writes Phoenix's UI, and the capture tool. |
| [Repositories and updates](repositories-updates.md) | Plugin repositories, channels, plugin and Rusty updates. |
| [Theming](theming.md) | Colors, icons, emoji, fonts, theme plugins. |
| [Recovery](recovery.md) | Recovery Mode and what survives a broken plugin. |
| [Build, CI and releases](build-release.md) | Building, `main` as stable and `beta` as prerelease, the manager's pins. |
| [Contributing](contributing.md) | Sending changes. |
| [License](license.md) | EUPL-1.2 and Sunbird attribution. |
| [Code of conduct](code-of-conduct.md) | |

## Crates at a glance

| Crate | Role |
| --- | --- |
| `crates/loader` | `libphoenix.so` / `.dylib`, the injected library; its constructor starts the runtime. |
| `crates/runtime` | Plugin runtime shared by every platform: QuickJS, wasm, `phoenix` API, permissions, scanner, repos, updates. |
| `crates/runtime-mobile` | Android and iOS: bridge sinks, settings pages, theming, patches (UI targets, commands, emoji picker), capture. |
| `crates/ui-mobile` | Typed codec for UI-op batches, Phoenix's prop table, captured layouts, springs, a mirrored view tree. |
| `crates/wire` | Tagged values and bridge frames. |
| `crates/hook` | Image scanning and inline hooks (ShadowHook). |
| `crates/sigs`, `crates/sigscan` | Locators for addresses in Discord's binaries, and a CLI to dump and check them. |
| `crates/patcher` | APK and IPA patching and signing (CLI, and wasm for the site). |
| `crates/sdk`, `crates/sdk-macros`, `crates/plugin-pack`, `wit/` | Component plugin SDK and packer. |
| `crates/runtime-desktop`, `ui-desktop`, `inject` | Desktop Phoenix (inherited from Sunbird; Rusty doesn't ship desktop builds). |
