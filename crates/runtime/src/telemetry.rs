//! Rusty's built-in telemetry blocker: drops Discord's own analytics and
//! metrics uploads before they leave, and nothing else. On by default, with a
//! switch in Settings.

use std::sync::atomic::{
   AtomicBool,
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
   if on {
      REVOKED.store(false, Ordering::Relaxed);
      revoke_consents_later();
   }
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

/// Whether this start already turned off Discord's data consents.
static REVOKED: AtomicBool = AtomicBool::new(false);
/// Failed tries at that this start.
static TRIES: AtomicU8 = AtomicU8::new(0);

/// Turns off, once a start and while the blocker is on, every consent Discord's
/// Data & Privacy page lists as on: using data to improve Discord, to
/// personalize it, sponsored content, third-party data and any it adds later.
/// Call it once Discord's own requests carry a session. The requests go out
/// through Discord's own client, as its switches send them.
pub fn revoke_consents_later() {
   if !blocking() || REVOKED.swap(true, Ordering::AcqRel) {
      return;
   }
   std::thread::spawn(|| {
      if let Err(err) = revoke_consents() {
         log::warn!("telemetry: consents: {err}");
         // A later request tries again, a few times a start at most.
         if TRIES.fetch_add(1, Ordering::AcqRel) < 3 {
            REVOKED.store(false, Ordering::Release);
         }
      }
   });
}

fn revoke_consents() -> Result<(), String> {
   const CONSENT: &str = "/users/@me/consent";
   let answer = crate::discord::send("GET", CONSENT, Vec::new(), Vec::new())
      .map_err(|err| err.to_string())?;
   if !(200..300).contains(&answer.status) {
      return Err(format!("reading them answered {}", answer.status));
   }
   let on = consented(&answer.body)?;
   if on.is_empty() {
      return Ok(());
   }
   let body = serde_json::json!({ "grant": [], "revoke": on }).to_string().into_bytes();
   let headers = vec![("Content-Type".to_owned(), "application/json".to_owned())];
   let answer = crate::discord::send("POST", CONSENT, headers, body).map_err(|err| err.to_string())?;
   if !(200..300).contains(&answer.status) {
      return Err(format!("turning them off answered {}", answer.status));
   }
   log::info!("telemetry: turned off Discord's consents {on:?}");
   Ok(())
}

/// The consents Discord's answer (`{ "usage_statistics": { "consented":
/// true }, ... }`) says are on.
fn consented(body: &[u8]) -> Result<Vec<String>, String> {
   let all = serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(body)
      .map_err(|err| format!("unreadable answer: {err}"))?;
   Ok(all
      .into_iter()
      .filter(|(_, consent)| {
         consent.get("consented").and_then(serde_json::Value::as_bool) == Some(true)
      })
      .map(|(name, _)| name)
      .collect())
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
   fn finds_consents_that_are_on() {
      let body = br#"{"usage_statistics":{"consented":true},"personalization":{"consented":false},"ads":{"consented":true}}"#;
      let mut on = consented(body).unwrap_or_default();
      on.sort();
      assert_eq!(on, ["ads", "usage_statistics"]);
   }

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
