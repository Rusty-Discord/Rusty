# Core: platform, log, onUnload

No permission needed.

| Member | Type | Where |
| --- | --- | --- |
| `phoenix.platform` | `"android" \| "ios" \| "windows" \| "linux" \| "macos"` | all |
| `phoenix.log.debug/info/warn/error(...args)` | `(...args: unknown[]) => void` | all |
| `phoenix.onUnload(cleanup)` | `(cleanup: () => void) => void` | all |

## `platform`

The OS the plugin runs on. Use it to skip what a host doesn't draw:

```ts
const mobile = phoenix.platform === "android" || phoenix.platform === "ios";
if (!mobile) phoenix.ui.addAccountButton({ icon: "<svg .../>", label: "Mine", onPress() {} });
```

To keep a plugin off some hosts entirely, set `platform` in the [manifest](../manifest.md) instead.

## `log`

Lines go to **Settings > Rusty > Console**, marked with the plugin's name. Objects are formatted; values of the plugin's `secret` settings are replaced with `[redacted]`.

```ts
phoenix.log.info("loaded", { count: 3 });
phoenix.log.error("request failed", String(err));
```

Pitfalls: never log tokens, URLs from `discord.authorize`, or message content you don't need; users share console screenshots.

## `onUnload`

Runs when the plugin is turned off, reloaded or removed. An update reloads the plugin, so it runs then too. Hooks, buttons, decorations, commands, interceptors, settings and timers go away on their own; use `onUnload` for what is yours: loops, caches, a page you opened, state in another object.

```ts
let running = true;
phoenix.onUnload(() => {
  running = false;
  page?.close();
});
```

Can be called more than once; every cleanup runs. See [Lifecycle and cleanup](../lifecycle.md).
