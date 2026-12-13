# The plugin template

https://github.com/Rusty-Discord/rusty-plugin-template is the starting point for script plugins. Press **Use this template**, or:

```sh
gh repo create my-plugins --template Rusty-Discord/rusty-plugin-template --public --clone
cd my-plugins && npm install
```

## Layout

```text
plugins/<name>/manifest.ts   description, version, author, contributors, permissions, platform, type
plugins/<name>/src/index.ts  the plugin (.tsx works too, with JSX compiled to phoenix.ui.h)
types/phoenix.d.ts           the API types, a copy of Rusty's crates/runtime/phoenix.d.ts
types/manifest-extra.d.ts    contributors and type, which the build writes into the index
build.mjs                    the build
tsconfig.json                strict TypeScript over plugins/ and types/
.github/workflows/build.yml  CI and publishing
```

## Scripts

| Command | What it does |
| --- | --- |
| `npm run check` | `tsc` over every plugin, with JSX set to `phoenix.ui.h`. |
| `npm run build` | Builds every plugin. |
| `npm run build <name> [<name>...]` | Builds only those. |

## What `build.mjs` does

1. Finds every `plugins/<name>/` with a `manifest.ts`, and its entry (`src/index.ts`, `.tsx`, `.js` or `.jsx`).
2. Compiles the manifest with esbuild and checks it: the name (letters, digits, `-`, `_`, at most 64), a one-line `description`, `version` as `MAJOR.MINOR.PATCH`, `author`, known `permissions` and `platform` values, `enabled` only `false`, `type` only `"theme"`.
3. Bundles the entry with esbuild (IIFE, ES2023) and writes the manifest as the `// @` lines at the top, the same banner Rusty's own bundler writes.
4. Runs Rusty's install scanner on the bundle: anything it would block fails the build; what it only notes is printed.
5. Writes `dist/<name>.js`, and `dist/index.json` and `dist/external.json` (the same array) with each plugin's `name`, `description`, `author`, `contributors`, `version`, `url`, `sha256`, `platform`, `warning` and `type`.

`build.mjs` exports `scan`, `discover`, `loadManifest`, `checkManifest`, `buildOne` and `buildAll` for scripts of your own (the community repository's `validate.mjs` uses them).

## CI and publishing

`.github/workflows/build.yml` runs `npm ci`, `npm run check` and `npm run build` on every push and pull request and uploads `dist/` as an artifact. On a push to `main` it also publishes the `plugins` release with every bundle and `external.json`, deleting assets of plugins that no longer exist. Users add the repository as `owner/repo`, which Rusty reads as `releases/latest/download/external.json`.

## Keeping it current

- `types/phoenix.d.ts` is a copy: when Rusty adds API, copy the new `crates/runtime/phoenix.d.ts` over it.
- Raise `version` in a plugin's manifest whenever it changes.
