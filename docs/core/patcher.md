# Patcher

`crates/patcher` patches Discord's Android split APKs and decrypted iOS IPAs. It is a library, a CLI (`patcher`), and wasm for the site (`crates/patcher-web`). Rusty Manager runs the same patcher on the phone (built for arm64 Android).

## Android

`crates/patcher/src/lib.rs` and its modules:

| Step | Module | What |
| --- | --- | --- |
| Force Phoenix | `dex.rs` | The launcher method that falls back to the React Native client is found by its log string (names are obfuscated per build) and made to return true. Phoenix's host name table is found the same way. |
| Access gate | `host.rs` | The client-access evaluator is the only function referencing the experiment table whose first entry is `{"2026-11-phoenix-app-access", 26}`; it is made to return true. |
| Inject | `host.rs` | The guest's `DT_NEEDED` `liblog.so` becomes `libplm.so` (see [Loader](loader.md)). The loader, the libraries it needs and the plugin bundle go next to the guest in its ABI split. |
| Merge | `manifest.rs`, `arsc.rs`, `zip.rs` | With `--merge`, the splits become one APK: split attributes go, Play Core's `splits.required` turns false, and config splits' `resources.arsc` (density, language) merge into base's. |
| Rename | `manifest.rs` | `--package` changes `package`, provider authorities, `com.discord.*` permissions and task affinities so it installs next to Discord; class names stay. `--label` sets the app name. |
| Icons | `icon.rs`, `icon_aliases.rs` | Discord's adaptive icons keep its white glyph over Rusty's red; bitmap icons (older launchers) become Rusty's; the alternate icons stay. |
| Sign | `sign.rs` | APK Signature Schemes v2 and v3 with `crates/patcher/keys/`. v3 carries the proof of rotation from the key earlier builds used, so installs update in place on Android 9+. Read `crates/patcher/keys/README.md` before touching signing. |

```sh
patcher --merge --package com.discord --label Rusty --loader libphoenix-android-arm64.so --out rusty.apk base.apk split_config.arm64_v8a.apk split_config.xxhdpi.apk
patcher --swap --loader libphoenix.so --out new.apk installed.apk   # replace only the loader
```

The pinned Discord build is `android` in `web/discord.json` (`versionCode`, split URLs and SHA-256s). Rusty Manager downloads exactly those splits and checks them.

## iOS

`crates/patcher/src/ios.rs` patches a **decrypted** IPA:

- `PhoenixFatClient.framework/PhoenixFatClient`: the access evaluator returns true (`mov w0, #1; ret`) and the build-expiry check reports a valid build.
- `main.jsbundle` (Hermes): the Phoenix switch experiment is offered.
- The executable gets a load command for `@executable_path/Frameworks/libphoenix.dylib`, and the loader plus the plugin bundle land in `Frameworks/`.
- `Info.plist`: thinned IPAs' `UISupportedDevices` is handled; icon aliases are patched when present.

Patched files are stored uncompressed and the rest copied byte for byte, so a phone's browser can patch a 230 MB IPA with one file in memory at a time.

Rusty's IPA is then assembled by `scripts/assemble-ipa.py`: it takes a Sunbird-patched IPA, swaps in Rusty's `libphoenix.dylib` from the release, empties the bundled wasm plugins (users install from inside Rusty), and makes Rusty's icon and name the app's own in `Info.plist`.

```sh
python -I scripts/assemble-ipa.py base.ipa libphoenix.dylib Rusty.ipa
```

## Updating for a new Discord build

1. Regenerate the schema: `python scripts/extract-schema.py <apk>` (views, props, host modules, icons).
2. Run the patcher on the new splits; it fails with the anchor it couldn't find.
3. Run `sigscan check` on the new library: every locator must resolve.
4. Test on a phone, then pin the build in `web/discord.json`.
