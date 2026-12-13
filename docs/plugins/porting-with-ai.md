# Porting from Valenced

This page is for a person or an AI assistant porting a Valenced plugin to Rusty. Follow it in order. Every `@valenced/*` module, Design component, Flux event and store, with before/after code and full worked ports, is in [Valenced migration reference](valenced-migration.md). For a smaller AI model, hand it [Step by step for AI models](ai-step-by-step.md) as well: it has the exact files to write.

## Why a port is needed

Valenced plugins run inside Discord's old React Native client: they render React components, find Metro modules and patch their functions. Rusty runs inside Phoenix, Discord's newer client written in Rust. Phoenix has no React, no Metro and no JavaScript of its own. A Valenced plugin's code can't run on Rusty unchanged; its behavior has to be rebuilt on Rusty's API (`crates/runtime/phoenix.d.ts`).

A port keeps what the plugin does and how it looks to the user. It never keeps how the Valenced code did it.

## Step 1: read the Valenced plugin

A Valenced plugin folder holds `manifest.json`, a JS entry (`js/index.ts`, else `src/index.*`), sometimes native Kotlin in `src/main/kotlin`, and `assets/`. From those:

1. List every user-visible feature: what triggers it, what the user sees, every setting and its default.
2. List every Discord interaction: Flux events it listens to, modules it patches, stores it reads, requests it sends.
3. Note platform branches (`Platform.OS`) and native parts (`dist.android`).

Write the list down. It's the port's acceptance checklist.

## Step 2: map each piece to Rusty

| Valenced | Rusty |
| --- | --- |
| `plugin({ start({ cleanup }) {...} })` | The top level of `src/index.ts`; cleanup in `phoenix.onUnload`, or nothing for hooks Rusty drops itself. |
| `manifest.json` (`id`, `name`, `author`, `version`, `dependencies`) | `manifest.ts` (`description`, `version`, `author`, `permissions`, `platform`). Keep the `author` string: both use the contributor format. |
| `jsonStorage` + `SettingsComponent` with `TableRowGroup`, `TableSwitchRow`, `TableRadioGroup`, `TextInput` | `phoenix.settings.define` with `heading` (one per `TableRowGroup`), `switch`, `select`, `text`, `number`, `button`, `notice`. |
| A screen of its own built from `Design` (`TableRowGroup`, `TableRow`, `TableSwitchRow`, `TableCheckboxRow`, `Button`) | `phoenix.ui.openPage({ root })` with `group`, `tableRow` and `button` nodes, redrawn with `update`. See [Pages](pages.md). |
| `ActionSheet` / `AlertModal` | `phoenix.ui.choose`: without `message` a sheet of options like Discord's, with it a dialog with up to three buttons. |
| `jsonStorage` used as plain storage | `phoenix.storage` |
| `onFluxEventDispatched('MESSAGE_CREATE', fn)` | `phoenix.on(phoenix.gateway.messageCreate, fn)` (needs `gateway`). |
| A `before` patch that changes or drops a Flux payload | `phoenix.hook(phoenix.gateway.<event>, { ... })` (needs `gateway`). |
| Patching the message send function | `phoenix.messages.onSend` (needs `messages`). |
| Adding a local/ephemeral message | `phoenix.messages.addLocal` / `updateLocal` / `deleteLocal`. |
| `Stores.UserStore`, `ChannelStore`, ... | `phoenix.stores` (read-only SQL over Phoenix's cache, needs `gateway`), or the data in gateway payloads. |
| REST calls through Discord's HTTP module | `phoenix.discord` (needs `discord`). Never build requests with the token: Rusty doesn't expose it, on purpose. |
| `fetch` to another service | `phoenix.fetch` (needs `http`). |
| Toast / Alert action creators | `phoenix.ui.toast(text)`. |
| Header or composer button (`afterJSX` on a header) | `phoenix.ui.addHeaderButton` / `addComposerButton`. |
| Text or an accessory under messages | `phoenix.ui.addMessageAccessory`. |
| Text after names in the member list | `phoenix.ui.addMemberDecoration`. |
| Slash command registration | `phoenix.commands.register`. |
| `setTimeout` / `setInterval` | The same globals: each plugin's timers are cleared when it stops, so no cleanup is needed. `await phoenix.sleep(ms)` also works, on every Rusty version. |
| Native Kotlin code | `phoenix.native` (Android and Desktop only, the user must accept it) or, better, no native code. |
| `@valenced/hidden`, raw module finders | No equivalent. Find the behavior in the gateway, messages, ui or discord API instead. |
| A screen built with React components and hooks | `phoenix.ui.render(title, Component)` with JSX (`jsxFactory: "phoenix.ui.h"`) and `phoenix.ui.components` (Valenced's Design names). See [Pages](pages.md#react-style-pages). |
| Long-press message action sheet rows | `phoenix.ui.addMessageAction`. |
| Patching profile components to add a section | `phoenix.ui.addProfileSection` or `addProfileTab`. |
| Badges or icons after a name in chat | `phoenix.ui.addMessageHeaderDecoration` (icons as PNG/WebP `uri` on phones). |
| Hiding a chat or header button | `phoenix.ui.hide(accessibilityId)`. Find the id in `accessibilityIds` of `docs/phoenix-356207.json`, or open the screen and run `phoenix.ui.find({ prefix: "" }).map((id) => phoenix.ui.node(id)?.accessibilityId).filter(Boolean)` in **Settings > Rusty > Console**. |
| In-app notification banner | `phoenix.ui.notify`. |
| Clipboard (`Clipboard.setString`) | `phoenix.ui.copy`. |
| Theme plugin: `api.themes` colors, icon packs, emoji packs | `phoenix.themePacks.register` (see [Themes](themes.md)). Font packs have no plugin API on phones: the user imports a font under Themes > Fonts. |
| A library plugin other plugins depend on (`dependencies`) | No cross-plugin API. Copy the helper code into each plugin. |

When a feature has no mapping, look in `phoenix.d.ts` and `wit/*.wit` first. If Rusty truly can't do it, leave it out and say so in the plugin's description and in your report. Never fake it.

## Step 3: write the port

- Start from [rusty-plugin-template](https://github.com/Rusty-Discord/rusty-plugin-template), or the closest existing plugin, and copy its shape.
- One `manifest.ts`, one `src/index.ts`. Split into more files only when one is past a few hundred lines.
- Ask only for the permissions the mapping table says you need.
- Keep the Valenced plugin's setting titles, descriptions and defaults, so users find the same options.
- Every button, accessory, decoration and command returns a remover; keep them only if the plugin must update or remove them itself.
- Read settings when needed. Handle storage values a previous version wrote.
- English for code, comments, settings and UI text.

## Step 4: forbidden, always

- No self-bots: never send messages, reactions, joins or any request the user didn't trigger.
- No token, password or session-header handling. No reading of Discord's storage to find them.
- No scraping, no mass requests, no evasion of rate limits, CAPTCHAs or detection.
- No obfuscated or minified source in the repository, and no downloading and running code at runtime (`eval`, `new Function`, fetched scripts).

Rusty's plugin scanner flags these patterns before install (see [Safety](safety.md)). A port that trips it is wrong.

## Step 5: check the port

1. Build and type-check it: `npm run build <name>` and `npm run check` in the template or the community repository (`node web/tools/bundle-plugins.ts --out dist <name>` in the Rusty repository).
2. Run CI for the branch (or the pull request) and fix every error.
3. Go through the acceptance checklist from step 1 and mark each item ported, changed (and why), or impossible (and why).
4. Report what was verified (build, CI) and what the user must still check on Android and on iOS. Never claim device testing you didn't do.

## Porting prompt

Give an assistant this, with the paths filled in:

> Port the Valenced plugin in `<valenced plugin folder>` to Rusty as a script plugin in `plugins/<kebab-name>/`. Follow `docs/plugins/porting-with-ai.md` and `docs/plugins/ai-step-by-step.md` step by step, and check every API you use in `types/phoenix.d.ts`: list every feature and setting first, map each with its table, ask only for the permissions you use, keep the settings' titles and defaults, and never add token handling or automation. Build it, run CI on a branch, and report the feature checklist with what still needs a device check on Android and iOS.
