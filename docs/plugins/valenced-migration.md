# Valenced migration reference

Everything a Valenced plugin uses, and what to write on Rusty instead. Read [Porting from Valenced](porting-with-ai.md) for the process; use this page to look things up. Every Rusty name here is in [`crates/runtime/phoenix.d.ts`](../../crates/runtime/phoenix.d.ts); every Valenced name comes from `@valenced/types` 1.3.0 (https://github.com/Valenced/valenced-types).

Contents:

1. [Why the code changes](#why-the-code-changes)
2. [Plugin shape: `plugin({ ... })` to two files](#plugin-shape)
3. [Every `@valenced/*` module](#every-valenced-module)
4. [Design components](#design-components)
5. [Flux events](#flux-events)
6. [Stores](#stores)
7. [Not possible on Rusty](#not-possible-on-rusty)
8. [Worked ports](#worked-ports): Silent Typing, Anonymous File Names, Clear URLs

## Why the code changes

Valenced runs inside Discord's React Native client: plugins find Metro modules, patch their functions and render React Native components. Rusty runs inside Phoenix, Discord's native Rust client, which has no React, no React Native, no Metro and no Flux store objects. So:

- anything that finds or patches a module (`@valenced/modules/*`, `@valenced/patcher`, `react/jsx-runtime` patches) is replaced by a typed Rusty hook point: a gateway event, an HTTP interceptor, a UI slot;
- anything that renders React Native is replaced by Discord's own native components, through `phoenix.ui` (rows, groups, buttons, pages, decorations);
- anything that reads a store reads Phoenix's cache with `phoenix.stores.sql`, the gateway payloads, or `phoenix.discord`.

A port keeps what the plugin does for the user. It never keeps how the Valenced code did it.

## Plugin shape

| Valenced | Rusty |
| --- | --- |
| `manifest.json` (`format`, `id`, `name`, `description`, `author`, `contributors`, `icon`, `version`, `dependencies`, `dist`) | `manifest.ts`: `description`, `version`, `author`, `contributors`, `permissions`, `platform`. The folder name is the plugin's id and file name (`silent-typing`); there is no display name, icon or dependency list. |
| `export default plugin({ start(api) {...}, stop(api) {...} })` | The top level of `src/index.ts` is `start`. `phoenix.onUnload(() => ...)` is `stop`. |
| `preInit` / `init` (before Discord's JS starts) | No equivalent and not needed: Rusty's hooks are in place before Discord handles events. Put the code at the top level. |
| `cleanup(unpatch, unsub)` | Nothing for anything registered through `phoenix`: Rusty removes hooks, buttons, decorations, commands, interceptors and timers when the plugin stops. Undo your own state in `phoenix.onUnload`. |
| `jsonStorage: { load: true, default }`, `storage.cache`, `storage.set(partial)` | User-facing options: `phoenix.settings.define({...})`, read as `settings.key`. Other data: `phoenix.storage.get/set`. |
| `SettingsComponent` | `phoenix.settings.define` for plain options, or a page with `phoenix.ui.render` / `openPage` for anything richer ([Pages](pages.md)). |
| `this.reportError(e)`, `logger` | `phoenix.log.error(...)`, shown in **Settings > Rusty > Console**. |
| `dependencies: { "other.plugin": ... }`, `decorate` | No cross-plugin API. Copy the helper code into your plugin. |
| `dist.android` (Kotlin) | `phoenix.native` (Android and Desktop, the user accepts a warning) or, much better, no native code. |

```ts
// Valenced
export default plugin<{ jsonStorage: Settings }>({
  jsonStorage: { load: true, default: { enabled: true } },
  start({ cleanup, jsonStorage }) {
    cleanup(onFluxEventDispatched("MESSAGE_CREATE", (e) => { /* ... */ return e }))
  },
  SettingsComponent,
})
```

```ts
// Rusty: src/index.ts (manifest.ts has permissions: ["gateway"])
const settings = phoenix.settings.define({
  enabled: { type: "switch", title: "Enabled", default: true },
});
phoenix.hook(phoenix.gateway.messageCreate, {
  before(message) {
    if (!settings.enabled) return;
    /* ... */
  },
});
```

## Every `@valenced/*` module

Permissions in brackets are what the Rusty side needs in `manifest.ts`.

### `@valenced/patcher`, `@valenced/patcher/types`

| Export | Rusty |
| --- | --- |
| `before(obj, key, cb)`, `after(...)`, `instead(...)` | No function patching. Find what the patched function does and hook that instead: an event (`phoenix.hook`), an HTTP request (`phoenix.discord.onRequest` / `onResponse`), the message box (`phoenix.messages.onSend`), or a UI slot (`phoenix.ui.*`). The table under each module below names the usual target. |
| `HookOptions`, `HookPriority`, `UnpatchFunction`, the rest of `patcher/types` | Types only. `priority` exists on Rusty's UI registrations (`addMessageAccessory({ priority })`). |

```ts
// Valenced: change a message before sending
before(MessagesModule, "sendMessage", (args) => { args[1].content = fix(args[1].content) })
// Rusty [messages]
phoenix.messages.onSend((text) => fix(text));
```

### `@valenced/discord/flux`, `@valenced/discord/common/flux`

| Export | Rusty |
| --- | --- |
| `onFluxEventDispatched(type, cb)` returning the payload | `phoenix.hook(phoenix.gateway.<event>, { before })` [gateway]: return a payload to replace it, `false` to drop it. See [Flux events](#flux-events). |
| `onFluxEventDispatched` that only reads | `phoenix.on(phoenix.gateway.<event>, cb)` [gateway] |
| `onAnyFluxEventDispatched(cb)` | No catch-all. Subscribe to each event by name: `for (const name of ["messageCreate", "messageUpdate"]) phoenix.on(phoenix.gateway[name]!, cb)`. |
| `Dispatcher.dispatch({ type, ... })` | `phoenix.enqueue(phoenix.gateway.<event>, payload)` [gateway] feeds the client's own handler (`phoenix.dispatch` inside a hook). Client-local actions (`CHANNEL_SELECT`, `TYPING_START_LOCAL`) don't exist. |
| `getStore(name)`, `withStore`, `withStoreName`, `Stores`, `WithStore` | `phoenix.stores.sql` [gateway]. See [Stores](#stores). |
| `FluxEventDispatchPatch` | Type only. |

```ts
// Valenced
onFluxEventDispatched("MESSAGE_DELETE", (e) => { log(e.id); return e })
// Rusty [gateway]
phoenix.on(phoenix.gateway.messageDelete, (e) => phoenix.log.info(e.id));
```

### `@valenced/discord/actions`

| Export | Rusty |
| --- | --- |
| `ToastActionCreators.open(key, { text, icon })` | `phoenix.ui.toast(text)`, or `phoenix.ui.notify({ title, body, icon })` for a banner with an icon. |
| `AlertActionCreators.openAlert(key, <AlertModal title content actions />)` | `await phoenix.ui.choose({ title, message, options: ["OK", "Cancel"] })`: up to three buttons, resolves to the index (`-1` dismissed). |
| `ActionSheetActionCreators.openLazy(...)` with `ActionSheetRow`s | `await phoenix.ui.choose({ title, options: [{ label, icon, danger }] })` without `message`: a bottom sheet like Discord's. |
| `*ModuleId` | No modules. |

```ts
// Valenced
AlertActionCreators.openAlert("x", <AlertModal title="Delete?" content="Sure?" actions={...} />)
// Rusty
const picked = await phoenix.ui.choose({ title: "Delete?", message: "Sure?", options: ["Delete", "Cancel"] });
if (picked === 0) remove();
```

### `@valenced/discord/design`

`Design.*` components are in `phoenix.ui.components` (phones): see [Design components](#design-components). `Design.createStyles`, `FormRadio`, `FormSwitch` and free styles have no equivalent: Rusty draws only Discord's components, without style objects.

### `@valenced/discord/common/tokens`

`Tokens.default.colors.*` and `Tokens.colors`: no theme token API. Use 32-bit ARGB numbers (`0xff949ba4` is Discord's muted text) where Rusty takes a `color`; Discord's own components already follow the user's theme.

### `@valenced/discord/common/*` and `@valenced/discord/*` the rest

| Module and exports | Rusty |
| --- | --- |
| `common/constants`: `Constants` (`Endpoints`, `ChannelTypes`, `Permissions`, ...) | Write the values you need as constants; Discord's are documented at https://docs.discord.food/. |
| `common/logger`: `Logger` | `phoenix.log` |
| `common/utils`: `TypedEventEmitter` | A plain `Map<string, Set<fn>>` in your plugin. |
| `common/import-tracker`, `common/app-start-performance` | No equivalent (React Native startup internals). |
| `modules/settings`: `registerSettingsItem`, `registerSettingsSection`, `addSettingsItemToSection`, `onSettingsModulesLoaded`, `refreshSettings`, `SettingListRenderer` | Your plugin's settings live on its page in **Rusty > Plugins** (`phoenix.settings.define`). A screen of its own opens from a button, command or menu row with `phoenix.ui.openPage` / `render`. There are no rows in Discord's own settings for plugins. |
| `modules/main_tabs_v2`: `RootNavigationRef` | No navigation API (see [Not possible](#not-possible-on-rusty)). Pages open with `phoenix.ui.openPage`. |
| `native`: `ClientInfoModule`, `DeviceModule`, `ThemeModule`, `CacheModule`, `FileModule`, `BundleUpdaterManager` | `phoenix.platform` for the OS. The rest have no equivalent; `phoenix.bridge.invoke` [hooks] reaches Phoenix's own host modules (listed in `docs/phoenix-356207.md`), which are different modules. |
| `types`: `DiscordModules`, `DiscordNativeModules` | Types only. Use `Phoenix.*` types (`Phoenix.Message`, `Phoenix.User`, ...). |
| `utils/modules/finders`: `getModuleWithImportedPath`, `lookupModuleWithImportedPath`, `waitForModuleWithImportedPath` | No modules to find. Hook the behavior (see `@valenced/patcher`). |
| `utils/modules/metro/subscriptions`: `onModuleFinishedImporting` | No equivalent; Rusty's hooks are ready when your code runs. |

### `@valenced/modules/*`

| Module and exports | Rusty |
| --- | --- |
| `finders`: `getModules`, `lookupModule`, `lookupModules`, `waitForModules` | No modules. Hook the behavior instead. |
| `finders/filters`: `withProps`, `withName`, `withSingleProp`, `withoutProps`, `withDependencies`, `allOf`, `anyOf`, `namespaceOnly`, `createFilterGenerator` | No modules. A filter for `"sendMessage"` means `phoenix.messages.onSend`; `"uploadLocalFiles"` means `discord.onRequest` on `/attachments`; a component name means a `phoenix.ui` slot. |
| `metro`: `onModuleInitialized`, `onAnyModuleInitialized`, `getInitializedModuleExports`, `getModuleDependencies`, ... | No equivalent. |
| `native`: `callNativeMethod`, `callNativeMethodSync`, `getNativeModule`, `getBridgeInfo`, `registerJSMethod` | `phoenix.native.call(id, name, arg)` for your own library [native], or `phoenix.bridge.invoke` [hooks] for Phoenix's host modules. |
| `native/app`: `reloadApp()` | `phoenix.ui.restart?.()` (Android). On iOS, ask the user to reopen Discord. |
| `native/fs`: `readFile`, `writeFile`, `exists`, `rm`, ... | No file access. Keep data in `phoenix.storage` (JSON). |
| `types`: `Metro`, `ValencedMetro`, ... | Types only. |

### `@valenced/json-storage`, `@valenced/plugins/*`

| Export | Rusty |
| --- | --- |
| `JsonStorage`: `cache`, `set(partial)`, `use(filter)`, `subscribe`, `getJsonStorage`, `pluginStoragePathFor` | Settings: `phoenix.settings.define`, with `onChange` per setting in place of `subscribe`. Data: `phoenix.storage.get(key)` / `set(key, value)` / `delete` / `keys`. In a `render` page, keep the value in `useState` and write it with `phoenix.storage.set` when it changes. |
| `plugins/constants`: `pluginDistDirFor`, `pluginStorageDirFor` | No paths. |
| `plugins/utils`: `parsePluginContributor`, `formatPluginContributor`, `getPluginContributorName`, `formatVersion` | Not needed: Rusty parses the same contributor format from the manifest. |
| `plugins/types`: `Plugin`, `PluginApi`, `PluginManifest`, `PluginSettingsComponent`, ... | `Phoenix.Manifest` and `Phoenix.Api`. |

### `@valenced/react`, `@valenced/react/*`, `react`, `react-native`

| Export | Rusty |
| --- | --- |
| `React`, `useState`, `useEffect`, `useMemo`, `useCallback`, `useRef`, `useReducer` | `phoenix.ui.useState`, ... with `phoenix.ui.render(title, Component)` (phones). JSX compiles to `phoenix.ui.h`. |
| `ReactNative` (`View`, `Text`, `ScrollView`, `Image`, `StyleSheet`, `Pressable`) | `phoenix.ui.components` has `View`, `ScrollView`, `Text` and `Image`, drawn as Discord's components; `StyleSheet` and `Pressable` don't exist (use `Button` or a `TableRow` with `onPress`). |
| `react/jsx-runtime`: `afterJSX`, `beforeJSX`, `insteadJSX` | No element patching. Pick the `phoenix.ui` slot for the place: `addMessageAccessory`, `addMessageHeaderDecoration`, `addMemberDecoration`, `addHeaderButton`, `addComposerButton`, `addMessageAction`, `addProfileSection`, `addProfileTab`, `hide`. |
| `react/native`: `onRunApplication`, `onRunApplicationFinished` | The top level of your plugin runs once Rusty starts it. |

### `@valenced/components`

| Export | Rusty |
| --- | --- |
| `Page` | `phoenix.ui.render(title, Component)` or `openPage({ title, root })`: the page and its header come with it. |
| `FormSwitch`, `Checkbox` | `TableSwitchRow`, `TableCheckboxRow`, or a `switch` setting. |
| `SearchInput` | `phoenix.ui.components.SearchInput`, or `{ type: "input", search: true }`. |
| `SheetHeader` | `phoenix.ui.choose({ title })` / `showSheet({ title })`. |
| `TableRowAssetIcon name="KeyboardIcon"` | `icon: "KeyboardIcon"` on the row (`phoenix.ui.icon` turns it into `res://ic_mana_keyboard`). |

### `@valenced/assets`

| Export | Rusty |
| --- | --- |
| `getAssetByName`, `getAssetIdByName`, `getAssetsByName`, `getAssets` | Icons are `res://ic_mana_*` strings. `phoenix.ui.icon("CopyIcon")` gives `res://ic_mana_copy`. |
| `registerAsset`, `addAssetOverride`, `removeAssetOverride`, `getCustomAssets`, `setPreferredAssetType` | An icon pack: `phoenix.themePacks.register({ iconPacks: [{ id, name, icons: { ic_mana_home: "https://..." } }] })`, or a [theme source](themes.md#theme-sources). |
| `onAssetRegistered`, `onAnyAssetRegistered` | No equivalent. |

### `@valenced/utils/*`

| Module and exports | Rusty |
| --- | --- |
| `discord`: `lookupGeneratedIconComponent("XIcon")`, `withGeneratedIconComponent` | `phoenix.ui.icon("XIcon")`, a `res://` string. |
| `callback`: `debounce`, `asap`, `noop` | `asap(fn)` is `Promise.resolve().then(fn)`. `debounce`: `let t; const run = () => { clearTimeout(t); t = setTimeout(fn, ms); };` |
| `promise`: `sleep`, `sleepReject`, `allSettled` | `phoenix.sleep(ms)`; `Promise.allSettled` is built in. |
| `error`: `getErrorStack`, `getCurrentStack` | `String(err)`, `(err as Error).stack`. |
| `object`: `cloneDeep`, `mergeDeep`, `isObject`, `defineLazyProperty` | `JSON.parse(JSON.stringify(x))` for JSON data (no `structuredClone`); write `mergeDeep` yourself. |
| `proxy`: `proxify`, `destructure`, `unproxify` | Not needed: nothing loads lazily. |
| `react`: `findInReactFiber`, `useReRender`, `useIsFirstRender` | No fibers. In `render` pages, `useState` re-renders. |
| `tree`: `findInTree` | A small recursive search over your own data. For Discord's views, `phoenix.ui.find` [hooks]. |
| `types`: `AnyFunction`, `DeepPartial`, ... | Write the types you need. |

### `@valenced/externals/*`

| Module and exports | Rusty |
| --- | --- |
| `react-native-clipboard`: `Clipboard.setString(text)` | `phoenix.ui.copy(text)`. Reading the clipboard, or patching other code's copies, is not possible. |
| `react-native-clipboard`: `useClipboard` | Not possible (no clipboard read). |
| `react-navigation`: `ReactNavigationNative`, `ReactNavigationStack` | `phoenix.ui.openPage` pushes a page with a working Back. No navigation to Discord's own screens. |
| `gorhom`: `BottomSheet` | `phoenix.ui.choose` (options) or `showSheet` (text). |
| `shopify`: `FlashList` | A `scroll` node, or rows in a `group`. Keep long lists short (paginate with a "Show more" row). |
| `react-native-community`: `NetInfo` | No equivalent. |
| `react-native-safe-area-context` | Not needed: pages handle insets. |
| `zustand`: `Zustand`, `ZustandReact`, `ZustandVanilla` | Plain variables plus `handle.update(page())`, or `useState`/`useReducer` in `render`. |
| `browserify`: `nodeUtil` | Not available. |

### Theme plugins: `@valenced/themes-api/*`

| Valenced | Rusty |
| --- | --- |
| Color themes, backgrounds | `phoenix.themePacks.register({ colors: [{ id, name, hue, saturation, darken, accent }] })`. Rusty themes recolor Discord's palette from a hue, saturation, darkness and accent; there are no per-token color maps and no backgrounds. |
| Icon packs | `iconPacks: [{ id, name, icons: { ic_mana_name: "https://..." } }]` |
| Emoji packs | `emojiPacks: [{ id, name, url: "https://.../{}.png", naming }]` |
| Font packs | None from plugins: the user imports a `.ttf`/`.otf` under **Themes > Fonts**, or a plugin calls `phoenix.ui.importFont()` and `setDefaultFont("imported")`. |

The same objects work without a plugin as a [theme source](themes.md#theme-sources). Mark a theme plugin's manifest or index entry with `type: "theme"`.

## Design components

`phoenix.ui.components` (phones, inside `phoenix.ui.render`) takes Valenced's `Design` names and props and draws them with Discord's native components. Props not listed are ignored. `icon` takes a Discord icon name (`"CopyIcon"`, `"copy"`) or a `res://` drawable; a React element as `icon` is not supported.

| Component | Props Rusty reads | Drawn as |
| --- | --- | --- |
| `Stack` | `spacing` (number, mapped to `none` 0, `xs` ≤4, `sm` ≤8, `md` ≤16, `lg` ≤24, `xl` above), `direction: "horizontal"`, `align`, children | `column` or `row` |
| `View` | children | `column` without gaps (no `style`) |
| `ScrollView` | `spacing` (default 16), children | `column` (pages already scroll) |
| `Text` | children (text), `variant` (`heading*` heading, `text-xs*`/`eyebrow*` label, `*code*` code), `color` (`*muted*`, `*subtle*`, `*secondary*` muted) | `text` |
| `TableRowGroup` | `title`, `description`, children | Discord's settings group |
| `TableRow` | `label`, `subLabel`, `icon`, `arrow`, `trailing` (a string shows as a value), `variant: "danger"`, `disabled`, `onPress` | table row |
| `TableSwitchRow` | `label`, `subLabel`, `icon`, `value`, `onValueChange(value)`, `disabled` | row with a switch |
| `TableCheckboxRow` | `label`, `subLabel`, `icon`, `checked`, `onPress()` | row with a checkbox |
| `TableRadioGroup` | `title`, `description`, `value`, `onChange(value)`, `TableRadioRow` children | group of radio rows. Rusty reads `value`; pass the current value, not `defaultValue`. |
| `TableRadioRow` | `label`, `subLabel`, `icon`, `value` | radio row (checked when its `value` is the group's) |
| `Button` | `text` (or text children), `icon`, `variant` (`primary`, `secondary`, `tertiary`, `danger`/`destructive`/`critical`), `size` (`sm`, `md`, `lg`), `disabled`, `loading` (drawn disabled), `grow` (default: all but `sm`), `onPress` | Discord's button |
| `IconButton` | `icon`, `variant`, `size` (`sm` or `lg`), `disabled`, `onPress` | button without text |
| `TextInput` | `value` or `defaultValue`, `placeholder`, `multiline`, `label` (shown above), `onChange(text)` | text box. Only the first value is applied; the box keeps what is typed. |
| `SearchInput` | like `TextInput` | search box |
| `Divider` | none | divider |
| `Image` | `source` (string or `{ uri }`), `width`, `height` (or `style.width`/`style.height`) | image (web images need `http`) |

Not available: `ActionSheet`, `ActionSheetRow`, `ActionSheetSwitchRow`, `AlertModal`, `AlertActionButton` (use `phoenix.ui.choose`), `BottomSheet`, `BottomSheetTitleHeader` (`choose`/`showSheet`), `Card`, `ContextMenu`, `ContextMenuItem` (message menu rows: `addMessageAction`), `FloatingActionButton`, `ImageButton`, `NavigatorHeader` (pages have a header), `SegmentedControl`, `SegmentedControlPages`, `Tabs` (radio rows or separate pages), `Slider` (a `number` setting or radio rows), `TextArea`, `TextField` (`TextInput multiline`), `Checkbox` (`TableCheckboxRow`), `LayerScope`, `TextStyleSheet`.

```tsx
/** @jsx phoenix.ui.h */
/** @jsxFrag phoenix.ui.Fragment */
const { Stack, TableRowGroup, TableSwitchRow, TableRadioGroup, TableRadioRow } = phoenix.ui.components!;
const useState = phoenix.ui.useState!;

function Settings() {
  const [enabled, setEnabled] = useState(phoenix.storage.get<boolean>("enabled") ?? true);
  const [side, setSide] = useState(phoenix.storage.get<string>("side") ?? "left");
  return (
    <Stack spacing={24}>
      <TableRowGroup title="General">
        <TableSwitchRow
          label="Enabled"
          icon="KeyboardIcon"
          value={enabled}
          onValueChange={(on: boolean) => {
            setEnabled(on);
            phoenix.storage.set("enabled", on);
          }}
        />
      </TableRowGroup>
      <TableRadioGroup title="Side" value={side} onChange={(v: string) => { setSide(v); phoenix.storage.set("side", v); }}>
        <TableRadioRow label="Left" value="left" />
        <TableRadioRow label="Right" value="right" />
      </TableRadioGroup>
    </Stack>
  );
}

phoenix.commands.register({ name: "myplugin", description: "Open settings", execute: () => void phoenix.ui.render!("My Plugin", Settings) });
```

`render` exists on phones only; desktop draws `openPage({ sections })`.

## Flux events

Valenced listens to Flux actions; Rusty hooks the gateway events Phoenix's registry handles. Gateway events keep their names in camel case: `MESSAGE_CREATE` is `phoenix.gateway.messageCreate`. Typed payloads exist for `ready`, `userUpdate`, `messageCreate`, `messageUpdate`, `messageDelete`, `messageDeleteBulk`, `guildCreate` and `guildEmojisUpdate`; every other registry event is there as `Sig<unknown>` and may be missing on a build, so check it (`if (phoenix.gateway.typingStart) ...`). List what a build has in the Console prompt: `Object.keys(phoenix.gateway)`.

Payload difference: a Flux `MESSAGE_CREATE` action wraps the message (`e.message`, `e.channelId`); Rusty's payload is the gateway's `d`, the message itself (`message.channel_id`).

| Flux action (Valenced) | Rusty | Notes |
| --- | --- | --- |
| `CONNECTION_OPEN` | `phoenix.gateway.ready` | The `after` hook runs before the app applied it; it can't be dropped. |
| `MESSAGE_CREATE` | `messageCreate` | `msg.content`, not `e.message.content` |
| `MESSAGE_UPDATE` | `messageUpdate` | |
| `MESSAGE_DELETE` | `messageDelete` | `{ id, channel_id, guild_id }` |
| `MESSAGE_DELETE_BULK` | `messageDeleteBulk` | `{ ids, channel_id }` |
| `MESSAGE_REACTION_ADD`, `_REMOVE` | `messageReactionAdd`, `messageReactionRemove` | untyped |
| `TYPING_START` | `typingStart` | untyped |
| `PRESENCE_UPDATES` / `PRESENCE_UPDATE` | `presenceUpdate` | untyped |
| `USER_UPDATE`, `CURRENT_USER_UPDATE` | `userUpdate` | |
| `GUILD_CREATE` | `guildCreate` | |
| `GUILD_MEMBER_UPDATE`, `CHANNEL_CREATE`, `CHANNEL_UPDATE`, `CHANNEL_DELETE`, `THREAD_CREATE`, `VOICE_STATE_UPDATES` | `guildMemberUpdate`, `channelCreate`, `channelUpdate`, `channelDelete`, `threadCreate`, `voiceStateUpdate` | untyped, check they exist |
| `LOAD_MESSAGES_SUCCESS` | `phoenix.discord.onResponse({ method: "GET", pathIncludes: "/messages" }, (res) => ...)` [discord] | Not a gateway event: the app's HTTP reply. |
| `USER_PROFILE_FETCH_SUCCESS` | `phoenix.discord.onResponse({ pathSuffix: "/profile" }, ...)` [discord] | |
| `TYPING_START_LOCAL` | `phoenix.discord.onRequest({ method: "POST", pathSuffix: "/typing" }, () => false)` [discord] | Local actions don't exist; drop the request instead. |
| `CHANNEL_SELECT`, `IDLE`, `LAYER_PUSH`, other client-only actions | No equivalent. | `phoenix.ui` handlers get the open channel as `ctx.channelId`. |
| `dispatch({ type: "MESSAGE_CREATE", ... })` (fake local message) | `phoenix.messages.addLocal(channelId, text)` [messages] | Never inject fake messages into real channels for testing. |

Return values: Valenced's `onFluxEventDispatched` callback returns the payload (or `undefined` to drop it, in some versions). In Rusty's `before`, return nothing to keep the (possibly edited) payload, a new payload to replace it, or `false` to drop it.

## Stores

`phoenix.stores.sql(query, ...args)` [gateway] reads Phoenix's cache (`cache.sqlite`). Rows are a key `k` and a JSON value `v`; ids in keys are zero-padded to 20 digits. Read fields with `json_extract(CAST(v AS TEXT), '$.field')`. The cache fills as Discord loads things, so a missing row can appear a moment later: retry after a few seconds (see `plugins/show-me-your-name` in the Rusty repository).

```ts
const pad = (id: string) => id.padStart(20, "0");
const json = (path: string) => `json_extract(CAST(v AS TEXT), '$.${path}')`;
```

| Valenced store and call | Rusty |
| --- | --- |
| `UserStore.getUser(id)` | ``stores.sql(`SELECT CAST(v AS TEXT) AS v FROM users WHERE k = ?`, pad(id))``, then `JSON.parse(rows[0].v)` |
| `UserStore.getCurrentUser()`, `AuthenticationStore.getId()` | `await phoenix.discord.me()` [discord], or `ctx.currentUserId` in UI callbacks, or `SELECT v FROM meta WHERE k = 'me'` |
| `GuildMemberStore.getMember(guildId, userId)` | `FROM members WHERE k = ?` with `` `${pad(guildId)}:${pad(userId)}` `` |
| `ChannelStore.getChannel(id)` | `FROM channels WHERE k LIKE ?` with `` `%:${pad(id)}` `` (keys are `<guild>:<channel>`, guild `0` for DMs) |
| `GuildStore.getGuild(id)`, `getGuilds()` | `FROM guilds` (read `$.name`, or `$.properties.name` on some builds) |
| `MessageStore.getMessage(channelId, id)` | `FROM messages WHERE k = ?` with `` `${pad(channelId)}:${pad(id)}` ``; in message UI callbacks `ctx.message` already has it |
| `MessageStore.getMessages(channelId)` | `FROM messages WHERE k LIKE ? ORDER BY k DESC LIMIT 50` with `` `${pad(channelId)}:%` `` |
| `SelectedChannelStore.getChannelId()` | `ctx.channelId` in any `phoenix.ui` / `messages` callback, or `meta` key `selected` |
| `RelationshipStore`, `ReadStateStore`, `PermissionStore`, `TypingStore`, `EmojiStore`, `StickersStore`, `GuildChannelStore`, `ActiveJoinedThreadsStore`, `InviteStore`, `LurkingStore`, `MultiAccountStore`, `UploadStore`, `AccessibilityStore`, `ThemeStore`, `MessageReactionsStore` | Look for a table first (`SELECT name FROM sqlite_master`). Otherwise keep your own copy from gateway events (`phoenix.on(...)` into a `Map`), or read the API once with `phoenix.discord.get(...)` [discord], at most when the user asks for it. `ThemeStore` (light/dark) has no equivalent. |
| `useStateFromStores` | Re-read in the callback that needs the value, or redraw with `remover.update(id)`. |

Write to the cache only through events (`phoenix.enqueue`), never by editing rows: `stores` is read-only.

## Not possible on Rusty

Each with the reason and the closest workaround.

| Valenced does | Why not | Closest on Rusty |
| --- | --- | --- |
| Patch any function or component | No JS modules in Phoenix: its UI and logic are compiled Rust. | The typed hook points: events, HTTP interceptors, UI slots, `onSend`. Behavior with no hook point can't be ported; leave it out and say so. |
| Free-form React Native UI (custom `View` styles, animations, absolute positioning, overlays on chat) | Rusty draws only Discord's native components. | `openPage` / `render` pages; decorations and accessories in chat. |
| `URLSearchParams`, `URL` helpers, `TextEncoder`/`TextDecoder`, `atob`/`btoa`, `structuredClone`, `crypto.getRandomValues` | QuickJS ships the language, not web APIs, and Rusty adds only timers so far. | Split query strings with `split("&")` and `decodeURIComponent`; `JSON.parse(JSON.stringify(x))`; `Math.random()` for non-secret randomness; a small base64 function if you need one. |
| Open a profile, channel or message (`NavigationActions`, `transitionTo`) | No navigation API for script plugins on phones. `phoenix.ui.openUrl` is desktop only. | Show the data in your own page, or copy a `https://discord.com/channels/<guild or @me>/<channel>/<message>` link with `phoenix.ui.copy`. (Rust plugins can open `discord://-/channels/<guild>/<channel>` links with `open-url`.) |
| Context menu rows on users, channels and servers | `addMenuAction` is desktop only. | On phones: `addMessageAction` (message long-press), `addProfileSection` / `addProfileTab` (profiles), slash commands. |
| A library plugin other plugins depend on (`dependencies`, `decorate`) | Plugins are isolated; WASM components can't export APIs to others. | Copy the shared code into each plugin. |
| Read or write files (`@valenced/modules/native/fs`), backups to the user's files | No file API for plugins. | `phoenix.storage`; an export as text in `showSheet` with a Copy option. |
| Read the clipboard, patch copy actions | No clipboard read or hook. | `phoenix.ui.copy` to write. |
| Rows in Discord's own settings | Plugin settings live on the plugin's page. | `phoenix.settings.define`, and pages from buttons or commands. |
| Theme token maps, backgrounds, font packs from plugins | Rusty's themes recolor from hue, saturation, darkness and accent; fonts are imported by the user. | `themePacks` colors; `importFont` / `setDefaultFont`. |
| Run before Discord's JS (`preInit`) | Nothing to run before; hooks are in place. | Top-level code. |
| Native Kotlin on iOS | iOS can't load native code. | Android and Desktop only, with `phoenix.native`. |
| Client-only Flux actions (`CHANNEL_SELECT`, `TYPING_START_LOCAL`, ...) | Phoenix has no Flux. | The request or event behind it (`onRequest` on `/typing`), or `ctx.channelId`. |

## Worked ports

Three real plugins from [Valenced's community plugins](https://github.com/Valenced/valenced-community-plugins), shortened to what matters. Each Rusty version is complete: copy `manifest.ts` and `src/index.ts` into `plugins/<name>/` of the template and build. Credit the original authors in `author` or `contributors` when you publish a port. These ports were type-checked and built, not run on a device: test them on Android and iOS before relying on them.

### Silent Typing

Valenced `palmdevs.silent-typing` (by Palm): drops `TYPING_START_LOCAL` while on, and adds a toggle button to the chat bar by patching `ChatInputActions` and rendering `ChatInputActionButton` with a struck-through keyboard icon.

```tsx
// Valenced (abridged)
export default plugin<{ jsonStorage: Settings }>({
  jsonStorage: { load: true, default: { enabled: true, button: "none" } },
  start({ cleanup, jsonStorage }) {
    cleanup(
      onFluxEventDispatched("TYPING_START_LOCAL", (payload) =>
        jsonStorage.cache?.enabled ? undefined : payload),
      getModuleWithImportedPath("modules/chat_input/native/action_buttons/ChatInputActions.tsx",
        ({ default: ChatInputActions }) =>
          cleanup(after(ChatInputActions, "type", (tree) => insertButton(tree, "left")))),
    )
  },
  SettingsComponent, // TableSwitchRow "Silent typing" + TableRadioGroup "Toggle Button": Hidden/Left/Right
})
```

Mapping: the Flux action has no Phoenix equivalent, but what it causes does, the `POST /channels/<id>/typing` request, so the port drops that request. The patched chat bar becomes `addComposerButton`, which sits left of the emoji button (Rusty has one slot, so Hidden/Left/Right becomes a switch). The settings page becomes `phoenix.settings.define`; the on/off value is a `select` so the button can change it.

```ts
// manifest.ts
export default {
  description: "Disables the typing indicator when you type",
  version: "1.0.0",
  author: "You <YOUR_ID>",
  contributors: ['Palm <629368283354628116> (https://github.com/PalmDevs "GitHub")'],
  permissions: ["discord"],
} satisfies Phoenix.Manifest;
```

```ts
// src/index.ts
const RED = 0xffed4245; // Discord's red, while typing is hidden

// A select setting can be assigned from code (a switch can't), so the chat bar button and the
// settings page change the same value.
const settings = phoenix.settings.define({
  silent: {
    type: "select",
    title: "Silent typing",
    description: "Hide your typing indicator from others",
    options: [
      { value: "on", label: "On" },
      { value: "off", label: "Off" },
    ],
    default: "on",
    onChange: () => paint(),
  },
  button: {
    type: "switch",
    title: "Toggle button",
    description: "A button in the chat bar, next to the emoji button",
    default: false,
    onChange: (show) => (show ? mount() : unmount()),
  },
});

// The typing indicator is a POST to /channels/<id>/typing: dropping it keeps you silent.
phoenix.discord.onRequest({ method: "POST", pathSuffix: "/typing" }, () =>
  settings.silent === "on" ? false : undefined,
);

let button: Phoenix.ButtonRemover | undefined;

function paint() {
  const on = settings.silent === "on";
  button?.update({ label: `Silent typing (${on ? "on" : "off"})`, tint: on ? RED : null });
}

function mount() {
  button ??= phoenix.ui.addComposerButton({
    icon: "res://ic_mana_chat",
    label: "Silent typing",
    onPress: () => {
      settings.silent = settings.silent === "on" ? "off" : "on";
      phoenix.ui.toast(`Silent typing ${settings.silent === "on" ? "enabled" : "disabled"}`);
      paint();
    },
  });
  paint();
}

function unmount() {
  button?.();
  button = undefined;
}

if (settings.button) mount();
```

Rusty's built-in `plugins/silent-typing` (Rust) does the same with an SVG keyboard icon; read it for the component version.

### Anonymous File Names

Valenced `k1ngop.anonymous-file-names` (by k1ng_op, siguma, Palm): patches `uploadLocalFiles` and `CloudUpload` to rename each file to random characters before upload, keeping the extension.

```ts
// Valenced (abridged)
getModules(withProps("uploadLocalFiles"), (mod) =>
  cleanup(before(mod, "uploadLocalFiles", (args) => {
    const files = args[0]?.items ?? args[0]?.files ?? args[0]?.uploads
    files?.forEach((f) => rename(f, getCharset(), getLen()))
    return args
  })))
// rename(): random name from crypto.getRandomValues, same extension
```

Mapping: the upload functions become the two requests they make. Discord first asks for upload slots with `POST /channels/<id>/attachments` (`files[].filename`), then sends the message with `POST /channels/<id>/messages` (`attachments[].filename`). The port renames both, the same way for the same file. `crypto.getRandomValues` doesn't exist in QuickJS, so it uses `Math.random()` (file names are not secrets).

```ts
// manifest.ts
export default {
  description: "Randomizes file names before you upload them",
  version: "1.0.0",
  author: "You <YOUR_ID>",
  contributors: ["k1ng_op <641266820187160576>", "siguma", "Palm <629368283354628116>"],
  permissions: ["discord"],
} satisfies Phoenix.Manifest;
```

```ts
// src/index.ts
const CHARSET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

const settings = phoenix.settings.define({
  length: { type: "number", title: "Name length", description: "1 to 1024 characters", default: 10 },
  charset: { type: "text", title: "Characters", default: CHARSET },
});

// The same original name gets the same new name in both requests of one upload.
const renamed = new Map<string, string>();

function anonymous(name: string): string {
  const known = renamed.get(name);
  if (known) return known;
  const dot = name.lastIndexOf(".");
  const ext = dot > 0 ? name.slice(dot) : "";
  const length = Math.min(Math.max(Math.trunc(settings.length) || 10, 1), 1024);
  const charset = settings.charset || CHARSET;
  let base = "";
  for (let i = 0; i < length; i++) base += charset[Math.floor(Math.random() * charset.length)];
  const fresh = base + ext;
  renamed.set(name, fresh);
  if (renamed.size > 100) renamed.delete(renamed.keys().next().value!);
  return fresh;
}

type Named = { filename?: string };

phoenix.discord.onRequest({ method: "POST", pathSuffix: "/attachments" }, (req) => {
  const body = req.json<{ files?: Named[] }>();
  if (!body?.files?.length) return;
  for (const file of body.files) if (file.filename) file.filename = anonymous(file.filename);
  return { body };
});

phoenix.discord.onRequest({ method: "POST", pathSuffix: "/messages" }, (req) => {
  const body = req.json<{ attachments?: Named[] }>();
  if (!body?.attachments?.length) return;
  for (const file of body.attachments) if (file.filename) file.filename = anonymous(file.filename);
  return { body };
});
```

A message with only attachments is still a `POST .../messages`, so both requests are covered. Rusty's built-in `plugins/anonymise-file-names` handles the same two requests in Rust.

### Clear URLs

Valenced `hakuxyz.clear-urls` (by hakuxyz, nexpid; adapts RevengePlugins' patcher and the ClearURLs rules): strips tracking parameters from links in received messages (`MESSAGE_CREATE`), from messages you send or edit (patching `sendMessage` and `editMessage`), and from copied text (patching `Clipboard.setString`).

```ts
// Valenced (abridged)
onFluxEventDispatched("MESSAGE_CREATE", (evt) => {
  if (evt?.message?.content) evt.message.content = cleanString(evt.message.content)
  return evt
})
instead(Clipboard, "setString", (args, orig) => { args[0] = cleanString(args[0]); return orig(...args) })
// sendMessage / editMessage patched the same way
```

Mapping: received messages become a `messageCreate` and `messageUpdate` hook; sending becomes `onSend`; editing becomes an interceptor on `PATCH /channels/<id>/messages/<id>`. Cleaning copied text is not possible (no clipboard hook), so the port leaves it out and says so.

```ts
// manifest.ts
export default {
  description: "Strips tracking parameters from links you receive, send and edit",
  version: "1.0.0",
  author: "You <YOUR_ID>",
  contributors: ['hakuxyz (https://github.com/hakuxyz "GitHub")', "nexpid <853550207039832084>"],
  permissions: ["gateway", "messages", "discord"],
} satisfies Phoenix.Manifest;
```

```ts
// src/index.ts
const settings = phoenix.settings.define({
  enabled: { type: "switch", title: "Enabled", default: true },
  incoming: { type: "switch", title: "Clean links you receive", default: true },
  outgoing: { type: "switch", title: "Clean links you send and edit", default: true },
  note: { type: "notice", title: "Copied links can't be cleaned on Rusty." },
});

// From the ClearURLs rules (globalRules), shortened. Extend the list as needed.
const TRACKING = [
  "utm(?:_[a-z_]*)?", "fbclid", "gclid", "dclid", "msclkid", "twclid", "igshid", "si",
  "mc_(?:eid|cid|tc)", "_ga", "_gl", "yclid", "spm", "ref_?", "referrer",
];
const PARAM = new RegExp(`([?&])(?:${TRACKING.join("|")})=[^&#\\s]*&?`, "gi");
const LINK = /https?:\/\/[^\s<>()]+/g;

function cleanLink(link: string): string {
  return link.replace(PARAM, "$1").replace(/[?&]+(#|$)/, "$1").replace(/\?&/, "?");
}

function clean(text: string): string {
  return text.includes("http") ? text.replace(LINK, cleanLink) : text;
}

for (const sig of [phoenix.gateway.messageCreate, phoenix.gateway.messageUpdate]) {
  phoenix.hook(sig, {
    before(message) {
      if (settings.enabled && settings.incoming && message.content) message.content = clean(message.content);
    },
  });
}

phoenix.messages.onSend((text) => {
  if (!settings.enabled || !settings.outgoing) return;
  const cleaned = clean(text);
  return cleaned === text ? undefined : cleaned;
});

phoenix.discord.onRequest({ method: "PATCH", pathIncludes: "/messages/" }, (req) => {
  if (!settings.enabled || !settings.outgoing) return;
  const body = req.json<{ content?: string }>();
  if (!body?.content) return;
  const cleaned = clean(body.content);
  return cleaned === body.content ? undefined : { body: { ...body, content: cleaned } };
});
```

Two things to know: Phoenix fills the edit box from the stored message, so after the incoming hook cleans one of your own messages an edit posts the cleaned text (that is wanted here); and the original NOTICE asks for credit to RevengePlugins (CC BY 4.0) and the ClearURLs rules, so keep that credit in the port's README. Rusty's built-in `plugins/clear-urls` is the Rust version.
