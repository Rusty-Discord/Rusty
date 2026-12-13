# Storage: `phoenix.storage`

No permission needed. Where: all.

| Member | Type |
| --- | --- |
| `get<T>(key)` | `T \| undefined` |
| `set(key, value)` | any JSON value |
| `delete(key)` | |
| `keys()` | `string[]` |

Per-plugin JSON storage, written to disk on every change. Each plugin sees only its own keys. It survives restarts, reloads and updates. Don't count on uninstalling to clear it: a plugin reinstalled under the same name may find its old values, so check what you read.

```ts
type Cache = { version: 2; seen: Record<string, number> };

function load(): Cache {
  const stored = phoenix.storage.get<Partial<Cache>>("cache");
  // Handle what an older version wrote, or nothing.
  if (stored?.version !== 2 || typeof stored.seen !== "object") return { version: 2, seen: {} };
  return stored as Cache;
}

const cache = load();
cache.seen[id] = Date.now();
phoenix.storage.set("cache", cache);
```

## Pitfalls

- Every `set` writes to disk: batch writes (keep the object in memory, write it with a debounce or on `onUnload`) instead of writing in a per-message loop.
- Values must be JSON: no `Map`, `Set`, `Date` or `undefined` inside objects. Snowflakes are strings; keep them that way.
- Keep it small. It is loaded with the plugin; a log of every message belongs in a bounded ring (drop old entries).
- User options belong in [settings](settings.md), not storage, so they show on the plugin's page.
