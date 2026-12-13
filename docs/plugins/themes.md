# Themes, icons, emoji and fonts

Rusty's **Themes** screen (**Settings > Rusty > Themes**) has four cards, like Valenced's: Colors, Fonts, Icons and Emojis. A theme plugin adds color themes, icon packs and emoji packs to it. It is a script plugin that calls `phoenix.themePacks.register` and needs no permissions. Fonts work differently (see [Fonts](#fonts)), and Desktop Phoenix has CSS themes of its own (see [Desktop Phoenix](#desktop-phoenix)).

The whole API is `phoenix.themePacks.register({ colors?, iconPacks?, emojiPacks? })` and `phoenix.themePacks.clear()`.

```ts
// manifest.ts
export default {
  description: "Ocean and Forest color themes, and round icons",
  version: "0.1.0",
  author: "You <123456789012345678>",
  type: "theme",
} satisfies Phoenix.Manifest;
```

```ts
// src/index.ts
phoenix.themePacks.register({
  colors: [
    {
      id: "ocean",
      name: "Ocean",
      description: "Deep blue surfaces with a cyan accent.",
      hue: 205,
      saturation: 0.45,
      darken: 0.85,
      accent: 0xff2bb3d9,
    },
    { id: "forest", name: "Forest", hue: 140, saturation: 0.3, accent: 0xff43b581 },
  ],
  iconPacks: [
    {
      id: "round",
      name: "Round",
      icons: {
        ic_mana_home: "https://example.com/round/home.png",
        ic_mana_chat: "https://example.com/round/chat.png",
      },
    },
  ],
});
```

## Marking a theme plugin

Mark every theme plugin, so Rusty lists it in the right place before it ever runs:

- In `manifest.ts`, `type: "theme"`. The bundler writes it as the line `// @type theme` at the top of the bundle; a hand-written plugin can carry that line itself.
- In a Rust plugin, `kind: "theme"` in `sunbird_sdk::plugin!`, which writes `"type": "theme"` into its `sunbird:manifest` section.
- In a repository index, `"type": "theme"` on its entry (`bundle-plugins.ts` copies it from the manifest).

A plugin marked this way shows **only** under **Themes > Manage theme plugins**, and its **+** (Browse Theme Plugins) is the only place that lists it. It never shows on the **Plugins** page or on **Plugins > Browse**, like Valenced's `claimPlugins`. A plugin that isn't marked still moves there from its first `register` call.

## What happens

- The plugin's color themes show on **Themes > Colors** after the built-in ones, and its icon packs on **Themes > Icons**.
- From its first `register`, the plugin is a theme plugin: it leaves the **Plugins** page and shows under **Themes > Manage theme plugins**, where the user turns it on and off.
- When the plugin stops, reloads or is removed, its themes go away. A color theme or icon pack the user picked from it falls back to Discord's until the plugin runs again.
- `register` replaces whatever the plugin registered before; `clear` removes it all.

## Fields

| Color theme field | Meaning |
| --- | --- |
| `id` | Letters, digits, `-` and `_`. Unique within the plugin. |
| `name`, `description` | Shown on the Colors screen. |
| `hue`, `saturation` | Discord's grays move toward this hue (0 to 360) and saturation (0 to 1). Leave both out to keep the grays. |
| `darken` | 1 keeps the surfaces, lower darkens them (down to 0.2). |
| `accent` | ARGB number in place of blurple. |
| `dots` | Five ARGB colors for the preview: accent, darkest, dark, text, link. |

| Icon pack field | Meaning |
| --- | --- |
| `id`, `name` | Like a color theme's. |
| `icons` | Discord's icon names (`ic_mana_*`: the names in the [API reference](api/README.md#conventions) and `manaIcons` in `docs/phoenix-356207.json`) to `https://` images, at most 2000. |

`register` throws on an invalid id, an out-of-range value or a link that isn't `https://`, so check the console after loading.

Color themes reach every screen after Discord reloads; Rusty asks for the reload when the user picks one.

## Emoji packs

A theme plugin can add emoji packs to **Themes > Emojis** next to the built-in ones (Twemoji, Apple, Google, Noto, OpenMoji). A pack is a link to a picture per Unicode emoji, with `{}` where the emoji's file name goes:

```ts
phoenix.themePacks.register({
  emojiPacks: [
    {
      id: "fluent-flat",
      name: "Fluent Flat",
      url: "https://example.com/fluent/{}.png",
      // How file names are spelled: "twemoji" (1f44d-1f3fb, the default), "unified"
      // (every code point, like emoji-datasource), "noto" (emoji_u1f44d_1f3fb) or
      // "openmoji" (1F44D-1F3FB).
      naming: "twemoji",
    },
  ],
});
```

Rusty draws each emoji in messages, reactions and names as the pack's picture, inline like a custom emoji. A picture that doesn't exist draws nothing, so name every file the way `naming` says.

## Theme sources

Colors, icon packs and emoji packs don't need a plugin. A theme source is an `https://` JSON file with the same objects `register` takes:

```json
{
  "name": "Ocean",
  "colors": [
    { "id": "ocean", "name": "Ocean", "description": "Blue surfaces",
      "hue": 200, "saturation": 0.4, "darken": 0.9, "accent": 4283983346 }
  ],
  "iconPacks": [
    { "id": "round", "name": "Round", "icons": { "ic_mana_home": "https://example.com/home.png" } }
  ],
  "emojiPacks": [
    { "id": "tw", "name": "Twemoji 15", "url": "https://cdn.example.com/72x72/{}.png", "naming": "twemoji" }
  ]
}
```

- Users add one under **Themes**, **Theme source URL** > **Add theme source**, and remove it from **Theme sources**. Saved sources load again at every start.
- `name` is optional (the link is shown instead). Unknown keys are refused, and so is a file over 1 MiB. The ranges and limits are the ones in [Fields](#fields); JSON has no hex literals, so write `accent` as a decimal number (`0xff5b8def` is `4284190191`).
- A plugin repository can carry the same object as `themes` in its index (see [Repositories](repositories.md#named-indexes-channels-versions-and-theme-plugins)).

Everything from plugins, sources and repositories shows on **Themes > Colors / Icons / Emojis** under the built-in choices.

## Fonts

Phones have no font packs from plugins. **Themes > Fonts** offers Discord's gg sans, the phone's own font, or a `.ttf`/`.otf` file the user imports; fonts apply after Discord restarts. A plugin can drive the same choice on mobile:

```ts
if (phoenix.ui.importFont && (await phoenix.ui.importFont())) {
  await phoenix.ui.setDefaultFont?.("imported"); // or "system", or "discord"
}
```

`importFont` opens the file picker and saves the font for the plugin, resolving `false` on cancel. `setDefaultFont` applies to text drawn from then on; text already on screen changes once Discord restarts (`phoenix.ui.restart?.()` on Android).

On Desktop Phoenix, `phoenix.fonts` swaps Discord's fonts for installed ones:

```ts
if (phoenix.fonts?.supported()) {
  phoenix.log.info(phoenix.fonts.list().join(", "));
  phoenix.fonts.set({ main: "Inter", mono: "JetBrains Mono" });
}
```

Unloading the plugin brings Discord's fonts back.

## Desktop Phoenix

Desktop Phoenix doesn't use `themePacks`. It reads `.theme.css` (or `.theme.json`) files from its themes folder, setting `--bg-primary`, `--bg-secondary`, `--bg-tertiary`, `--bg-elevated`, `--accent-color`, `--text-normal`, `--text-muted`, `--ui-border-color` and `--radius-scale`. A plugin reaches them through `phoenix.themes`:

```ts
if (phoenix.themes?.supported()) {
  phoenix.themes.setCss(`:root { --accent-color: #2bb3d9; --bg-primary: #0e1a24; }`);
}
```

`list()` and `apply(id)` pick a file from the folder, `setCss(css)` applies bundled text, `reload()` re-reads the applied file, `clear()` brings back Discord's colors and `openThemesDir()` opens the folder. Component plugins reach the same themes and fonts through the `appearance` interface; `plugins/desktop-themes` in the Rusty repository is a complete one.

## Checklist for a theme plugin

1. No permissions in the manifest.
2. Every `id` uses letters, digits, `-` and `_`, unique within the plugin.
3. Every image link is `https://` and loads in a browser.
4. Icon names are Phoenix's `ic_mana_*` names; a name Phoenix doesn't have changes nothing.
5. After installing, open **Rusty > Console**: `register` throws on anything invalid and says why.
6. Pick each theme and pack on the phone, on Android and iOS, before publishing.
