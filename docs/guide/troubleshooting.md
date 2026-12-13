# Common issues and recovery

## Recovery Mode

If a plugin breaks Discord, **Settings > Rusty > Enter Recovery Mode**, then close Discord completely and open it again: that start runs with every plugin off. Turn off or uninstall the plugin that caused it, then restart normally. Plugins show **Recovery Mode** on their cards during that start.

If you can't reach the settings at all: on Android, reinstall with Rusty Manager; on iOS, install the IPA again. Then report the plugin.

## Android: "App not installed", signature or package conflict

An app with the same package name and another signature is installed: the official Discord, or a Rusty signed with another key. Uninstall it first, or set another package name in Rusty Manager (**Settings > Developer only > Package name**) to install next to it. "Cannot downgrade" means the installed app is newer: uninstall it first.

## Android: no Rusty category in Settings

Make sure you opened the app the manager installed, not the Play Store's Discord. If it still has none, reinstall it with Rusty Manager.

## iOS: "Get Nitro" screen and no Rusty category

Discord shows "Try Phoenix early with Nitro" or "Get Nitro" when it is still on the old React Native client. Older Rusty builds could get stuck there.

1. Install the latest IPA from the IPA channel.
2. Close the app completely (swipe it away) and open it again. Current Rusty forces the Phoenix engine at start and resets Discord's count of failed Phoenix launches.
3. In Discord's **Settings > Build Status**, "Launch Phoenix on next start" should be on.

## iOS: the app stops opening after about 7 days

The signature expired (free Apple ID). Refresh it in AltStore or SideStore, or sign and install the IPA again.

## iOS: installing the new IPA fails

The old app was signed with another certificate or bundle id. Delete it and install fresh (you'll log in again).

## The app crashes after installing or updating a plugin

Use [Recovery Mode](#recovery-mode), then turn the plugin off and report it with its name and version.

## A plugin does nothing

- Is it marked **Desktop**? Those only work on Desktop Phoenix.
- Is it turned on? Does it say it needs a reload?
- Look in **Settings > Rusty > Console** for its errors.

## An emoji pack or font didn't change

They apply after a reload: close the app completely and open it again. A font link must be `https://` and point to a `.ttf` or `.otf`.

## Discord's Build Status says "Couldn't check for updates"

That is Discord's own updater for the alpha build Rusty is built on. It's harmless: Rusty's updates come from Rusty Manager (Android) or the IPA channel (iOS).

## Rusty Manager's download is slow or fails

It downloads over several connections and falls back to one if the server refuses. Retry on Wi-Fi. If it keeps failing, report the manager's error text.

## Shaking the phone or a screenshot doesn't open Discord's bug reporter

Rusty turns Discord's bug reporter off. Turn it back on in **Settings > Rusty > Developer > Discord bug reports**, then relaunch Discord.

## Something broke right after a Rusty update

Turn off **Block Telemetry** (first card on the Plugins page) to rule it out, then try [Recovery Mode](#recovery-mode). Report what you find: see [Support](support.md).
