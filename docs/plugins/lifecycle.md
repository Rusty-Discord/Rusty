# Lifecycle and cleanup

## A script plugin's life

1. **Install**: Rusty's [scanner](safety.md) reads the file, then the `// @` manifest lines. A plugin for another platform installs as unsupported; one asking for `native` waits for the user's consent.
2. **Start**: when it is turned on, at every Discord start, and after a reload, Rusty runs the bundle's top level once in its own QuickJS context with a `phoenix` object holding only its permissions. That top level is the plugin's `start`.
3. **Run**: Rusty calls the plugin back for what it registered: events, renders, presses, commands, interceptors, timers.
4. **Stop**: when it is turned off, reloaded (also by an update or **Reload Plugins**) or removed. Rusty runs every `phoenix.onUnload` callback, then removes everything the plugin registered.

There is no `preInit`/`init`/`start`/`stop` split as on Valenced: Rusty's hooks are already in place when the top level runs.

## What Rusty removes for you

Gateway hooks and listeners, UI buttons, decorations, accessories, message and menu actions, profile sections and tabs, `hide` and tweaks, commands, `onSend` and picker handlers, Discord interceptors, timers (`setTimeout`/`setInterval`), theme packs and the settings page belong to the plugin and go away when it stops.

## What you clean up

- Loops built on `phoenix.sleep`: stop them with a flag.
- Pages you opened with `openPage` / `render`: `close()` them.
- State you keep elsewhere: in-memory caches you want written to storage, a local message you added and want gone (`messages.deleteLocal`).
- Native libraries: `sunbird_native_unload`.

```ts
const cache = new Map<string, string>();
let running = true;

phoenix.onUnload(() => {
  running = false;
  phoenix.storage.set("cache", Object.fromEntries(cache));
});

(async () => {
  while (running) {
    await phoenix.sleep(5 * 60_000);
    phoenix.storage.set("cache", Object.fromEntries(cache));
  }
})();
```

## Errors

- A throw at the top level stops the plugin from starting; the error is in **Settings > Rusty > Console**. Keep the top level small and wrap risky setup in `try`.
- A throw inside a callback is logged and the plugin keeps running.
- `catch` errors in async code yourself and log them, so they say which step failed.

## Keeping removers

Keep a remover only when the plugin removes or redraws something itself:

```ts
let decoration: Phoenix.Remover | undefined;
const settings = phoenix.settings.define({
  show: { type: "switch", title: "Show tags", default: true, onChange: (on) => (on ? add() : remove()) },
});
function add() { decoration ??= phoenix.ui.addMemberDecoration?.({ render: ({ userId }) => tag(userId) }); }
function remove() { decoration?.(); decoration = undefined; }
if (settings.show) add();
```

## Component plugins

`lifecycle.init` is the start; the host drops the component's registrations when it stops. `lifecycle.deferred(tag, id)` runs what `host.defer` scheduled. See [Component plugins](component-plugins.md).
