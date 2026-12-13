# Contributing

The rules for code changes are in [CONTRIBUTING.md](../../CONTRIBUTING.md) and [AGENTS.md](../../AGENTS.md); this page is the short path.

1. Read [AGENTS.md](../../AGENTS.md): the crates, the build and debug loops, signing, privacy and style rules.
2. Open an issue first for anything large, or for API a plugin needs (so it grows for every plugin, not one).
3. Branch from `main`, make the change, keep clippy clean on every target it touches, and run `cargo test` for the host crates.
4. **Test on a device** for anything touching the bridge, hooks or UI, and say in the pull request what you tested on which phone. A clean build doesn't exercise them.
5. Commit subjects read `area: lowercase imperative` (`runtime: add select settings`); a body explains why.
6. Open a pull request against `main` on https://github.com/Rusty-Discord/Rusty. It merges once reviewed and its branch builds. Merged changes ship in the next stable release; maintainers may push them to `beta` first.

Never include tokens, message content or private account details in commits, logs or screenshots, and never send account-changing requests to test something.

## Plugins

Plugins don't need a change to Rusty: publish them in [rusty-community-plugins](https://github.com/Rusty-Discord/rusty-community-plugins) or your own repository ([Publishing](../plugins/publishing.md)).

## Docs

Docs live in `docs/` (Markdown). After changing them, regenerate the LLM files:

```sh
python -I scripts/llms.py
```
