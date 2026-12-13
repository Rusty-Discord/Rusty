# Stores: `phoenix.stores.sql`

Needs `gateway`. Where: all.

```ts
sql<Row = Record<string, unknown>>(query: string, ...args: unknown[]): Promise<Row[]>
```

Read-only SQL over Phoenix's own cache (`files/store/<account>/cache.sqlite`), at most 10000 rows. Arguments bind to `?` as text.

## Tables

Rows are a key `k` and a JSON value `v` (a blob: read it with `CAST(v AS TEXT)`). Ids in keys are zero-padded to 20 digits.

| Table | Key | Holds |
| --- | --- | --- |
| `users` | `<user>` | users (`username`, `global_name`, `avatar`, ...) |
| `members` | `<guild>:<user>` | guild members (`nick`, `roles`, `communication_disabled_until`, ...) |
| `channels` | `<guild>:<channel>`, guild `0` for DMs | channels (`name`, `nsfw`, ...) |
| `messages` | `<channel>:<message>` | cached messages |
| `guilds` | `<guild>` | guilds (`name`, or `properties.name` on some builds) |
| `meta` | names | `me` (the signed-in user), `selected` (the open channel) |

Tables and fields change with Discord builds: list them in the Console prompt with `phoenix.stores.sql("select name from sqlite_master").then((r) => phoenix.log.info(JSON.stringify(r)))`.

```ts
const pad = (id: string) => id.padStart(20, "0");
const field = (path: string) => `json_extract(CAST(v AS TEXT), '$.${path}')`;

async function username(userId: string): Promise<string | undefined> {
  const rows = await phoenix.stores.sql<{ name: string | null }>(
    `SELECT ${field("username")} AS name FROM users WHERE k = ? LIMIT 1`,
    pad(userId),
  );
  return rows[0]?.name ?? undefined;
}

async function channelGuild(channelId: string): Promise<string | undefined> {
  const rows = await phoenix.stores.sql<{ k: string }>("SELECT k FROM channels WHERE k LIKE ? LIMIT 1", `%:${pad(channelId)}`);
  const guild = rows[0]?.k.split(":")[0].replace(/^0+/, "");
  return guild || undefined; // "" for DMs
}
```

## Pitfalls

- A query costs tens of milliseconds on a phone: cache results, never query inside a `render` for every message without a cache.
- The cache fills as Discord loads things: a missing row may appear a few seconds later. Retry with backoff (see `plugins/show-me-your-name`).
- Right after the first login the database may not exist yet: catch errors.
- Read-only: change data through events (`phoenix.enqueue`), never by writing rows.
- Mapping Valenced's stores: [Valenced migration](../valenced-migration.md#stores).
