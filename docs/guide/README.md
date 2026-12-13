# Rusty user guide

Rusty is a Discord client mod for **Android and iOS**. It runs inside **Phoenix**, Discord's newer native client written in Rust, not inside the old React Native app, and adds plugins, color themes, fonts, icon packs and emoji packs to it.

- Its settings are inside Discord: **Settings > Rusty**. They are drawn with Discord's own components and laid out like Valenced's: a Plugins page, a plugin browser, repositories and a Themes page.
- Rusty is a fork of [Sunbird](https://github.com/sunbird-tools/sunbird). The loader, the patcher and the plugin runtime come from Sunbird; Rusty adds Valenced-style settings, plugin repositories with channels and versions, a plugin scanner, theme plugins and sources, iOS fonts, Block Telemetry and its own builds.
- It is free, licensed under the EUPL-1.2, and not affiliated with Discord.
- Desktop Phoenix (Windows, macOS, Linux) is not supported by Rusty's builds. Some plugins only do something there; they are marked **Desktop**.

## Pages

| Page | What's in it |
| --- | --- |
| [Features](features.md) | What Rusty adds, at a glance. |
| [Install on Android](install-android.md) | Rusty Manager: install, package name, app name, beta builds, choosing a version. |
| [Install on iOS](install-ios.md) | The IPA and sideloading (AltStore, SideStore, Sideloadly, KravaSigner). |
| [Plugins and repositories](addons.md) | Browse, repositories, channels and versions, installing from a file or link, the scanner, Block Telemetry. |
| [Updating plugins](updating-plugins.md) | Automatic updates, holding a version, following a channel. |
| [Themes](themes.md) | Colors, fonts, icons, emoji packs, theme sources, theme plugins, Reset. |
| [Updating Rusty](updating.md) | How new Rusty versions reach Android and iOS, and why Discord is pinned. |
| [Safety, Terms of Service and privacy](safety.md) | The risks, what Rusty sends, what plugins can reach. |
| [Common issues and recovery](troubleshooting.md) | Recovery Mode, install errors, the iOS "Get Nitro" screen, and more. |
| [Support](support.md) | Where to ask, and what to put in a bug report. |

## Official links

Only these are official. Anything else (other APKs or IPAs, "Rusty Pro", paid versions) is not.

- Organization: https://github.com/Rusty-Discord
- Rusty source and releases: https://github.com/Rusty-Discord/Rusty/releases/latest
- Rusty Manager (Android): https://github.com/Rusty-Discord/rusty-manager/releases/latest
- iOS IPA: only in the IPA channel of Rusty's Discord server (Rusty's **Get** button on iOS opens it). There is no IPA on GitHub.
- Community plugins: https://github.com/Rusty-Discord/rusty-community-plugins
- Plugin and core developer docs: [docs/README.md](../README.md)
