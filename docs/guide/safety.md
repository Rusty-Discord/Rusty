# Safety, Terms of Service and privacy

## Discord's Terms of Service

Any client modification is against Discord's Terms of Service, so using Rusty always carries some risk to your account. In practice:

- Cosmetic plugins (themes, layout, hiding things) are low risk.
- **Self-bots and automation** (sending messages, reactions or requests you didn't make, mass actions, scraping) are what get accounts banned. They are forbidden in Rusty's repositories, and plugins that do it are marked as such.
- Rusty does **not** unlock paid Nitro features, and nobody sells Rusty. Anything asking you to pay for it is not Rusty.

## What Rusty sends

- **Rusty itself**: update checks to GitHub (releases, `discord.json`) and to your plugin repositories, and downloads of plugins, fonts, icons and emoji pictures you picked. No analytics of its own.
- **Block Telemetry** (on by default) drops Discord's own analytics and metrics uploads, and turns off the data use switches in **Data & Privacy**. Discord's own client sends that change, as its switches do.
- **Discord**: everything else, as the official app does.

## What plugins can reach

- A plugin gets only the permissions it lists, shown on its sheet before you install it: gateway events, Discord's API as you, the internet, message text, the raw view tree, or native code (the last one asks you first, and isn't available on iOS).
- No plugin can read your token or session headers: Rusty sends Discord requests for plugins without showing them the credentials.
- The [scanner](addons.md#the-plugin-scanner) blocks the obvious token grabbers and webhooks, but it is not a guarantee. A plugin with Discord or internet access can still misuse what it can see. Install plugins from people you trust, and prefer the community repository, whose plugins are reviewed.

## Your data on the phone

Plugins keep their storage and settings inside Rusty's folder in the app's data. Uninstalling the app removes it. Console lines can contain message text: remove private content before sharing a log, and never share anything holding a token.
