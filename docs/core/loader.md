# Loader

`crates/loader` builds `libphoenix.so` (Android), `libphoenix.dylib` (iOS) and the desktop libraries. Its constructor runs inside Discord's process and starts the runtime.

## Android: `DT_NEEDED` and `libplm.so`

Android loads an app's native libraries itself, so Rusty rides on one Discord already loads:

1. The patcher renames the guest library's `DT_NEEDED` entry `liblog.so` to `libplm.so` (`crates/patcher/src/host.rs`, `INJECTED`). The name has the same length, so it fits in `.dynstr` without moving anything. From build 358207 the guest is `lib/<abi>/libapp.so`, which `liblibdiscord_wasm_host.so` opens; earlier builds keep it in `liblibdiscord_wasm_host.so` itself.
2. `libplm.so` is Rusty's loader, placed next to the guest in the ABI split. The loader itself needs `liblog.so`, so the guest's log imports stay bound.
3. When the dynamic linker loads the guest, it loads `libplm.so` first and runs its constructor once the guest is mapped and relocated, before any guest thread runs. Hooks that must be in place early (the access gate when the binary wasn't patched on disk, `gate.rs`) go in there.
4. Plugins bundled by the patcher sit beside it as `libplm.plugins.so`; installed plugins live in Rusty's home under the app's files.

## iOS: the dylib and `force_engine`

1. The patched IPA has `Frameworks/libphoenix.dylib`, and the app's executable has a load command for `@executable_path/Frameworks/libphoenix.dylib` (`crates/patcher/src/ios.rs`, `LOADER_PATH`).
2. dyld runs the constructor before `main`. On iOS it first calls `phoenix_runtime_mobile::force_engine()` (`crates/runtime-mobile/src/foundation.rs`): Discord's fat client picks its engine from the `discord_fat_client` user defaults, so the loader sets `launch_client` to `phoenix` and clears `unhealthy_phoenix_launches` before Discord reads them. Without it the app could boot into the React Native client and show "Get Nitro" to switch.
3. The mobile runtime then swaps the dispatch slot in the guest's vtable and the call slot in the host callbacks' vtable (`bridge/ios.rs`) to see every frame.

iOS can't load other native code, which is why `phoenix.native` is Android and Desktop only.

## What the constructor starts

- The **runtime** (`crates/runtime`): reads Rusty's home, the plugins and their choices, the recovery flag, and starts the engines.
- The **mobile runtime**: bridge sinks (`bridge/jni.rs` patches the JNI table on `GuestHost.invoke`/`applyOps` and rebinds `nativeDispatch` on Android), gateway registry hooks, settings and theming.
- Host numbers (modules, methods, events, fields) are read at startup from the installed APK's dex name table or the iOS Swift name table (`host.rs`), not hardcoded.

## Versions

`PHOENIX_VERSION` (`crates/runtime/build.rs`) is the build's UTC commit date and short hash, like `2026.12.13.1452-0e9df12`. The loader carries it as a `phoenix-version:<version>;` marker, which CI reads to name the release.
