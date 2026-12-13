# Updating Rusty

Rusty's version is shown in **Settings > Rusty**, like `2026.12.13.1452-0e9df12`: the date and time it was built, then the commit. A later date is newer.

When Rusty starts it checks for a newer Rusty and newer plugins. If a new Rusty is out, a **Rusty update available** banner says so.

## Android

A new Rusty comes from **Rusty Manager**, which patches it into Discord again.

- Rusty's banner opens the manager; there you press update, and Android asks you to confirm.
- The manager also checks in the background, **hourly** by default (**Settings > Advanced > Check for updates**: every 15 or 30 minutes up to weekly, or never; Android may delay background checks). It never installs on its own: it sends a notification, and tapping it opens the manager. Opening the manager also checks.
- With **Beta builds** on (newer manager builds), prereleases are offered too.
- Your login, plugins and settings stay across updates, as long as the package name and signing key stay the same.

## iOS

iOS apps can't replace themselves. When a new Rusty is out, the banner's **Get** opens the IPA channel in Rusty's Discord server. Install the new IPA **over the old one** with the same signer and Apple ID; your login and plugins stay. See [Install on iOS](install-ios.md).

## Why Discord isn't updated

Rusty patches one Discord build that was tested with it (on Android currently Discord 359.1 Alpha, `versionCode` 359201, listed in `web/discord.json`). A Discord update could move what Rusty hooks, so:

- Don't update Discord from the Play Store over Rusty. If Android offers it, decline.
- Discord's own **Build Status** may say "Couldn't check for updates": that is Discord's updater for the alpha build, and it's harmless.
- New Discord builds reach Rusty when they are tested: the manager installs the newly pinned build with the next Rusty.

## Channels

Stable releases come from Rusty's `main` branch. Prereleases (beta) come from its `beta` branch and are only offered with **Beta builds** on in the manager.
