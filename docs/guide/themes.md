# Themes

**Settings > Rusty > Themes** has four cards: **Colors**, **Fonts**, **Icons** and **Emojis**. Choices from installed theme plugins show under the built-in ones, in **From theme plugins**.

## Colors

Color themes recolor all of Discord (chats, DMs, the server list, profiles) and Rusty's pages. Rusty ships only Discord's own colors; every other theme comes from a theme plugin you installed (for example **Rusty Color Themes**: Ocean, Forest, Ember, Rose, Grape, Sunset, Mint, Crimson, Sand, Arctic, Slate and Lime).

Rusty paints the theme into Discord's own color tables, so every screen takes it from the first frame, and a new pick shows right away. On a Discord build whose color tables Rusty can't find, it recolors each screen as it draws instead, and picking a theme asks to reload.

## Fonts

- **Discord** (gg sans), **System** (your phone's font), or **Imported** (the last font file you imported).
- **Import a font file**: a `.ttf` or `.otf` from your phone.
- **Font URL** > **Install font**: an `https://` link to a `.ttf` or `.otf`.

Fonts apply after Discord starts again. On Android Rusty restarts it; on iOS it closes Discord, and the new font shows when you open it.

## Icons

Pick an icon pack from the list. **Install from file** adds an icon pack's `.json` file from your phone, and **Icon pack URL** adds one from a link.

## Emojis

Emoji packs draw their own picture for each emoji in messages, reactions and names: **Twemoji**, **Apple**, **Google**, **Noto**, **OpenMoji**, and packs from theme plugins. **Emoji pack URL** under the list adds a pack from a link: either a picture link with `{}` where the emoji's file name goes, or a JSON file with `name`, `url` and an optional `naming`. **Install from file** adds such a JSON file from your phone. Pictures load from the internet the first time they show. Emoji packs apply after a reload. Settings > Rusty > Console shows lines starting `emoji pack:` that say what the pack replaced.

## Theme plugins

Theme plugins don't show on the Plugins page: they are under **Themes > Manage theme plugins**, where you turn them on and off. Its **+** lists only theme plugins from your repositories. Each card says what the plugin brings (**Contains: Colors, Emojis**, ...). A theme plugin that also does more than theming is marked so and shows on the Plugins page too.

## Reset and turning theming off

- **Reset** goes back to Discord's colors, icons and emoji. Installed packs stay for later; the font stays as picked under **Fonts**.
- **Disable all theming features** turns theming off entirely; **Enable theming** in the same place turns it back on.
