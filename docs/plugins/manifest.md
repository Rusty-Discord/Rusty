# Manifest and permissions

## The manifest

A script plugin's `manifest.ts` exports a `Phoenix.Manifest` as its default export. The bundler (the template's `build.mjs`, or `web/tools/bundle-plugins.ts` in the Rusty repository) writes it as `// @` comment lines at the top of the bundle:

```ts
// manifest.ts
export default {
  description: "Shows people's usernames next to their nicknames",
  version: "1.2.0",
  author: "You <123456789012345678> (https://github.com/you \"GitHub\")",
  platform: "mobile",
  permissions: ["gateway"],
} satisfies Phoenix.Manifest;
```

```js
// dist/show-names.js, as built
// @description Shows people's usernames next to their nicknames
// @version 1.2.0
// @author You <123456789012345678> (https://github.com/you "GitHub")
// @platform mobile
// @permissions gateway
(() => {
  ...
})();
```

Rusty reads only these lines (up to the first line of code), so a plugin written by hand without a bundler just starts with them.

| Field | `// @` line | Required | Meaning |
| --- | --- | --- | --- |
| `description` | `@description` | yes | One sentence, shown on Browse and the plugin's sheet. |
| `version` | `@version` | yes | Shown on Browse. Use `MAJOR.MINOR.PATCH` and raise it on every release: updates compare the served file with the installed one, and repositories reject a lower version. |
| `author` | `@author` | yes | In Valenced's contributor format: `Name <DISCORD_ID> (https://link "Label")`, see [Authors](repositories.md#authors). Several people: `"A <1>, B <2>"` in the community repository's `contributors`, or one string here. |
| `permissions` | `@permissions` (space separated) | when used | What the `phoenix` object reaches, see below. |
| `platform` | `@platform` (comma separated) | no | Where it runs: `mobile`, `desktop`, `android`, `ios`, `windows`, `linux`, `macos`, or with a CPU like `android-arm64`. Omit to run everywhere. On other platforms it shows as unsupported. |
| `enabled: false` | `@enabled false` | no | Installs turned off until the user turns it on. |
| `warning` | `@warning` | no | Shown before the user installs it (on Browse and the site). |
| `minSunbird` | `@min-sunbird` | no | The oldest Rusty loader it runs on, in the loader's dotted form (like `2026.12.08`). Older loaders refuse it, and updates needing a newer loader wait. |
| `unlisted: true` | `@unlisted` | no | Rusty repository only: ships in dev builds, never on the site. |
| `type: "theme"` | `@type theme` | no | A theme plugin: listed only under **Themes > Manage theme plugins**, never on Plugins or Browse. See [Themes](themes.md#marking-a-theme-plugin). |
| `contains` | `@contains` (comma separated) | no | What it brings: `colors`, `icons`, `fonts`, `emojis` (any of them make it a theme plugin, and its card says **Contains: ...**), and `plugin` to keep a theme plugin on the Plugins page too. Only theme plugins bring emojis: with `plugin`, `emojis` is dropped (the community build refuses both). |
| `restart: true` | `@restart` | no | Its switch and settings apply only after Discord reloads: turning it on or off shows **Reload Required**, and **Not now** leaves a **Reload to apply changes** card on the Plugins page. A single setting can say the same with `restart: true` in `phoenix.settings.define`; leaving the plugin's page after changing it shows Reload Required. |

## Permissions

A plugin's `phoenix` object holds only what its permissions grant. A member it may not use is `undefined`, or throws with the permission it needs (`GET /users/@me: add discord-read to the plugin's // @permissions line`).

| Permission | Grants | Typical use |
| --- | --- | --- |
| (none) | `log`, `storage`, `settings`, `themePacks`, `commands`, `onUnload`, `sleep`, `platform`, most of `ui` (buttons, accessories, decorations, menus, pages, toasts, notify) | Settings-only tweaks, theme plugins, slash commands that reply locally. |
| `gateway` | `phoenix.gateway` hook points, `on`, `hook` (change or drop events), `dispatch`, `enqueue`, `stores` (SQL over the cache) | Reacting to messages, deletes, edits; reading guilds, channels, users. |
| `discord` | `phoenix.discord`: requests with the app's own session, `onRequest`/`onResponse` interceptors, `me`, `authorize`, `command` | Reading profiles, sending a request the user asked for, rewriting the app's own requests. |
| `http` | `phoenix.fetch` to any host, and images or links from any host in what Rusty draws | Third-party APIs (translation, badges). |
| `messages` | `phoenix.messages`: local messages, `onSend`, emoji and sticker pick handlers | Text replacement before send, local bot-like replies. |
| `hooks` | `phoenix.bridge`, the raw view tree (`ui.onEvent`, `onNode`, `patchProps`, `mount`, `find`, ...), `gateway.onSend`, and everything above | Low-level UI patches. Ask for it only when nothing higher works. |
| `native` | `phoenix.native`, the plugin's own native library. Not implied by `hooks`: the user accepts a warning first, and until then `native` is missing. Android and Desktop only. | Native code nothing else can do. |

The runtime also takes three finer permissions: `rewrite` (changing or dropping gateway events, which `gateway` already includes), `discord-read` (`GET` requests only) and `discord-write` (other methods and interceptors); `discord` is both. `Phoenix.Permission` in `phoenix.d.ts` lists only the six above, so in a TypeScript manifest write `"discord"`, or cast (`"discord-read" as Phoenix.Permission`) to ask for reads only.

## What happens on install

1. Rusty's [scanner](safety.md) reads the file. A blocking finding stops the install (from Browse the user may still choose **Install anyway**).
2. Rusty reads the `// @` lines. A plugin for another platform installs as unsupported.
3. A plugin asking for `native` shows a warning the user has to accept before `phoenix.native` exists.
4. The plugin starts (unless `enabled: false`), and its top level runs.
