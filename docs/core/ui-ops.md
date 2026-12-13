# Mobile UI ops and the capture tool

## UI-op batches

Phoenix's guest describes the screen as **batches of UI ops** sent to the native host through `GuestHost.applyOps` (Android) or the iOS host callbacks. A batch is a version byte followed by ops (create a view of a kind, update props, insert, remove, set the root, motion). `crates/ui-mobile` is the typed codec:

- `src/props.in` is Phoenix's prop table, indexed **by position**: a Discord update that adds props shifts later indices. `docs/phoenix-356207.md` lists views, props and host modules for that build; `scripts/extract-schema.py` regenerates it.
- `templates.json` holds layouts captured from Discord's own screens (settings groups, rows, buttons, sheets), which Rusty's pages and `phoenix.ui` components reuse so they look native.
- `motion.rs` drives native springs; `mirror.rs` keeps a live view tree for tests and `phoenix.ui.find`.

The mobile runtime's sink (`runtime-mobile/src/patches/sink.rs`) sees every batch. Patch targets in `patches/` rewrite batches in place: buttons in the chat header and message box, message accessories, decorations, the message long-press menu, profile tabs, slash commands, the emoji picker, `hide`, and `patchProps`.

## Threads

Never send UI ops from the main thread (Rust may hold the UI lock while waiting on Java); Rusty's settings worker sends them. Java honors `nativeDispatch` only on the `wasm-guest` thread. Plugin callbacks run off the UI thread, which is why drawn results land a moment late.

## Rusty's pages

`runtime-mobile/src/settings/` builds Rusty's whole settings UI (Plugins, Browse, Advanced, Themes, sheets) as UI-op trees from Discord's components, laid out like Valenced's (`layout.rs`), with presses handled in `actions.rs`.

## The capture tool

**Settings > Rusty > Developer > Capture Discord screens** (off by default) records the batches in which Discord draws its own screens, toasts, menus, dialogs and sheets (`runtime-mobile/src/capture.rs`), keeping a few batches after an overlay opens so its enter and exit motion is recorded. **Copy captures** puts the recording on the clipboard compressed, in parts small enough for Android's clipboard; **Clear captures** empties it.

Developers use captures to copy Discord's exact native layouts into `templates.json`, so a new Rusty page or component looks like Discord's. Captures can hold what was on screen (names, messages): treat them as private and delete them after use.
