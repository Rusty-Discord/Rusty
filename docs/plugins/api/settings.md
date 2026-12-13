# Settings: `phoenix.settings.define`

No permission needed. Where: all (some types differ, see below).

```ts
define<const S extends Record<string, SettingSpec>>(schema: S): SettingValues<S>
```

Draws the plugin's settings page (**Rusty > Plugins > (plugin)**) with Discord's own rows and returns an object whose properties read the user's current values. Call it once, at the top level.

## Types

| `type` | Value | Extra fields | Notes |
| --- | --- | --- | --- |
| `switch` | `boolean` | `default`, `onChange(value)` | |
| `text` | `string` | `default`, `multiline` (desktop), `onChange` | Saved when the keyboard's go key is pressed. |
| `secret` | `string` | `default`, `onChange` | Masked, and scrubbed from the plugin's console lines. Use it for any credential the user gives the plugin. |
| `select` | one option's `value` | `options: { value, label? }[]`, `default`, `onChange` | Rows with a checkmark. Defaults to the first option. **Assignable** from code: `settings.mode = "all"` moves the checkmark without calling `onChange`. |
| `multiselect` | `value[]` | `options`, `default`, `onChange` | Any number of options, read in the listed order. |
| `number` | `number` | `default`, `onChange` | Saved on the go key. |
| `button` | none | `onPress()` | |
| `notice` | none | `variant?: "danger"` | Read-only text. |
| `heading` | none | | Starts a titled group of the settings after it, until the next heading (phones; desktop shows it as a notice). `description` shows under the group. |

Every type takes `title` and optional `description`.

```ts
const settings = phoenix.settings.define({
  general: { type: "heading", title: "General" },
  enabled: { type: "switch", title: "Enabled", default: true },
  mode: {
    type: "select",
    title: "Mode",
    options: [
      { value: "all", label: "Everything" },
      { value: "mentions", label: "Mentions only" },
    ],
    default: "all",
    onChange: (mode) => phoenix.log.info("mode", mode),
  },
  apiKey: { type: "secret", title: "API key" },
  danger: { type: "heading", title: "Danger zone" },
  reset: { type: "button", title: "Reset data", onPress: () => phoenix.storage.delete("cache") },
});

if (settings.enabled && settings.mode === "mentions") { /* ... */ }
```

## Pitfalls

- Read `settings.key` when you need it; never copy it into a variable at startup. The user can change it at any time.
- Only `select` settings can be assigned from code. For a switch a button should flip, use a two-option `select` (see the Silent Typing port in [Valenced migration](../valenced-migration.md#silent-typing)).
- Headings, buttons and notices have no value: `settings.general` is `undefined`.
- Changing the schema between versions keeps the values of keys that stay; a renamed key starts at its default.

Pages beyond a settings list: [Pages](../pages.md). Groups in depth: [Settings, storage and cleanup](../settings.md).
