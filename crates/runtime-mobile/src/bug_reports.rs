//! Whether Discord may watch for screenshots and shakes to start a bug
//! report. Its staff settings turn both on, and Rusty unlocks those, so
//! Rusty keeps the host from watching unless the user turns them on in
//! Rusty's page.

use std::{
   path::PathBuf,
   sync::atomic::{
      AtomicU8,
      Ordering,
   },
};

/// Present while bug reports are allowed.
const FILE: &str = "bug-reports.on";
const UNKNOWN: u8 = 0;
const OFF: u8 = 1;
const ON: u8 = 2;
static STATE: AtomicU8 = AtomicU8::new(UNKNOWN);

fn path() -> Option<PathBuf> {
   phoenix_runtime::state().map(|state| state.home.join(FILE))
}

/// Whether Discord's bug reports from screenshots and shakes are allowed.
/// Read on every host call, so the file is read once.
#[must_use]
pub fn enabled() -> bool {
   match STATE.load(Ordering::Relaxed) {
      ON => true,
      OFF => false,
      _ => {
         let Some(path) = path() else {
            return false;
         };
         let on = path.exists();
         STATE.store(if on { ON } else { OFF }, Ordering::Relaxed);
         on
      },
   }
}

/// Allows or blocks them. Discord asks the host to watch at launch, so this
/// applies after a relaunch.
pub fn set_enabled(on: bool) {
   STATE.store(if on { ON } else { OFF }, Ordering::Relaxed);
   let Some(path) = path() else {
      return;
   };
   let result = if on {
      std::fs::write(&path, b"")
   } else {
      std::fs::remove_file(&path).or_else(|err| {
         if err.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(err) }
      })
   };
   if let Err(err) = result {
      log::warn!("bug reports {}: {err}", path.display());
   }
}
