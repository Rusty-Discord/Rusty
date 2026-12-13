# Repositories and publishing

A repository is one JSON index served over `https://`. Users add it under **Settings > Rusty > Plugins**, the gear (**Advanced**) > **Add repository**, by:

- an index URL (`https://example.com/plugins/index.json`; a URL that isn't an index is tried again with `/index.json` added),
- `owner/repo` or `https://github.com/owner/repo`, which stands for `https://github.com/owner/repo/releases/latest/download/external.json`.

Its URL is its identity. Repositories higher in the list win when two serve the same plugin name, and each installed plugin updates only from the repository it came from. Rusty reads two index formats.

## Ways to publish

| Way | Who reviews it | Users add |
| --- | --- | --- |
| [rusty-community-plugins](https://github.com/Rusty-Discord/rusty-community-plugins): open a pull request with your plugin's source | Maintainers, plus CI checks | `Rusty-Discord/rusty-community-plugins` (or `https://rusty-discord.github.io/rusty-community-plugins/index.json`) |
| Your own repository from [rusty-plugin-template](https://github.com/Rusty-Discord/rusty-plugin-template): every push to `main` publishes a release with the bundles and `external.json` | You | `you/your-repo` |
| Any static host serving an index and the files | You | The index URL |

The community repository is the place for plugins meant for everyone: it's reviewed, and its CI checks every submission (see its CONTRIBUTING). Your own repository is for plugins you iterate on fast or don't want reviewed.

## Rusty's format

A JSON array, one entry per plugin:

```json
[
  {
    "name": "hello-world",
    "description": "Says hello when Discord connects",
    "author": "You <123456789012345678> (https://github.com/you \"GitHub\")",
    "contributors": ["Someone Else <876543210987654321>"],
    "version": "0.1.0",
    "url": "hello-world.wasm",
    "sha256": "c960e5c37ad83710735d7f983c1a562303999314c91382d1f88ad763b997856b",
    "platform": "mobile",
    "warning": "Shown before installing"
  }
]
```

| Field | Meaning |
| --- | --- |
| `name` | The plugin's file name: letters, digits, `-` and `_`, at most 64. |
| `url` | Absolute, or relative to the index. Without it, `<name>.js` or `<name>.wasm` beside the index. |
| `sha256` | The download must match it, or Rusty refuses it. Always set it. |
| `format` | `js` or `wasm`. Guessed from `url` when missing. |
| `author`, `contributors` | See [Authors](#authors). |
| `version` | Shown on Browse. |

### Newer Rusty builds

Rusty builds after the plugin-repos change (branch `claude/plugin-repos-8b0556`, not on `main` yet) also read:

- an index object, `{ "name": "My Repository", "description": "...", "plugins": [ ...entries ] }`, whose `name` is what Rusty calls the repository;
- per entry, Valenced-style `channels` (`{ "latest": "1.1.0", "beta": "1.2.0-beta.1" }`) pointing at `versions` (`{ "1.1.0": { "url": "...", "sha256": "..." } }`), so users can pick a channel or hold a version;
- per entry, `"type": "theme"` (or a `theme` tag) for theme plugins, which Browse lists with themes.

Older builds read only the array, so keep serving an array until everyone has updated. Those builds also add the community repository by default.

## Valenced's format

Rusty also reads a Valenced repository's `index.json`, so one repository can serve both mods' users:

```jsonc
{
  "format": 1,
  "name": "My Repository",
  "plugins": {
    "dev.you.hello-world": {
      "name": "Hello World",
      "description": "Says hello when Discord connects",
      "author": "You <123456789012345678>",
      "contributors": ["Someone Else <876543210987654321>"],
      "channels": { "latest": "1.1.0" },
      "versions": {
        "1.1.0": { "url": "pool/dev.you.hello-world@1.1.0.zip", "sha256": "..." },
        "1.0.0": { "url": "pool/dev.you.hello-world@1.0.0.zip", "sha256": "..." }
      }
    }
  }
}
```

- The plugin's file name is its `name` in kebab case (`hello-world`).
- Browse installs the version `channels.latest` points to, else the newest one without a pre-release label.
- Every listed version shows under **Versions** on the plugin's Browse sheet. Installing an older one keeps the plugin at that version until the user lets it update again; installing the latest one resumes updates.
- Artifacts are `.zip` files. Rusty unpacks the script `manifest.json`'s `dist.script` names (else an `index`/`plugin`/`main` script, else the only `.js` or `.wasm`), and compares updates by that script, not by the zip.
- A Valenced plugin's script is React Native code, which doesn't run on Rusty. Serve a Rusty build of the plugin in the zip (see [Porting with AI](porting-with-ai.md)).

## Authors

`author` and each `contributors` entry use Valenced's contributor format:

```
Name <DISCORD_ID> <ANOTHER_ID> (https://link "Label") (mailto:you@example.com)
```

- Discord IDs come before the first link. Links start with `https://`, `http://` or `mailto:`, with an optional quoted label.
- A plain `"Name"` is valid. A string that doesn't follow the format shows as plain text.
- On the plugin's sheet, the authors line opens a sheet with each person's Discord profiles and links, at most 5 of each.

## Publishing checklist

1. Build the plugin (`.js` from `bundle-plugins.ts`, or `.wasm` from `plugin-pack`).
2. Put it next to the index, or in a release.
3. Write its entry with the `sha256` of the exact file you serve.
4. Never reuse or lower a version number: updates compare the served file with the installed one.
5. Install it from Browse on Android and on iOS before announcing it.
