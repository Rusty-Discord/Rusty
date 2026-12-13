# Install on Android

Rusty is installed by **Rusty Manager**, an app that downloads the Discord build Rusty supports, patches Rusty into it on your phone, signs it and installs it. Rusty itself ships no prebuilt APK.

## Install

1. Download the latest **Rusty Manager** APK from https://github.com/Rusty-Discord/rusty-manager/releases/latest and install it. Android asks you to allow installs from your browser or file manager the first time.
2. Decide whether Rusty replaces Discord or sits next to it (see [Package name](#package-name)). With the default, **uninstall the official Discord first**.
3. Open Rusty Manager and press **Install**. It downloads the pinned Discord build (split over several connections, so slow servers go faster), patches it, signs it and installs it. Android asks you to confirm the install.
4. Open the installed app (named **Rusty** unless you changed it) and log in.
5. Go to **Settings > Rusty**.

The manager supports arm64 phones (`arm64-v8a`), which is nearly every phone from the last years.

## Package name

Under **Settings > Developer only > Package name** in the manager (it may break things if used wrongly, as the manager warns):

- `com.discord` (the default) **replaces** the official Discord app. Rusty is signed with a different key than the Play Store's Discord, so Android refuses to install it over it: uninstall the official app first. Uninstalling signs you out of Discord.
- Another name, such as `com.discord.phoenix`, installs Rusty **next to** Discord, so you keep both. Set it before installing.

**Reset package name** goes back to `com.discord`.

## App name

**Settings > Customization > App name** sets the name under the icon. Leave it empty to keep the name Rusty's build carries.

## Beta builds and older versions

Newer Rusty Manager builds (after 1.0.1) add:

- **Settings > Advanced > Beta builds**: also offers Rusty prereleases. They are tested less than stable releases and may have bugs, crash or lose settings. The manager warns you before turning it on; turn it off to go back to stable.
- **Choose version** on the Home screen: install an older stable or beta Rusty. Very old versions may no longer work with the pinned Discord.

## Other manager settings

| Setting | What it does |
| --- | --- |
| Advanced > Check for updates | How often the manager checks in the background: every 15 or 30 minutes, hourly (the default), every 2 or 12 hours, daily, weekly, or never. See [Updating Rusty](updating.md). |
| Advanced > Clear cache automatically | Deletes downloads an update replaced. |
| Developer only > Allow downgrading | Skips the manager's downgrade check, for rooted phones that allow it. |
| Developer only > Custom loader | Installs a Rusty loader (`.so`) of your own instead of the release's, for developers. |

## Uninstall

Uninstall the app the manager installed like any other app. Your plugins and settings go with it. To go back to the official Discord, install it from the Play Store afterwards.

## If it fails

- "App not installed", "conflicts with an existing app", or "signed with another key": an app with the same package name and a different signature is installed (the official Discord, or a Rusty built with another key). Uninstall it, or pick another package name.
- "Cannot downgrade": the installed app is newer. Uninstall it first.
- More in [Common issues](troubleshooting.md).
