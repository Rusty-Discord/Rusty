# Updating plugins

Plugins update inside the app on Android and iOS; you never reinstall Rusty for a plugin update.

- When Rusty starts, it checks your repositories. With **Advanced > Updates > Update plugins automatically** on, it applies plugin updates after startup. Otherwise a **Rusty update available** banner lists the plugins; tap it to update.
- **Check for updates** checks now; **Refresh repositories** reloads every repository's list. With **Update plugins automatically** on, both also apply what they find.
- **Skip on metered networks** (in the same section) leaves automatic updates for later while your phone is on a metered connection (mobile data, or a Wi-Fi marked metered); you still get the banner and can update by hand.
- Sunbird Plugins update from Sunbird's own site whenever Sunbird rebuilds them, even when their version stays the same.
- **View updates** (shown when the last check found some) opens a sheet with **Update all**.
- A plugin follows the channel in its **Channel or version** row (`latest` by default). **Stay on a version** holds it there: "Updates are paused" shows how many plugins are held, and **Allow updates** on a plugin lets it update again.
- Plugins installed from a file or a link have no repository and don't update; install the new file.

Every update goes through the [plugin scanner](addons.md#the-plugin-scanner) and must match the SHA-256 its repository lists.
