# Getting started

This page takes you from nothing to a plugin running on your phone. It uses the [plugin template](https://github.com/Rusty-Discord/rusty-plugin-template), which needs only Node.js. Building inside the Rusty repository works too, see [Inside the Rusty repository](#inside-the-rusty-repository).

## What you need

- Node.js 20.11 or newer (`node --version`).
- Git.
- A phone with Rusty installed (Android or iOS).
- For the fast reload loop on Android: `adb` (Android platform-tools) and USB debugging on.
- An editor with TypeScript support (VS Code works out of the box with the template's `tsconfig.json`).

## 1. Make your repository from the template

On GitHub, open https://github.com/Rusty-Discord/rusty-plugin-template and press **Use this template**, or:

```sh
gh repo create my-rusty-plugins --template Rusty-Discord/rusty-plugin-template --public --clone
cd my-rusty-plugins
npm install
```

The template holds one plugin and everything to build it:

```text
my-rusty-plugins/
  plugins/
    hello-rusty/
      manifest.ts        what the plugin is: description, version, author, permissions
      src/index.ts       the code, run once when the plugin starts
  types/phoenix.d.ts     the `phoenix` API types, copied from Rusty
  build.mjs              bundles every plugin to dist/<name>.js and writes dist/index.json
  tsconfig.json
  package.json
  .github/workflows/     builds on every push and publishes a release with external.json
```

One repository can hold any number of plugins: one folder each under `plugins/`. The folder name is the plugin's name: lowercase letters, digits, `-` and `_`, at most 64 characters.

## 2. Read the plugin

`plugins/hello-rusty/manifest.ts` exports the plugin's manifest. The build writes it as the `// @` lines that open the bundle, which Rusty reads without running the plugin:

```ts
export default {
  description: "Says hello when Discord connects, and adds /hello",
  version: "1.0.0",
  author: "You <123456789012345678> (https://github.com/you \"GitHub\")",
  permissions: ["gateway"],
} satisfies Phoenix.Manifest;
```

Every field is in [Manifest and permissions](manifest.md).

`plugins/hello-rusty/src/index.ts` runs once when the plugin starts. There is no `start`/`stop` pair: the file's top level is the start, and `phoenix.onUnload` is the stop.

```ts
const settings = phoenix.settings.define({
  greeting: { type: "text", title: "Greeting", default: "Hello from Rusty" },
  toast: { type: "switch", title: "Show a toast on connect", default: true },
});

phoenix.on(phoenix.gateway.ready, (ready) => {
  phoenix.log.info(`${settings.greeting}, ${ready.user.username}`);
  if (settings.toast) phoenix.ui.toast(settings.greeting);
});

phoenix.commands.register({
  name: "hello",
  description: "Shows the greeting only to you",
  execute: (_args, ctx) => {
    ctx.reply(settings.greeting);
  },
});

phoenix.onUnload(() => phoenix.log.info("bye"));
```

## 3. Build

```sh
npm run build          # every plugin
npm run build hello-rusty
npm run check          # type-check against types/phoenix.d.ts
```

`dist/hello-rusty.js` is the plugin. `dist/index.json` lists every built plugin with its SHA-256, in the format Rusty's repositories use (see [Repositories](repositories.md)).

## 4. Put it on the phone

Pick one:

- **From a file**: copy `dist/hello-rusty.js` to the phone, then **Settings > Rusty > Plugins**, the gear (**Advanced**) > **Install from file**.
- **From a link**: push to GitHub. The template's workflow publishes a release with the bundles and `external.json`, so in **Advanced > Add repository** you type `you/my-rusty-plugins` and install from **Browse**.

Turn the plugin on, then open **Settings > Rusty > Console** to read its log lines.

## 5. The edit loop

1. Change the code, then `npm run check` and `npm run build <name>`.
2. Put the new `dist/<name>.js` on the phone and install it again (**Advanced > Install from file**). It replaces the installed copy and starts the new one. Or push to your repository made from the template: its release updates, and Rusty offers the new version on Browse (raise `version` each time).
3. Read **Settings > Rusty > Console**. Its prompt runs JavaScript with every permission, which is the quickest way to try a call before you put it in a plugin (it shows an expression's value; log what a promise resolves to):

   ```js
   phoenix.platform
   Object.keys(phoenix.gateway).length
   phoenix.stores.sql("select name from sqlite_master where type = 'table'").then((rows) => phoenix.log.info(JSON.stringify(rows)))
   ```

**Settings > Rusty > Reload Plugins** restarts every plugin without reinstalling.

There is no hot reload on phones: Rusty's phone builds have no debug shell (the old Developer Mode switch on `127.0.0.1:4242` is gone, and a shell left on by an older build is turned off at launch), so `adb forward`, `PUT /plugins/<name>` and `POST /eval` no longer work there. Desktop Phoenix still has the shell for development, see `scripts/dev.ps1` in the Rusty repository.

## Rules of the runtime

- QuickJS runs plugins (ES2023). There is no DOM, no `window`, no Node APIs, and none of these web globals: `URLSearchParams`, `URL` parsing helpers beyond the language, `TextEncoder`/`TextDecoder`, `atob`/`btoa`, `structuredClone`, `crypto`. Check a global in the Console prompt before you use it.
- Timers: `setTimeout`, `setInterval`, `clearTimeout` and `clearInterval` exist per plugin and are cleared when it unloads. `await phoenix.sleep(ms)` reads better in async code and also works on Rusty builds older than the timers.
- `fetch` is `phoenix.fetch` and needs the `http` permission. Discord's API is `phoenix.discord` and needs `discord`.
- Read settings when you need them (`settings.greeting`), never copy them at startup: the user can change them at any time.
- Callbacks run off Discord's UI thread, so what you draw lands a moment after the screen it belongs to.
- A plugin that throws at the top level fails to start: the error is in the console.

## Inside the Rusty repository

Rusty's own plugins live in `plugins/<name>/` of https://github.com/Rusty-Discord/Rusty with the same `manifest.ts` and `src/index.ts`. The repository's bundler builds them:

```sh
node web/tools/bundle-plugins.ts --out dist hello-rusty      # esbuild on PATH, or ESBUILD=path/to/esbuild
```

On Windows, `.\scripts\dev.ps1 -HotReload hello-rusty` builds and hot-reloads a plugin over adb, `-Logs` shows the console and `-Eval "<js>"` runs a snippet. Plugins in the repository type-check with `plugins/tsconfig.json`.

## A component plugin instead

A Rust plugin is a crate in the Rusty repository's `plugins/` workspace, built by the same bundler into `dist/<name>.wasm`. See [Component plugins](component-plugins.md).

## Next

- [API reference](api-reference.md) for everything `phoenix` has.
- [Settings](settings.md) and [Pages](pages.md) for UI.
- [Repositories and publishing](repositories.md) to share it, and the [community repository](https://github.com/Rusty-Discord/rusty-community-plugins) to list it for everyone.
