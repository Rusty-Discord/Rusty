# Repositories and updates

## Plugin repositories (`crates/runtime/src/repos.rs`)

- `repos.json` in Rusty's home lists repository URLs; a missing file starts with `DEFAULTS`: Rusty Community Plugins (`rusty-discord.github.io/rusty-community-plugins/index.json` on GitHub Pages; installs that started with the older `raw.githubusercontent.com/.../main/index.json` keep it, since it serves the same index) and Sunbird Plugins (`assets.sunbird.tools/plugins/index.json`). `repos-offered.json` remembers defaults already added once, so a removed one stays removed.
- `index_url` accepts an `https://` index, `owner/repo` or `https://github.com/owner/repo` (both mean `releases/latest/download/external.json`), and a site folder (`/index.json` is tried).
- `parse_index` reads an array of entries, an object `{ name, description, plugins, themes }`, or Valenced's `{ format: 1, plugins: { id: ... } }`. Entries may carry `versions`, `channels`, `type`/`tags`, `author`, `contributors`, `sha256`. Indexes over 1 MiB are refused.
- `plugin-sources.json` records which repository each plugin came from: it updates only from there. `plugin-refs.json` holds each plugin's channel or pinned version; `held-plugins.json` the plugins kept at their version; `repos-disabled.json` the repositories turned off; `repo-names.json` the names indexes gave.

## Plugin updates (`crates/runtime/src/update.rs`)

At start, Rusty fetches the repositories and compares each installed plugin's file with what its channel points to. With **Update plugins automatically**, it downloads, checks the SHA-256 and the scanner, and reloads the plugin; otherwise it announces the update (a banner and **View updates**).

## Rusty updates

- `ASSETS` is `https://github.com/Rusty-Discord/Rusty/releases/latest/download/`: the latest stable release is Rusty's update site. Its `version.json` names the loader version.
- When a newer loader is out, the platform's notice decides where it comes from: on Android a banner opens **Rusty Manager** (`runtime-mobile/src/manager.rs`; the manager's release page when it isn't installed); on iOS it opens the IPA channel (`IPA_CHANNEL` in `runtime-mobile/src/lib.rs`).
- Rusty Manager (separate repository) checks the releases in the background (hourly by default), downloads the pinned Discord splits from `discord.json`, patches them with the new loader, and hands the APK to Android's installer. With **Beta builds** on it also reads prereleases.
- `DISCORD_BUILDS` (`releases/latest/download/discord.json`) is the pinned Discord: `android` names the `versionCode`, the split URLs and their SHA-256s.

See [Build, CI and releases](build-release.md) for how releases are made.
