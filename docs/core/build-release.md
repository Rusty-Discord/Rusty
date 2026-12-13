# Build, CI and releases

## Building locally

[AGENTS.md](../../AGENTS.md) has the full setup (Nix on Linux, the Windows toolchain, iOS on macOS). The short version:

```sh
# Android loader (arm64)
cargo ndk -t arm64-v8a -P 28 --link-builtins build --release -p phoenix-loader
# iOS loader (macOS with Xcode)
cargo build --release --target aarch64-apple-ios -p phoenix-loader
# Patcher CLI
cargo build --release -p patcher
# Host tests
cargo test -p phoenix-ui-mobile -p phoenix-wire
```

Rust is edition 2024 with 3-space indentation (`.rustfmt.toml`; run nightly rustfmt on touched files only). Workspace lints are clippy pedantic and nursery.

## CI (`.github/workflows/build.yml`)

Every push to `main` or `beta` (and a manual run) builds three jobs:

| Job | Output |
| --- | --- |
| `ios` (macOS) | `libphoenix.dylib` for `aarch64-apple-ios`, ad-hoc signed |
| `android` | `libphoenix.so` for `arm64-v8a` with `cargo ndk` |
| `patcher` | `patcher.exe` (Windows) |

Then `release` publishes them, only for `main` and `beta`:

- `libphoenix.dylib`, `libphoenix-android-arm64.so`, `rusty-patcher.exe`;
- `version.json` (`{"loader": "<version>", ...}`, the version read from the loader's marker) and `plugins-index.json`;
- `discord.json`, a copy of `web/discord.json` (the pinned Discord builds).

The release is tagged `v<loader version>`, which every commit makes unique.

## Channels

| Branch | Release | Who gets it |
| --- | --- | --- |
| `main` | stable, marked **latest** | everyone: the in-app updater and Rusty Manager read `releases/latest` |
| `beta` | **prerelease**, never latest | Rusty Manager with **Beta builds** on |
| anything else | no release; artifacts on the run | testers (`gh workflow run build.yml --ref <branch>`) |

So a change reaches users when it is merged to `main`; to let beta testers try it first, push it to `beta`.

## The iOS IPA

CI builds the dylib; the IPA is assembled from a decrypted, Sunbird-patched Discord IPA with `scripts/assemble-ipa.py` and posted in the IPA channel of Rusty's Discord server (not on GitHub).

## Rusty Manager

The manager (https://github.com/Rusty-Discord/rusty-manager) builds the patcher from the latest Rusty release tag for arm64 Android and bundles it, so a change to the patcher's CLI or merge format needs a new manager build. Its own releases are made from its repository's workflow.

## Pinning a new Discord build

1. Check the new build: schema (`scripts/extract-schema.py`), patcher run, `sigscan check`, a device test.
2. Update `android` in `web/discord.json` (`versionCode`, `versionName`, split URLs, sizes and SHA-256s).
3. Merge to `main`: the next release carries the new `discord.json`, and the manager installs that build with it.
