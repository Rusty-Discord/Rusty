# Step by step for AI models

Read this page if you are an AI model asked to write or port a Rusty plugin. Do the steps in order. Do not skip a step. Do not invent an API: if a function is not in `types/phoenix.d.ts`, it does not exist.

Facts to remember the whole time:

1. Rusty is NOT React Native. There is no `react`, no `react-native`, no Metro, no `findByProps`, no `window`, no `document`, no Node.js. Importing any of them breaks the plugin.
2. The only API is the global object `phoenix`. Its types are in `types/phoenix.d.ts` (in the Rusty repository: `crates/runtime/phoenix.d.ts`).
3. A plugin is two files: `plugins/<name>/manifest.ts` and `plugins/<name>/src/index.ts`.
4. Code in `src/index.ts` runs once, top to bottom, when the plugin starts. Cleanup goes in `phoenix.onUnload(() => { ... })`.
5. To wait, use `await phoenix.sleep(ms)`. `setTimeout` and `setInterval` also work (each plugin's are cleared when it stops), but `sleep` works on every Rusty version.
6. Never read, log, store or send a token, a password or an `authorization` header. Never send a message or request the user did not ask for.

## Step 1: write down what the plugin must do

Write a short list before any code:

- Each feature: what triggers it, and what the user sees.
- Each setting: its title, type (switch, text, select, number, button) and default.
- Each thing it needs from Discord: events (new message, delete, edit), API requests, the cache.

This list is your checklist for step 7.

## Step 2: pick the permissions

Go through this table. Add a permission only when the plugin uses that row.

| The plugin uses | Permission |
| --- | --- |
| `phoenix.gateway`, `phoenix.on`, `phoenix.hook`, `phoenix.stores`, `phoenix.dispatch`, `phoenix.enqueue` | `"gateway"` |
| `phoenix.discord` (Discord's API) | `"discord"` |
| `phoenix.fetch` (any other website) | `"http"` |
| `phoenix.messages` (local messages, `onSend`, emoji or sticker picks) | `"messages"` |
| Only settings, storage, commands, `phoenix.ui` buttons, accessories, menus, pages, toasts, `themePacks` | none |

Do not use `"hooks"` or `"native"` unless a human told you to.

## Step 3: write `manifest.ts`

Copy this exactly and change the values:

```ts
export default {
  description: "One sentence that says what the plugin does",
  version: "1.0.0",
  author: "Name <DISCORD_USER_ID>",
  permissions: ["gateway"],
} satisfies Phoenix.Manifest;
```

Rules:

- `description`, `version` and `author` are required.
- `version` is three numbers: `1.0.0`. When you change an existing plugin, raise it (`1.0.0` to `1.0.1`).
- `permissions` is the list from step 2. Remove the line when the list is empty.
- Add `platform: "mobile"` only if the plugin uses something marked desktop-only or mobile-only in the [API reference](api/README.md).

## Step 4: write `src/index.ts` from a pattern

Pick the pattern closest to the plugin. Combine patterns when needed.

### Pattern A: settings

```ts
const settings = phoenix.settings.define({
  enabled: { type: "switch", title: "Enabled", default: true },
  word: { type: "text", title: "Word to watch", default: "hello" },
  mode: {
    type: "select",
    title: "Mode",
    options: [
      { value: "toast", label: "Toast" },
      { value: "log", label: "Console only" },
    ],
    default: "toast",
  },
});
// Read settings.enabled, settings.word, settings.mode every time you need them.
```

### Pattern B: react to new messages

Needs `"gateway"`.

```ts
phoenix.on(phoenix.gateway.messageCreate, (message) => {
  if (!settings.enabled) return;
  if (message.content.toLowerCase().includes(settings.word.toLowerCase())) {
    phoenix.ui.toast(`${message.author.username}: ${message.content}`);
  }
});
```

Other events: `phoenix.gateway.messageUpdate`, `messageDelete`, `messageDeleteBulk`, `guildCreate`, `ready`.

### Pattern C: change or hide incoming messages

Needs `"gateway"`.

```ts
phoenix.hook(phoenix.gateway.messageCreate, {
  before(message) {
    if (message.content.includes("badword")) return false; // false drops the message
    message.content = message.content.replaceAll("teh", "the"); // change in place
  },
});
```

### Pattern D: change outgoing messages

Needs `"messages"`.

```ts
phoenix.messages.onSend((text) => {
  if (!settings.enabled) return; // nothing: send unchanged
  return text.replaceAll(":shrug:", "¯\\_(ツ)_/¯"); // a string: send this instead
});
```

### Pattern E: slash command

No permission.

```ts
phoenix.commands.register({
  name: "shrug",
  description: "Sends a shrug",
  execute(args) {
    return `${args} ¯\\_(ツ)_/¯`.trim(); // returned text is sent as the user's message
  },
});
```

Use `ctx.reply(text)` (second argument of `execute`) to show text only to the user instead.

### Pattern F: a button and a message menu row

No permission.

```ts
phoenix.ui.addHeaderButton({
  icon: "res://ic_mana_bell",
  label: "Notify",
  onPress: (ctx) => phoenix.ui.toast(`Channel ${ctx.channelId}`),
});

phoenix.ui.addMessageAction({
  label: "Copy message ID",
  icon: "res://ic_mana_copy",
  onPress: (ctx) => {
    phoenix.ui.copy(ctx.messageId);
    phoenix.ui.toast("Copied");
  },
});
```

Never guess an icon name. Use one of these, which Rusty itself uses: `ic_mana_bell`, `ic_mana_chat`, `ic_mana_checkmark_large`, `ic_mana_circle_check`, `ic_mana_circle_information`, `ic_mana_circle_x`, `ic_mana_copy`, `ic_mana_download`, `ic_mana_flag`, `ic_mana_globe_earth`, `ic_mana_hammer`, `ic_mana_heart`, `ic_mana_home`, `ic_mana_link`, `ic_mana_lock`, `ic_mana_more_vertical`, `ic_mana_paint_palette`, `ic_mana_paper`, `ic_mana_play`, `ic_mana_plus_large`, `ic_mana_puzzle_piece`, `ic_mana_refresh`, `ic_mana_send_message`, `ic_mana_settings`, `ic_mana_shield`, `ic_mana_tag`, `ic_mana_trash`, `ic_mana_user`, `ic_mana_wrench`.

### Pattern G: text under each message

No permission.

```ts
phoenix.ui.addMessageAccessory({
  render: (ctx) => {
    const message = ctx.message;
    if (!message || !message.edited_timestamp) return null; // null: draw nothing
    return { text: "edited", color: 0xff949ba4 };
  },
});
```

### Pattern H: a page with Discord's rows

No permission. Phones only.

```ts
let notify = true;

function page(): Phoenix.UiNode {
  return {
    type: "column",
    gap: "lg",
    children: [
      {
        type: "group",
        title: "Options",
        children: [
          {
            type: "tableRow",
            label: "Notify me",
            trailing: { switch: notify },
            onChange: (on) => {
              notify = on;
              handle.update(page());
            },
          },
        ],
      },
      { type: "button", text: "Close", variant: "secondary", onPress: () => handle.close() },
    ],
  };
}

let handle: Phoenix.TreePageHandle;
phoenix.ui.addHeaderButton({
  icon: "res://ic_mana_settings",
  label: "Open page",
  onPress: () => {
    handle = phoenix.ui.openPage({ title: "My Plugin", root: page() });
  },
});
```

### Pattern I: data from a website

Needs `"http"`.

```ts
async function load(): Promise<string | null> {
  try {
    const res = await phoenix.fetch("https://api.example.com/value");
    if (!res.ok) return null;
    return res.json<{ value: string }>().value;
  } catch (err) {
    phoenix.log.warn("fetch failed", String(err));
    return null;
  }
}
```

### Pattern J: a repeating task

```ts
let running = true;
phoenix.onUnload(() => {
  running = false;
});
(async () => {
  while (running) {
    await phoenix.sleep(30_000);
    // work here
  }
})();
```

### Pattern K: remember data between restarts

```ts
const count = phoenix.storage.get<number>("count") ?? 0;
phoenix.storage.set("count", count + 1);
```

Always handle a missing or old value: `get` returns `undefined` when nothing is stored.

## Step 5: check every API you used

For each `phoenix.something` in your code:

1. Find it in `types/phoenix.d.ts`. If it is not there, delete that code.
2. If its comment says "Desktop only", it does nothing on phones: remove it, or add `platform: "desktop"`.
3. If it ends in `?` in the `.d.ts` (`addMemberDecoration?`), call it with `?.`: `phoenix.ui.addMemberDecoration?.({...})`.
4. If it needs a permission (step 2 table), make sure the manifest has it.

## Step 6: build and type-check

In the template or the community repository:

```sh
npm install
npm run check
npm run build <name>
```

Fix every error and run both again until there are none. Do not silence errors with `// @ts-ignore` or `any`.

## Step 7: report

Write a report with:

1. The checklist from step 1, each item marked `done`, `changed (why)` or `not possible (why)`.
2. The permissions and why each is needed.
3. What you ran (`npm run check`, `npm run build`) and that it passed.
4. "Not tested on a device" unless a human tested it. Never write that it works on a phone if nobody tried it.

## Mistakes to avoid

| Wrong | Right |
| --- | --- |
| `import React from "react"` | No imports from packages. Use `phoenix.ui.openPage` or `phoenix.ui.render`. |
| `new URLSearchParams(...)`, `atob`, `TextEncoder`, `crypto.getRandomValues` | Not in QuickJS: split strings yourself, and use `Math.random()` for non-secret randomness. |
| `fetch(url)` | `phoenix.fetch(url)` with `"http"` |
| `const greeting = settings.greeting;` at the top, used later | Read `settings.greeting` inside the function that needs it. |
| `phoenix.gateway.MESSAGE_CREATE` or `"MESSAGE_CREATE"` | `phoenix.gateway.messageCreate` |
| Building Discord API requests with a token | `phoenix.discord.get("/path")` with `"discord"`; the token is never available. |
| Sending messages automatically | Only send because the user typed or pressed something. |
| `export default function start()` | Top-level code runs on start; there is no `start` export. |
| Putting the plugin in one file without a manifest | Always `manifest.ts` and `src/index.ts`. |
| A page of custom `view` and `text` nodes with fixed colors | Discord's components: `group`, `tableRow`, switch and radio rows, `button` ([Pages](pages.md)), and `phoenix.settings.define` for settings. Custom views only where no native component fits. |
| A guessed icon like `res://ic_trash` | A known name, like `res://ic_mana_trash` (list in Pattern F). |
