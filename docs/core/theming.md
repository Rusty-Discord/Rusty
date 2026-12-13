# Theming

## Engine (`crates/runtime-mobile/src/theming.rs`)

Phoenix draws everything from UI-op batches, so a color theme **recolors the colors in every batch** before the host sees it, and an icon pack **swaps `res://` icons** for its own images. Screens already shown change as Phoenix redraws them; a restart applies a theme everywhere, which is why Rusty asks to reload after a pick.

- A color theme is a hue and saturation Discord's grays move toward, a darkness factor (0.2 to 1) and an accent in place of blurple. Rusty also themes the host surface behind Phoenix's views.
- Emoji packs (`emoji_packs.rs`) draw each Unicode emoji as the pack's picture, inline like a custom emoji. Built in: Twemoji, Apple, Google, Noto, OpenMoji; file names follow the pack's `naming` (`twemoji`, `unified`, `noto`, `openmoji`).
- Fonts (`fonts.rs`, `ios_fonts.rs`): Discord, the system font, or an imported `.ttf`/`.otf` (from a file or an `https` link). On iOS, `+[UIFont fontWithName:size:]` and `+[UIFontDescriptor fontDescriptorWithName:size:]` are swapped so requests for gg sans by PostScript name get the chosen face; the swap holds until Discord quits, so a change applies after a reload.
- `reset()` clears the color theme, icon pack and emoji pack (installed packs stay); **Disable all theming features** turns the engine off.

## Where themes come from

1. **Theme plugins**: `phoenix.themePacks.register` (`crates/runtime/src/plugin_themes.rs`). A plugin that registered anything is a theme plugin: it leaves the Plugins page for **Manage theme plugins**, and stopping it takes its themes away (a pick naming one falls back to Discord's).
2. **Theme sources**: an `https` JSON file added on the Themes page (`plugin_themes.rs`, `SourceFile` and `register_source`; `theming.rs`, `add_theme_source` and `load_sources`). Unknown keys are refused, files over 1 MiB too. Saved in `themes.json` (`sources`) and loaded at every start.
3. **Repositories**: any enabled repository whose index is an object with a top-level `themes` object in the source format.

All three land in the same lists on Themes > Colors, Icons and Emojis.

## Limits

- Ranges: hue 0 to 360, saturation 0 to 1, darken 0.2 to 1; at most 2000 icons per pack; every image `https`.
- Discord's own native switches outside Rusty's pages may keep Discord's colors.
