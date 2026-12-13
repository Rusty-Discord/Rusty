//! Rusty's built-in telemetry blocker: drops Discord's own analytics and
//! metrics uploads before they leave, and nothing else. On by default, with a
//! switch in Settings.

use std::sync::atomic::{
   AtomicU8,
   Ordering,
};

/// Present in Sunbird's home while the user lets telemetry through.
const ALLOWED_FILE: &str = "telemetry-allowed";

/// The API paths that only carry analytics: `/science` (batched usage
/// events), `/metrics` (`/metrics/v2` performance and error counters) and
/// `/track` (older single events). Each matches itself and what is under it.
const PATHS: [&str; 3] = ["/science", "/metrics", "/track"];

/// 0 unread, 1 blocking, 2 allowed.
static STATE: AtomicU8 = AtomicU8::new(0);

/// Whether the blocker is on (the default).
#[must_use]
pub fn blocking() -> bool {
   match STATE.load(Ordering::Relaxed) {
      1 => true,
      2 => false,
      _ => {
         let Some(state) = crate::state() else {
            return true;
         };
         let on = !state.home.join(ALLOWED_FILE).exists();
         STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
         on
      },
   }
}

/// Turns the blocker on or off.
pub fn set_blocking(on: bool) -> Result<(), crate::Error> {
   let state = crate::state().ok_or(crate::Error::NotStarted)?;
   let path = state.home.join(ALLOWED_FILE);
   let result = if on {
      match std::fs::remove_file(&path) {
         Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
         other => other,
      }
   } else {
      std::fs::write(&path, b"")
   };
   result.map_err(|source| crate::Error::Io { path, source })?;
   STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
   log::info!("telemetry blocker {}", if on { "on" } else { "off" });
   crate::refresh_settings();
   Ok(())
}

/// Whether `method path` (relative to the API base) is an analytics upload.
#[must_use]
pub fn is_analytics(method: &str, path: &str) -> bool {
   if !method.eq_ignore_ascii_case("POST") {
      return false;
   }
   let path = path.split(['?', '#']).next().unwrap_or_default();
   let path = path.trim_end_matches('/');
   PATHS.iter().any(|prefix| {
      path.strip_prefix(prefix)
         .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
   })
}

/// Whether the blocker drops `method path`.
#[must_use]
pub fn blocks(method: &str, path: &str) -> bool {
   is_analytics(method, path) && blocking()
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn matches_only_analytics_uploads() {
      assert!(is_analytics("POST", "/science"));
      assert!(is_analytics("post", "/metrics/v2"));
      assert!(is_analytics("POST", "/track?x=1"));
      assert!(!is_analytics("GET", "/science"));
      assert!(!is_analytics("POST", "/sciencefiction"));
      assert!(!is_analytics("POST", "/channels/1/messages"));
      assert!(!is_analytics("POST", "/users/@me/science"));
   }
}
