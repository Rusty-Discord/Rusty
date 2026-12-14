# Plugins and repositories

## The Plugins page

**Settings > Rusty > Plugins** lists your installed plugins, with search and **Filter & Sort** (enabled, disabled, pending update, and more). Tap a plugin for its sheet: on/off, its settings, what it can reach (permissions), authors, **Repository**, **Installed version** and **Channel or version**, and Uninstall.

The first card is **Block Telemetry**, Rusty's built-in privacy switch (see below).

## Browse

**Browse** shows every plugin from your enabled repositories. Each has an **Install** button; tapping a plugin opens its sheet with its description, repository, id, format (JavaScript or WebAssembly), authors and permissions. Plugins that only run on Desktop Phoenix (about a third of Sunbird Plugins) aren't listed. Some Sunbird plugins hide parts of Discord by their ids (No Ads hides `dm.nitro`, `dm.shop`, `dm.quests`); they work only on Discord builds that have those ids. A plugin's authors' Discord profiles open in Discord.

## Reload Required

Some plugins, and some of their settings, apply only after Discord reloads. Turning one on or off, or changing such a setting and leaving its page, shows **Reload Required** with the plugins that wait for it: **Reload** reloads Discord in place, and **Not now** keeps a **Reload to apply changes** card at the top of the Plugins page until you reload.

## Repositories

A repository is a list of plugins served from a link. The gear on the Plugins page opens **Advanced**:

- **Repositories**: add one by its URL (an `index.json`) or a GitHub `owner/repo`; when a link can't be added, the reason shows under the button. Turn repositories on and off, move them up and down (the higher one wins when two serve the same plugin), remove them. Plugins you installed from a removed repository stay, without updates.
- Every install starts with **Rusty Community Plugins** and **Sunbird Plugins**. Both can be removed; a removed default doesn't come back. **Advanced > Restore default repository** adds Sunbird Plugins back; add the community repository back by its link, `https://rusty-discord.github.io/rusty-community-plugins`.
- Rusty reads Rusty's index format and Valenced's, so Valenced repositories can be added too. Their plugins only work if the repository serves a Rusty build (Valenced plugins are React Native code and don't run on Rusty as they are).

Other repositories you may want: the Rusty site repository, `https://plugins.dariussbezy.fun/rusty/index.json` (for example Advanced Message Logger).

## Channels and versions

On a plugin installed from a repository, **Channel or version** in its sheet offers:

- **Follow a channel** (`latest`, `beta`, ...): installs what the channel points to, and updates as the channel moves. `latest` is the default.
- **Stay on a version**: installs that version and keeps it; no updates until you pick a channel again.

## Install from a file or a link

In **Advanced > Install**:

- **From a link**: paste a direct link to a plugin (`https://.../plugin.js`), a GitHub file page or a gist.
- **Install from file**: a `.js`, a `.wasm`, or a `.zip` holding one (like Valenced's artifacts).

Plugins installed this way have no repository, so they don't update on their own: install the new file again.

## The plugin scanner

Every install and update is scanned first. Rusty reads the plugin's text and runs nothing.

- It **blocks** plugins that send data to Discord webhooks, reach for your token, read or set the `authorization` header, read Discord's stored login, look up your IP address, or carry something shaped like a token. From Browse you can still choose **Install anyway**; installs from a link or file just fail with the reason.
- It **notes**, in the install toast, plugins that run code built at runtime (`eval`), decode hidden text, read your own account, talk to a paste site, or look deliberately hidden.

The scanner catches the obvious, not everything. Install plugins from people you trust.

## Block Telemetry

On by default. It drops Discord's own analytics and client-metrics uploads (`/science`, `/metrics`, `/track`) before they leave, and nothing else. Turn it off on its card if you suspect it breaks something, and report it.

## Turning plugins on and off

The switch on each card turns a plugin on or off; most changes apply at once. **Settings > Rusty > Reload Plugins** restarts every plugin. If a plugin breaks the app, see [Recovery Mode](troubleshooting.md#recovery-mode).
