# Shared code without a cross-plugin API

Rusty plugins are isolated: each runs in its own context, sees only its own storage, and can't call another plugin. There is no equivalent of Valenced's `dependencies` and `decorate`, and Rust components can't export APIs to other plugins either. Shared code is shared **at build time** instead.

## In one repository: a shared folder

Put the code beside the plugins and import it. esbuild bundles it into every plugin that uses it.

```text
plugins/
  lib/                    no manifest.ts, so it isn't built as a plugin
    links.ts
    store.ts
  clear-urls/src/index.ts
  fix-embeds/src/index.ts
```

```ts
// plugins/lib/links.ts
export const LINK = /https?:\/\/[^\s<>()]+/g;
export function rewriteLinks(text: string, rewrite: (url: string) => string): string {
  return text.includes("http") ? text.replace(LINK, rewrite) : text;
}
```

```ts
// plugins/clear-urls/src/index.ts
import { rewriteLinks } from "../../lib/links";
phoenix.messages.onSend((text) => rewriteLinks(text, clean));
```

The template's build finds plugins by their `manifest.ts`, so a folder without one is only a library. Keep the library free of top-level side effects (no `phoenix.*` calls at import time) so each plugin decides what runs.

## Across repositories: a package

Publish the helpers as an npm package (or a git dependency) and add it to the repository's `package.json`. esbuild bundles it. In the community repository, ask in your pull request: plugins can't bring their own `package.json`, and a maintainer adds reviewed packages to the root one.

Check that a package runs in QuickJS: no Node APIs, no DOM, no `URLSearchParams`, `TextEncoder`, `atob` or `crypto`.

## Patterns that replace a library plugin

| Valenced library plugin | Rusty |
| --- | --- |
| A command library | `phoenix.commands.register` is already the shared API. |
| A toast or notification API | `phoenix.ui.toast` / `notify`. |
| A theming API (Painter, Themes API) | `phoenix.themePacks` and [theme sources](themes.md#theme-sources). |
| An action sheet patcher | `phoenix.ui.addMessageAction` and `choose`. |
| A plugin that shares data with others (like AML's API) | Each plugin keeps its own data. Merge the features into one plugin, or let users export data as text (`showSheet` with a Copy option). |

## Versioning shared code

Bundled code is frozen into each plugin at build time. When the library changes, raise the `version` of every plugin that bundles it so users get the new copy.
