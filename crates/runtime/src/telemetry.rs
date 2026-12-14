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
      TRIES.store(0, Ordering::Relaxed);
      revoke_consents_later();
   } else {
      restore_consents_later();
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

/// What the blocker turned off in Data & Privacy, so turning it off turns
/// those back on, and nothing the user had off already.
const TURNED_OFF_FILE: &str = "telemetry-turned-off.json";

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct TurnedOff {
   /// Consents (`usage_statistics`, `personalization`, ...) it revoked.
   #[serde(default)]
   consents:  Vec<String>,
   /// Whether it set "Use third-party data to personalize Sponsored
   /// Content" off.
   #[serde(default)]
   quests_3p: bool,
}

fn turned_off_path() -> Option<std::path::PathBuf> {
   crate::state().map(|state| state.home.join(TURNED_OFF_FILE))
}

fn read_turned_off() -> TurnedOff {
   turned_off_path()
      .and_then(|path| std::fs::read(path).ok())
      .and_then(|bytes| serde_json::from_slice(&bytes).ok())
      .unwrap_or_default()
}

fn write_turned_off(turned: &TurnedOff) {
   if let Some(path) = turned_off_path()
      && let Ok(bytes) = serde_json::to_vec(turned)
      && let Err(err) = std::fs::write(&path, bytes)
   {
      log::warn!("telemetry: {}: {err}", path.display());
   }
}

/// Turns off, once a start and while the blocker is on, every switch in
/// Discord's Data & Privacy that lets it use your data: the consents it
/// lists (improving Discord, personalization and any it adds later) and
/// third-party data for Sponsored Content. Call it once Discord's own requests
/// carry a session. The requests go out through Discord's own client, as its
/// switches send them.
pub fn revoke_consents_later() {
   if !blocking() || REVOKED.swap(true, Ordering::AcqRel) {
      return;
   }
   std::thread::spawn(|| {
      if let Err(err) = revoke_consents() {
         log::warn!("telemetry: Data & Privacy: {err}");
         // A later request tries again, a few times a start at most.
         if TRIES.fetch_add(1, Ordering::AcqRel) < 3 {
            REVOKED.store(false, Ordering::Release);
         }
      }
   });
}

/// Turns back on what the blocker turned off, when the user turns it off.
fn restore_consents_later() {
   std::thread::spawn(|| {
      let turned = read_turned_off();
      let mut failed = None;
      if !turned.consents.is_empty()
         && let Err(err) = set_consents(&turned.consents, true)
      {
         failed = Some(err);
      }
      if turned.quests_3p
         && let Err(err) = set_quests_3p_opt_out(false)
      {
         failed = Some(err);
      }
      match failed {
         Some(err) => log::warn!("telemetry: turning Data & Privacy back on: {err}"),
         None => {
            if let Some(path) = turned_off_path() {
               let _ = std::fs::remove_file(path);
            }
            log::info!("telemetry: turned Data & Privacy back as it was");
         },
      }
   });
}

const CONSENT: &str = "/users/@me/consent";
/// Discord's preloaded settings, a protobuf it reads and patches by top-level
/// field.
const SETTINGS: &str = "/users/@me/settings-proto/1";

fn json_headers() -> Vec<(String, String)> {
   vec![("Content-Type".to_owned(), "application/json".to_owned())]
}

fn send(method: &str, path: &str, body: Vec<u8>) -> Result<Vec<u8>, String> {
   let headers = if body.is_empty() { Vec::new() } else { json_headers() };
   let answer = crate::discord::send(method, path, headers, body).map_err(|err| err.to_string())?;
   if !(200..300).contains(&answer.status) {
      return Err(format!("{method} {path} answered {}", answer.status));
   }
   Ok(answer.body)
}

fn revoke_consents() -> Result<(), String> {
   let mut turned = read_turned_off();
   let body = send("GET", CONSENT, Vec::new())?;
   let on = consented(&body)?;
   if !on.is_empty() {
      set_consents(&on, false)?;
      log::info!("telemetry: turned off Discord's consents {on:?}");
      for name in on {
         if !turned.consents.contains(&name) {
            turned.consents.push(name);
         }
      }
      write_turned_off(&turned);
   }
   if !turned.quests_3p && !quests_3p_opted_out()? {
      set_quests_3p_opt_out(true)?;
      turned.quests_3p = true;
      write_turned_off(&turned);
      log::info!("telemetry: turned off third-party data for Sponsored Content");
   }
   Ok(())
}

fn set_consents(names: &[String], on: bool) -> Result<(), String> {
   let body = if on {
      serde_json::json!({ "grant": names, "revoke": [] })
   } else {
      serde_json::json!({ "grant": [], "revoke": names })
   };
   send("POST", CONSENT, body.to_string().into_bytes()).map(drop)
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

/// `PreloadedUserSettings.privacy`.
const PRIVACY: u64 = 8;
/// `PrivacySettings.quests_3p_data_opted_out`, a `BoolValue`.
const QUESTS_3P: u64 = 30;

fn preloaded() -> Result<Vec<u8>, String> {
   use base64::Engine as _;
   let body = send("GET", SETTINGS, Vec::new())?;
   let answer = serde_json::from_slice::<serde_json::Value>(&body)
      .map_err(|err| format!("unreadable settings: {err}"))?;
   let encoded = answer.get("settings").and_then(serde_json::Value::as_str).unwrap_or_default();
   base64::engine::general_purpose::STANDARD
      .decode(encoded)
      .map_err(|err| format!("unreadable settings: {err}"))
}

fn privacy_of(settings: &[u8]) -> Result<Vec<u8>, String> {
   Ok(proto::fields(settings)?
      .into_iter()
      .filter(|field| field.number == PRIVACY)
      .flat_map(|field| field.bytes.to_vec())
      .collect())
}

fn quests_3p_opted_out() -> Result<bool, String> {
   let privacy = privacy_of(&preloaded()?)?;
   let wrapper = proto::fields(&privacy)?
      .into_iter()
      .rfind(|field| field.number == QUESTS_3P)
      .map(|field| field.bytes.to_vec());
   Ok(wrapper.is_some_and(|value| proto::bool_value(&value)))
}

/// Sets "Use third-party data to personalize Sponsored Content" off (`true`)
/// or on, sending the whole privacy field back with only that changed, since
/// Discord resets what a patched top-level field leaves out.
fn set_quests_3p_opt_out(opted_out: bool) -> Result<(), String> {
   use base64::Engine as _;
   let privacy = privacy_of(&preloaded()?)?;
   let mut kept = proto::without(&privacy, QUESTS_3P)?;
   let wrapper: &[u8] = if opted_out { &[0x08, 0x01] } else { &[] };
   proto::put_bytes(&mut kept, QUESTS_3P, wrapper);
   let mut settings = Vec::new();
   proto::put_bytes(&mut settings, PRIVACY, &kept);
   let encoded = base64::engine::general_purpose::STANDARD.encode(settings);
   let body = serde_json::json!({ "settings": encoded }).to_string().into_bytes();
   send("PATCH", SETTINGS, body).map(drop)
}

/// Just enough protobuf to change one field and keep every other byte.
mod proto {
   pub struct Field<'a> {
      pub number: u64,
      /// The whole field, tag included.
      pub raw:    &'a [u8],
      /// A length-delimited field's payload; empty for other wire types.
      pub bytes:  &'a [u8],
   }

   fn varint(data: &[u8], at: &mut usize) -> Result<u64, String> {
      let mut value = 0u64;
      for shift in (0..64).step_by(7) {
         let byte = *data.get(*at).ok_or("cut short")?;
         *at += 1;
         value |= u64::from(byte & 0x7F) << shift;
         if byte & 0x80 == 0 {
            return Ok(value);
         }
      }
      Err("varint too long".to_owned())
   }

   pub fn fields(data: &[u8]) -> Result<Vec<Field<'_>>, String> {
      let mut out = Vec::new();
      let mut at = 0;
      while at < data.len() {
         let start = at;
         let tag = varint(data, &mut at)?;
         let (number, wire) = (tag >> 3, tag & 7);
         let mut bytes: &[u8] = &[];
         match wire {
            0 => {
               varint(data, &mut at)?;
            },
            1 => at += 8,
            2 => {
               let len = usize::try_from(varint(data, &mut at)?).map_err(|_| "too long")?;
               bytes = data.get(at..at + len).ok_or("cut short")?;
               at += len;
            },
            5 => at += 4,
            _ => return Err(format!("wire type {wire}")),
         }
         let raw = data.get(start..at).ok_or("cut short")?;
         out.push(Field { number, raw, bytes });
      }
      Ok(out)
   }

   /// `data` without field `number`.
   pub fn without(data: &[u8], number: u64) -> Result<Vec<u8>, String> {
      Ok(fields(data)?
         .into_iter()
         .filter(|field| field.number != number)
         .flat_map(|field| field.raw.to_vec())
         .collect())
   }

   fn put_varint(out: &mut Vec<u8>, mut value: u64) {
      while value >= 0x80 {
         #[expect(clippy::cast_possible_truncation, reason = "masked to 7 bits")]
         out.push((value as u8 & 0x7F) | 0x80);
         value >>= 7;
      }
      #[expect(clippy::cast_possible_truncation, reason = "under 0x80")]
      out.push(value as u8);
   }

   pub fn put_bytes(out: &mut Vec<u8>, number: u64, bytes: &[u8]) {
      put_varint(out, (number << 3) | 2);
      put_varint(out, bytes.len() as u64);
      out.extend_from_slice(bytes);
   }

   /// A `google.protobuf.BoolValue`'s value.
   pub fn bool_value(wrapper: &[u8]) -> bool {
      let mut at = 0;
      let mut value = false;
      while at < wrapper.len() {
         let Ok(tag) = varint(wrapper, &mut at) else {
            return value;
         };
         let Ok(read) = varint(wrapper, &mut at) else {
            return value;
         };
         if tag == 0x08 {
            value = read != 0;
         }
      }
      value
   }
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
   fn changes_one_proto_field_and_keeps_the_rest() {
      // Field 1 varint 5, field 30 BoolValue true, field 2 bytes "ab".
      let privacy = [0x08, 0x05, 0xF2, 0x01, 0x02, 0x08, 0x01, 0x12, 0x02, b'a', b'b'];
      let kept = proto::without(&privacy, QUESTS_3P).unwrap_or_default();
      assert_eq!(kept, [0x08, 0x05, 0x12, 0x02, b'a', b'b']);
      let wrapper = proto::fields(&privacy)
         .unwrap_or_default()
         .into_iter()
         .find(|field| field.number == QUESTS_3P)
         .map(|field| field.bytes.to_vec())
         .unwrap_or_default();
      assert!(proto::bool_value(&wrapper));
      let mut out = Vec::new();
      proto::put_bytes(&mut out, QUESTS_3P, &[]);
      assert_eq!(out, [0xF2, 0x01, 0x00]);
   }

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
