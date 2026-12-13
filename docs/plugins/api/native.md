# Native: `phoenix.native`

Needs `native`, and the user's consent: a plugin asking for it shows a warning first, and `phoenix.native` is missing until the user accepts. Where: Android and Desktop Phoenix. iOS can't load native code.

| Member | Notes |
| --- | --- |
| `load(url, sha256)` | Downloads the library for this platform from `url` (`https`) unless a copy is saved, checks its SHA-256, loads it and runs its `sunbird_native_init`. Resolves to its id. |
| `call(library, name, arg?)` | Runs export `name` on the calling thread and returns what it passed to `reply`. |

The C ABI:

- The library exports `int sunbird_native_init(const SunbirdApi *api)` (0 on success) and may export `void sunbird_native_unload(void)`.
- Callable exports look like `void name(const u8 *arg, usize len, void (*reply)(void *slot, const u8 *bytes, usize len), void *slot)`.
- `SunbirdApi` (version 1, `Api` in `crates/runtime/src/native.rs`): `u32 version`, `usize context`, then `log`, `hook`, `unhook`, `query`, `observe_draw`, `redraw`, `index`, `cached`, `cache`, `keep_frames`, `present_again`, `backdrop`, each taking `context` first.
- Hooks go through Rusty's ShadowHook, so they don't collide with Rusty's own, and come off when the plugin unloads or reloads. The library stays mapped; a reload calls `init` again.
- `int sunbird_native_early(const SunbirdApi *api)`, if exported, runs from the loader's constructor on later starts, before Discord's own code; the first load of such a library asks the user to restart.

```ts
if (phoenix.native) {
  const lib = await phoenix.native.load("https://example.com/libmine-android-arm64.so", "<sha256>");
  phoenix.log.info(phoenix.native.call(lib, "version"));
} else {
  phoenix.ui.toast("This feature needs Android and your consent.");
}
```

Pitfalls: almost no plugin needs this. Feature-detect `phoenix.native`, say in the UI when something is Android-only, and find binary addresses with locators (see [AGENTS.md](../../../AGENTS.md)), never hardcoded offsets.
