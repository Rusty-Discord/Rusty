# Features

## Plugins

- Plugins written in TypeScript (run in a sandboxed QuickJS runtime) or in Rust (WebAssembly components). Each one reaches only what its permissions allow.
- A **Plugins** page with search, Filter & Sort, and one card per plugin; a sheet per plugin with its settings, permissions, authors, repository, installed version and **Channel or version**.
- **Browse**: every plugin from your repositories, with Install buttons, authors, permissions and older versions.
- **Repositories** like Valenced's: add any index by URL or GitHub `owner/repo`, turn them on and off, reorder them. Rusty reads Rusty's and Valenced's index formats.
- **Channels and versions**: follow `latest`, `beta` or another channel, or stay on one version.
- **Plugin scanner**: every install and update is checked for token grabbing, webhooks and other harmful code first.
- Install from a **file** (`.js`, `.wasm` or a `.zip` holding one, like Valenced's artifacts) or a **link**.
- **Recovery Mode**: one start with every plugin off.
- A **Console** with every plugin's log lines and a JavaScript prompt.

## Look

- **Themes** page with four cards: **Colors**, **Fonts**, **Icons**, **Emojis**.
- Color themes recolor Discord's surfaces, including Rusty's pages.
- Fonts: Discord's gg sans, your phone's font, or a `.ttf`/`.otf` from a file or a link.
- Icon packs, emoji packs (Twemoji, Apple, Google, Noto, OpenMoji, and packs from plugins).
- **Theme plugins** add more; **Reset** and **Disable all theming features** undo everything.

## Privacy and behavior

- **Block Telemetry** (on by default): drops Discord's analytics and metrics uploads, and turns off the data use switches in **Data & Privacy** (improving Discord, personalization, third-party data for Sponsored Content). Turning Block Telemetry off turns back on what it turned off.
- Discord's bug reporter (screenshot or shake) is off unless you turn it on.
- Discord's **Staff Settings** can be opened from Rusty's page.

## Under the hood

- Runs inside Phoenix on a pinned Discord build, so a Discord update can't break it.
- Android: installed and updated by **Rusty Manager**, which patches Discord on your phone. iOS: a sideloaded IPA.
- Rusty checks for its own updates and tells you when one is ready.
