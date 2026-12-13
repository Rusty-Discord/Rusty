# Publishing

Three ways, from most reviewed to least:

| Way | Users add |
| --- | --- |
| A pull request to [rusty-community-plugins](https://github.com/Rusty-Discord/rusty-community-plugins) | Nothing: every Rusty install starts with it. |
| Your own repository from the [template](template.md): every push to `main` publishes a release with the bundles and `external.json` | `you/your-repo` under **Advanced > Add repository** |
| Any static host serving an index and the files | the index URL |

## The community repository

1. Fork https://github.com/Rusty-Discord/rusty-community-plugins and add `plugins/<name>/` with `manifest.ts`, `src/index.ts` and, optionally, a `README.md`. The layout is the template's, so a plugin moves over as a copy.
2. Run `npm ci`, `npm run check`, `npm run build <name>` and `node scripts/validate.mjs --base origin/main`.
3. Install `dist/<name>.js` on Android and iOS and test it ([Testing](testing.md)).
4. Open a pull request and fill in its template: what it does, each permission and why, where you tested it.
5. CI (**Validate**) type-checks, builds every plugin, runs Rusty's scanner, checks the manifest, refuses a changed plugin whose `version` isn't higher than the published one, and refuses minified lines, binaries and per-plugin `package.json`. The built files are attached to the run for reviewers.
6. A maintainer reviews the code and the permissions. After the merge, **Publish** builds everything, serves it on GitHub Pages, refreshes the `plugins` release and the root `index.json`, and updates the README's table.

To update a plugin, change its files and raise `version`. Rules (no self-bots, no credentials, readable source, least permissions, credit for ports) are in the repository's CONTRIBUTING.

Rust/WebAssembly plugins aren't built there: send them to the Rusty repository, or publish them from your own repository.

## Index fields that matter

The full format is in [Repositories](repositories.md). For publishers:

- `version` on every entry, raised on every release. Rusty offers updates by comparing it.
- `sha256` of the exact file you serve; Rusty refuses a mismatch.
- `"type": "theme"` for a theme plugin, so **Themes > Manage theme plugins > +** lists it. In the template and the community repository, set `type: "theme"` in `manifest.ts` and the build writes it.
- `channels` and `versions` to serve more than one version:

```json
{
  "name": "my-plugin",
  "description": "...",
  "version": "1.1.0",
  "url": "my-plugin.js",
  "sha256": "...",
  "versions": {
    "1.2.0-beta.1": { "url": "beta/my-plugin.js", "sha256": "..." },
    "1.0.0": { "url": "old/my-plugin-1.0.0.js", "sha256": "..." }
  },
  "channels": { "latest": "1.1.0", "beta": "1.2.0-beta.1" }
}
```

Users then pick **Follow a channel** or **Stay on a version** on the plugin's sheet. The template and community builds write one version per plugin; add `versions` and `channels` yourself on your own host to serve more.

## Before you announce it

- Tested on Android and iOS, and the description says if it is mobile-only or does nothing on one of them.
- The README (or description) says which services it talks to.
- Credits: a port names the original authors and keeps their license.
