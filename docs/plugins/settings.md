# Settings, storage and cleanup

## Settings

`phoenix.settings.define` draws the plugin's page in **Rusty > Plugins > (plugin) > Settings** with Discord's own rows and returns an object whose properties read the current values:

```ts
const settings = phoenix.settings.define({
  enabled: { type: "switch", title: "Highlight mentions", default: true },
  color: {
    type: "select",
    title: "Color",
    options: [
      { value: "blurple", label: "Blurple" },
      { value: "green", label: "Green" },
    ],
    default: "blurple",
  },
  apiKey: { type: "secret", title: "API key" },
  reset: { type: "button", title: "Reset", onPress: () => phoenix.storage.delete("cache") },
});
```

| Type | Value | Notes |
| --- | --- | --- |
| `switch` | `boolean` | |
| `text` | `string` | `multiline: true` edits over several lines (desktop only for now). |
| `secret` | `string` | Shown masked, and scrubbed from the plugin's console lines. |
| `select` | one option's `value` | Rows with a checkmark; defaults to the first option. Assigning `settings.key = "value"` moves the checkmark without calling `onChange`. |
| `multiselect` | `value[]` | Any number of options, read in the listed order; defaults to none. |
| `number` | `number` | |
| `button` | none | `onPress()` runs when pressed. |
| `notice` | none | Read-only text; `variant: "danger"` emphasizes it. |
| `heading` | none | Starts a titled group (phones; desktop shows it as a notice). See [Groups](#groups). |

Every type takes `title` and an optional `description`; value types take `default` and `onChange(value)`.

- Read `settings.color` when you need it. Don't copy it into a variable at startup.
- `onChange(value)` runs when the user changes a setting.
- A credential the user gives the plugin (an API key for another service) must use `type: "secret"`: Rusty scrubs it from every console line.
- Text and number fields save when the keyboard's go key is pressed.

Component plugins declare settings in the macro's `settings` field and receive changes through `settings-handler`.

### Groups

Discord's settings come in titled groups, and so can a plugin's. A `heading` starts a group of the settings after it, until the next heading; its `description` shows under the group:

```ts
const settings = phoenix.settings.define({
  general: { type: "heading", title: "General" },
  enabled: { type: "switch", title: "Log deleted messages", default: true },
  edits: { type: "switch", title: "Log edits", default: true },
  appearance: {
    type: "heading",
    title: "Appearance",
    description: "How logged messages look in chat.",
  },
  ghost: { type: "switch", title: "Fade deleted messages", default: true },
});
```

A heading has no value, so `settings.general` doesn't exist. Text fields, choices and notices stay groups of their own, in the order the plugin lists them.

In a component plugin, `#[setting(group = "Appearance", note = "How logged messages look in chat.")]` on a field starts a group with that field, and `settings.define-groups` takes the groups directly.

### Pages

A plugin that needs more than settings (a list, a history, a manager) opens a page of its own with Discord's components. See [Pages](pages.md).

## Storage

`phoenix.storage` keeps JSON values per plugin, saved on every change. Handle values a previous version wrote: check fields before using them, and fall back to defaults.

## Cleanup

Every `register`, `add*`, `on`, `hook` and `onSend` returns a remover or is dropped with the plugin. Anything else the plugin starts (a loop with `phoenix.sleep`, a cache) is its own to stop in `phoenix.onUnload`:

```ts
let running = true;
phoenix.onUnload(() => {
  running = false;
});
(async () => {
  while (running) {
    await phoenix.sleep(60_000);
    // ...
  }
})();
```
