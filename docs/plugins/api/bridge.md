# Bridge and raw view tree

Needs `hooks` (which also implies `gateway`, `discord`, `http` and `messages`). Where: mobile unless noted; most of it is Android and iOS only.

These reach Phoenix's views and host modules directly. They break more easily across Discord updates than everything else: use them only when no higher API does the job, and expect to fix the plugin after a Discord update.

## Raw view tree (`phoenix.ui`)

| Member | Notes |
| --- | --- |
| `onEvent(event, handler, { intercept? })` | Any view event (`"press"`, `"rowDoubleTap"`, ...), filtered by name in Rust. With `intercept: true`, return `false` to pass the event on; anything else consumes it. The `ViewEvent` carries `node`, `event`, `payload`, `accessibilityId`, and for message rows `messageId`, `channelId`, `message`. |
| `dispatch(node, event, payload?)` | Sends a raw view event to Phoenix's guest. |
| `onNode(match, handler)` | Runs when a node whose accessibility id matches is created. |
| `patchProps(match, patch, { target?, once?, timeoutMs? })` | Patches props inside Rust's UI batch rewriter. `addOn` appends event names without dropping Phoenix's. `target`: `"node"`, `"sheet"` or `"list"`. |
| `update(node, props)` | A raw update with Phoenix props. |
| `find(match)`, `findDown(root, match, maxDepth?)` | Live node ids. |
| `node(id)` | `NodeInfo`: `id`, `kind` (only with the debug shell on, so usually `null`), `accessibilityId`, `parent`, `children`, `sheet`, `list`, `on`. |
| `root()` | The root node id. |
| `mount(parentId \| "root", node, { before? })` | Mounts your own subtree; returns a remover deleting it. |

A `match` is an accessibility id string, `{ exact }` or `{ prefix }`. Prop names are in [`crates/ui-mobile/src/props.in`](../../../crates/ui-mobile/src/props.in) and [`docs/phoenix-356207.md`](../../phoenix-356207.md).

```ts
// Log the ids on the current screen (also works in the Console prompt).
const ids = phoenix.ui.find({ prefix: "" }).map((id) => phoenix.ui.node(id)?.accessibilityId).filter(Boolean);
phoenix.log.info(ids.join(", "));

// Double-tap a message to react.
phoenix.ui.onEvent("rowDoubleTap", (ev) => {
  if (ev.messageId) phoenix.log.info("double tapped", ev.messageId);
});
```

## `phoenix.bridge.invoke`

```ts
invoke(moduleId: number, methodId: number, args?: Record<string, unknown>, body?: string): boolean
```

Calls one of Phoenix's host modules (Android) by its numeric ids. Keys in `args` may be numeric field ids as strings (`"421"`) or Phoenix prop names. Module, method and field numbers change between Discord builds: the tables for 356207 are in [`docs/phoenix-356207.md`](../../phoenix-356207.md).

## `phoenix.gateway.onSend` (desktop)

See [Gateway](gateway.md).

## Pitfalls

- Message lists are virtualized: a row event's `index` is absolute; the list's `first` prop is its first mounted child.
- Never send UI ops that block; callbacks already run off the UI thread.
- Test on Android and iOS separately: the hosts differ.
