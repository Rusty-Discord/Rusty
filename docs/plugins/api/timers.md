# Timers: sleep, setTimeout, setInterval

No permission needed.

| Member | Type | Where |
| --- | --- | --- |
| `phoenix.sleep(ms)` | `(ms: number) => Promise<void>`, at most one hour | all |
| `setTimeout(callback, ms?, ...args)` | returns `number` | all |
| `setInterval(callback, ms?, ...args)` | returns `number` | all |
| `clearTimeout(id)`, `clearInterval(id)` | `(id: number \| undefined) => void` | all |

The timer globals behave like a browser's, with Rusty's rules:

- Each plugin's timers are its own: they are cleared when the plugin is turned off, reloaded or removed, and one plugin can't clear another's.
- The callback must be a function; strings are never run.
- Intervals run at most every 10 ms.
- Rusty builds from before the timers don't have them. `phoenix.sleep` works on every version: prefer it in async code, and when you support old builds.

```ts
// Poll every minute until the plugin stops.
const id = setInterval(refresh, 60_000);

// The same with sleep, which reads better in async code.
let running = true;
phoenix.onUnload(() => (running = false));
(async () => {
  while (running) {
    await refresh();
    await phoenix.sleep(60_000);
  }
})();

// Debounce.
let pending: number | undefined;
function later(run: () => void, ms = 300) {
  clearTimeout(pending);
  pending = setTimeout(run, ms);
}
```

Pitfalls: a loop with `sleep` keeps running after unload unless you stop it in `onUnload`; timers don't. Never poll Discord's API in a loop: that is automation (see [Safety](../safety.md)).
