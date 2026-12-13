# Theme packs and desktop look

No permission needed.

## `phoenix.themePacks` (mobile)

| Member | Notes |
| --- | --- |
| `register({ colors?, iconPacks?, emojiPacks? })` | Replaces what this plugin registered before. Throws on an invalid id, range or image link. |
| `clear()` | Takes this plugin's themes away until it registers again. |

```ts
interface ColorThemeSpec { id: string; name: string; description?: string; hue?: number; saturation?: number; darken?: number; accent?: number; dots?: [number, number, number, number, number] }
interface IconPackSpec { id: string; name: string; icons: Record<string, string> }
interface EmojiPackSpec { id: string; name: string; url: string; naming?: "twemoji" | "unified" | "noto" | "openmoji" }
```

A plugin that registers anything becomes a theme plugin: it moves from the Plugins page to **Themes > Manage theme plugins**, and its themes go away when it stops. Mark it `type: "theme"` in its index entry so the **+** there lists it. Fields, limits and a full example: [Themes](../themes.md).

## `phoenix.themes?` (desktop)

`.theme.css` (or `.theme.json`) themes setting `--bg-primary`, `--bg-secondary`, `--bg-tertiary`, `--bg-elevated`, `--accent-color`, `--text-normal`, `--text-muted`, `--ui-border-color`, `--radius-scale`.

`supported()`, `list(): InstalledTheme[]`, `apply(id)`, `setCss(css): boolean`, `reload(): boolean`, `quickCss(): string`, `clear()`, `openThemesDir()`.

## `phoenix.fonts?` (desktop)

`supported()`, `list(): string[]` (installed families), `set({ main?, mono? })`, `clear()`. Phones use `phoenix.ui.importFont` / `setDefaultFont` instead.

## `phoenix.spotify?` (desktop)

`keepPlayingInVoice?()`, `keepActivityWhenIdle?()`, each returning a remover.

## Pitfalls

- `accent` and `dots` are ARGB numbers; in JSON (theme sources) write them as decimals.
- Every image link must be `https://`.
- Check the Console after loading: `register` throws with the reason.
