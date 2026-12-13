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

## 5. The fast loop (Android)

Rusty's debug shell takes a new build of a plugin and reloads it in well under a second, without reinstalling anything.

1. On the phone: **Settings > Rusty > Developer Mode** on. It opens a debug shell on the phone's `127.0.0.1:4242`. Turn it off when you're done: anything on the phone's loopback can use it.
2. With the phone on USB: `adb forward tcp:4242 tcp:4242`.
3. After each change: `npm run reload hello-rusty`. It builds the plugin and sends it to `PUT /plugins/hello-rusty`.

`npm run logs` prints the console (`GET /logs`). The same shell answers `POST /eval` with JavaScript to try a call before you put it in the plugin:

```sh
curl -s -X POST --data 'phoenix.platform' http://127.0.0.1:4242/eval
```

On iOS there is no `adb forward`: install from a file or a repository, and reload with **Settings > Rusty > Reload Plugins**.

## Rules of the runtime

- QuickJS runs plugins (ES2023). There is no DOM, no `window`, no `URLSearchParams`, and no Node APIs. Wait with `await phoenix.sleep(ms)`: it works on every Rusty version (`setTimeout`/`setInterval` arrive with newer builds, see the [API reference](api-reference.md#core)). Check a web global in the debug shell before you use it.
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
