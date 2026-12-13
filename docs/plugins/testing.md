# Testing and debugging

## Before the phone

```sh
npm run check        # TypeScript against types/phoenix.d.ts
npm run build <name> # bundle, manifest checks, Rusty's scanner
```

`build` fails on what Rusty's install scanner would block, and prints what it would only note. A clean build proves the code compiles; it proves nothing about Discord: test on a device.

## On the phone

1. Install the built `dist/<name>.js` with **Settings > Rusty > Plugins > Advanced > Install from file**. Installing again replaces the installed copy.
2. **Settings > Rusty > Reload Plugins** restarts every plugin (after a setting that needs it, or to start fresh).
3. **Settings > Rusty > Console** shows every plugin's log lines, errors from callbacks, and Rusty's own messages. Look there first when something does nothing.

There is no hot reload on phones: Rusty's phone builds have no debug shell. Desktop Phoenix has one for development (`scripts/dev.ps1` in the Rusty repository).

## The Console prompt

The prompt runs JavaScript in Rusty's runtime with **every** permission. Use it to try a call before you put it in the plugin. It shows an expression's value; for promises, log what they resolve to.

```js
phoenix.platform
Object.keys(phoenix.gateway).filter((name) => name.startsWith("message"))
phoenix.stores.sql("select name from sqlite_master").then((rows) => phoenix.log.info(JSON.stringify(rows)))
phoenix.ui.find({ prefix: "message.actions" }).map((id) => phoenix.ui.node(id)?.accessibilityId)
phoenix.discord.me().then((me) => phoenix.log.info(me?.username))
```

Things typed there act as you: don't send requests that change your account, and don't paste code from people you don't trust.

## When the app breaks

**Settings > Rusty > Enter Recovery Mode**, then close and reopen Discord: that start runs with every plugin off. Turn off or remove the plugin, fix it, and try again. If Discord can't open at all, reinstall Rusty (Android: Rusty Manager; iOS: the IPA).

## Checklist before publishing

- Works on **Android and iOS**: the hosts differ, and something drawn on one can be missing on the other.
- Works after **Reload Plugins**, after turning it off and on, and after a Discord restart.
- Handles missing data: an empty cache right after login, a message without content, a user with no nickname.
- Nothing in the Console you didn't expect; no secrets or message text logged.
- Settings changes apply without a restart (or the setting says it needs one).
- Never test writes against real channels or accounts (friend adds, settings changes, joins, fake messages). Use local messages (`phoenix.messages.addLocal`) and requests that return 404.
