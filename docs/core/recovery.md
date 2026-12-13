# Recovery

## Recovery Mode

**Settings > Rusty > Enter Recovery Mode** calls `request_recovery()` (`crates/runtime/src/lib.rs`), which writes `recovery-once` in Rusty's home; Rusty asks the user to close and reopen Discord. At the next start `take_recovery()` finds and removes the file, logs "recovery mode: every plugin stays off for this start", and the runtime starts with every plugin off. Plugin cards show **Recovery Mode** for that start. The start after that is normal, so the user turns off or removes the broken plugin while in recovery.

## Why one bad plugin can't brick Rusty for long

- Plugins run in their own contexts; a throw in a callback is logged, not fatal.
- Rusty's own code returns errors instead of panicking on anything read from Phoenix or the network (a panic inside Discord's process kills the app).
- Everything a plugin registered is recorded per plugin, so unloading it removes it cleanly.
- The debug shell left on by older builds is turned off at launch on phones.

## When Rusty can't start at all

- **Android**: reinstall with Rusty Manager. The manager's install keeps the app's data when the package and signature match; uninstalling first clears plugins and settings.
- **iOS**: install the IPA again over the app.

## Crash reports

Discord's own bug reporter (screenshot or shake) is off unless the user turns on **Developer > Discord bug reports**. Rusty's errors are in the Console; ask users for those lines (without private content) in bug reports.
