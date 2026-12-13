# Commands: `phoenix.commands`

No permission needed. Where: all.

```ts
register(options: {
  name: string;
  description?: string;
  icon?: Icon;
  options?: CommandOption[];
  execute(args: string, ctx: CommandContext): string | { content: string } | void | Promise<unknown>;
}): Remover;
list(): { name: string; description: string; plugin: string }[];

interface CommandOption {
  name: string; // lowercase, no spaces, at most 32 characters
  description?: string;
  type?: "text" | "integer" | "number" | "boolean" | "user" | "channel" | "role"; // text by default
  required?: boolean; // required options come first
}
interface CommandContext extends UiContext { options?: Record<string, string | number | boolean> }
```

Slash commands typed in the message box. Matching commands are listed first in Discord's `/` suggestions, and picking one fills in `/name `. Desktop lists them as a Sunbird app's commands with their options.

- `execute` runs when `/name ...` is sent. `args` is the text after the name; `ctx.options` has the declared options by name (numbers and booleans as themselves, users, channels and roles as id strings).
- Return text (or `{ content }`) to **send it as your message**; return nothing to send nothing. `ctx.reply(text)` shows text only to you, as a local message.
- On phones, options come from the words after the name: a `"quoted run"` is one word, and a last `text` option takes the rest of the line. Values that don't fit show why instead of running.

```ts
phoenix.commands.register({
  name: "roll",
  description: "Rolls a die",
  options: [{ name: "sides", type: "integer", description: "Sides, 6 by default" }],
  execute(_args, ctx) {
    const sides = Number(ctx.options?.sides ?? 6);
    return `🎲 ${1 + Math.floor(Math.random() * sides)} (d${sides})`;
  },
});

phoenix.commands.register({
  name: "id",
  description: "Shows the channel's id only to you",
  execute: (_args, ctx) => void ctx.reply(`Channel: ${ctx.channelId}`),
});
```

Pitfalls: returned text is sent as the user, so only return text the user asked to send; never send in a loop or on a timer. Async `execute` sends nothing: use `ctx.reply` for results that come later.
