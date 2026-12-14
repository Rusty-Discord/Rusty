//! Emoji packs, like Valenced's: Discord draws Unicode emoji as text in the
//! system's emoji font, and a pack swaps each for its own picture, drawn
//! inline the way Discord draws custom emoji (a `U+FFFC` span holding an
//! image). Packs are the built-in ones below, served by public CDNs, or ones
//! theme plugins register.

use phoenix_ui_mobile::{
   Op,
   Prop,
   ViewKind,
   get_prop,
   prop,
};
use phoenix_wire::Value;

/// How a pack names an emoji's picture from its code points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Naming {
   /// `1f44d-1f3fb`, without U+FE0F unless the emoji has a joiner, as Twemoji
   /// names them.
   Twemoji,
   /// Every code point, U+FE0F included, as emoji-datasource names them.
   Unified,
   /// `emoji_u1f44d_1f3fb`, without U+FE0F, as Noto names them.
   Noto,
   /// `1F44D-1F3FB` in capitals, without U+FE0F, as OpenMoji names them.
   OpenMoji,
}

/// A built-in pack: its id, its name and where its pictures are, with
/// `{}` for the emoji's file name.
pub struct Builtin {
   pub id:     &'static str,
   pub name:   &'static str,
   pub url:    &'static str,
   pub naming: Naming,
}

pub const BUILTIN: [Builtin; 5] = [
   Builtin {
      id:     "twemoji",
      name:   "Twemoji",
      url:    "https://cdn.jsdelivr.net/gh/jdecked/twemoji@15.1.0/assets/72x72/{}.png",
      naming: Naming::Twemoji,
   },
   Builtin {
      id:     "apple",
      name:   "Apple",
      url:    "https://cdn.jsdelivr.net/npm/emoji-datasource-apple@15.1.2/img/apple/64/{}.png",
      naming: Naming::Unified,
   },
   Builtin {
      id:     "google",
      name:   "Google",
      url:    "https://cdn.jsdelivr.net/npm/emoji-datasource-google@15.1.2/img/google/64/{}.png",
      naming: Naming::Unified,
   },
   Builtin {
      id:     "noto",
      name:   "Noto",
      url:    "https://cdn.jsdelivr.net/gh/googlefonts/noto-emoji@v2.047/png/128/{}.png",
      naming: Naming::Noto,
   },
   Builtin {
      id:     "openmoji",
      name:   "OpenMoji",
      url:    "https://cdn.jsdelivr.net/gh/hfg-gmuend/openmoji@15.1.0/color/618x618/{}.png",
      naming: Naming::OpenMoji,
   },
];

/// The pack in use: a URL with `{}` for the file name, and how files are
/// named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
   pub url:    String,
   pub naming: Naming,
}

impl Pack {
   /// The picture of 😀, to check a pack's link.
   #[must_use]
   pub fn sample(&self) -> String {
      self.picture(&['\u{1F600}'])
   }

   /// The picture of the emoji made of `chars`.
   fn picture(&self, chars: &[char]) -> String {
      let joined = chars.contains(&'\u{200D}');
      let hex = |upper: bool, sep: &str, keep_fe0f: bool| {
         chars
            .iter()
            .filter(|&&ch| keep_fe0f || ch != '\u{FE0F}')
            .map(|&ch| {
               if upper {
                  format!("{:X}", u32::from(ch))
               } else {
                  format!("{:x}", u32::from(ch))
               }
            })
            .collect::<Vec<_>>()
            .join(sep)
      };
      let file = match self.naming {
         Naming::Twemoji => hex(false, "-", joined),
         Naming::Unified => hex(false, "-", true),
         Naming::Noto => format!("emoji_u{}", hex(false, "_", false)),
         Naming::OpenMoji => hex(true, "-", false),
      };
      self.url.replace("{}", &file)
   }
}

const fn pictographic(ch: char) -> bool {
   matches!(ch as u32,
      0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2300..=0x23FF | 0x2B00..=0x2BFF
      | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x2190..=0x21FF | 0x2934 | 0x2935
      | 0x25AA..=0x25FE | 0x2122 | 0x2139 | 0x203C | 0x2049 | 0x00A9 | 0x00AE)
}

const fn regional(ch: char) -> bool {
   matches!(ch as u32, 0x1F1E6..=0x1F1FF)
}

const fn modifier(ch: char) -> bool {
   matches!(ch as u32, 0xFE0F | 0x20E3 | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F)
}

/// One run of text: plain, or one emoji's code points.
enum Run {
   Text(String),
   Emoji(Vec<char>),
}

/// `text` split into plain runs and emoji. Symbols that are text by default
/// (like © or ↔) count as emoji only with U+FE0F after them, and a digit,
/// `#` or `*` only as a keycap.
fn runs(text: &str) -> Vec<Run> {
   let chars = text.chars().collect::<Vec<_>>();
   let mut out = Vec::new();
   let mut plain = String::new();
   let mut at = 0;
   while at < chars.len() {
      let ch = chars[at];
      let next = chars.get(at + 1).copied();
      let keycap = (ch.is_ascii_digit() || ch == '#' || ch == '*')
         && (next == Some('\u{20E3}')
            || (next == Some('\u{FE0F}') && chars.get(at + 2) == Some(&'\u{20E3}')));
      let text_default = (ch as u32) < 0x2600 || matches!(ch as u32, 0x2B00..=0x2BFF);
      let starts = keycap
         || regional(ch)
         || (pictographic(ch) && (!text_default || next == Some('\u{FE0F}')));
      if !starts {
         plain.push(ch);
         at += 1;
         continue;
      }
      let mut emoji = vec![ch];
      at += 1;
      if regional(ch) && chars.get(at).copied().is_some_and(regional) {
         emoji.push(chars[at]);
         at += 1;
      }
      loop {
         while let Some(&next) = chars.get(at)
            && modifier(next)
         {
            emoji.push(next);
            at += 1;
         }
         if chars.get(at) == Some(&'\u{200D}')
            && let Some(&joined) = chars.get(at + 1)
            && pictographic(joined)
         {
            emoji.extend([chars[at], joined]);
            at += 2;
            continue;
         }
         break;
      }
      if !plain.is_empty() {
         out.push(Run::Text(std::mem::take(&mut plain)));
      }
      out.push(Run::Emoji(emoji));
   }
   if !plain.is_empty() {
      out.push(Run::Text(plain));
   }
   out
}

fn has_emoji(text: &str) -> bool {
   text.chars().any(|ch| pictographic(ch) || regional(ch))
      && runs(text).iter().any(|run| matches!(run, Run::Emoji(_)))
}

/// A span drawing `emoji` from `pack` at `size`, with `attrs`, the span's
/// other fields.
fn picture_span(pack: &Pack, emoji: &[char], size: f64, attrs: &[(phoenix_wire::Key, Value)]) -> Value {
   let mut fields = attrs.to_vec();
   fields.push((Prop::TEXT.key(), Value::Str("\u{FFFC}".to_owned())));
   fields.push((
      prop!("image").key(),
      Value::Obj(vec![
         (Prop::URI.key(), Value::Str(pack.picture(emoji))),
         (prop!("size").key(), Value::F64(size)),
         (prop!("belowBaseline").key(), Value::F64(size * 0.18)),
      ]),
   ));
   Value::Obj(fields)
}

/// `text` as spans, each emoji a picture, the rest keeping `attrs`.
fn split_span(pack: &Pack, text: &str, size: f64, attrs: &[(phoenix_wire::Key, Value)]) -> Vec<Value> {
   runs(text)
      .into_iter()
      .map(|run| {
         match run {
            Run::Text(plain) => {
               let mut fields = attrs.to_vec();
               fields.push((Prop::TEXT.key(), Value::Str(plain)));
               Value::Obj(fields)
            },
            Run::Emoji(emoji) => picture_span(pack, &emoji, size, attrs),
         }
      })
      .collect()
}

/// The emoji `text` is, when it is one emoji and nothing else (the object
/// character a picture span carries aside).
fn single_emoji(text: &str) -> Option<Vec<char>> {
   let text = text.replace('\u{FFFC}', "");
   let mut found = runs(text.trim()).into_iter();
   match (found.next(), found.next()) {
      (Some(Run::Emoji(emoji)), None) => Some(emoji),
      _ => None,
   }
}

/// Discord's custom emoji, which keep their own pictures.
fn custom(uri: &str) -> bool {
   uri.contains("/emojis/")
}

/// Points the picture in `image`, a span's `image` object, at `pack`'s
/// picture of `emoji`. Whether it changed.
fn swap_image(pack: &Pack, image: &mut Value, emoji: &[char]) -> bool {
   let Value::Obj(fields) = image else {
      return false;
   };
   let Some((_, Value::Str(uri))) = fields.iter_mut().find(|(key, _)| *key == Prop::URI.key())
   else {
      return false;
   };
   if custom(uri) {
      return false;
   }
   let picture = pack.picture(emoji);
   if *uri == picture {
      return false;
   }
   report::swapped(uri, &picture);
   *uri = picture;
   true
}

/// Rewrites spans in `spans` that hold emoji. Whether any did.
fn rewrite_spans(pack: &Pack, spans: &mut Vec<Value>, size: f64) -> bool {
   let mut changed = false;
   let mut out = Vec::with_capacity(spans.len());
   for mut span in spans.drain(..) {
      let Value::Obj(fields) = &mut span else {
         out.push(span);
         continue;
      };
      let text = fields.iter().find_map(|(key, value)| {
         match value {
            Value::Str(text) if *key == Prop::TEXT.key() => Some(text.clone()),
            _ => None,
         }
      });
      // Discord draws many emoji itself, as a picture span: the pack's
      // picture takes its place when the span says which emoji it is.
      if let Some((_, image)) = fields.iter_mut().find(|(key, _)| *key == prop!("image").key()) {
         match text.as_deref().and_then(single_emoji) {
            Some(emoji) => changed |= swap_image(pack, image, &emoji),
            None => report::kept(image),
         }
         out.push(span);
         continue;
      }
      match text {
         Some(text) if has_emoji(&text) => {
            let attrs = fields
               .iter()
               .filter(|(key, _)| *key != Prop::TEXT.key())
               .cloned()
               .collect::<Vec<_>>();
            out.extend(split_span(pack, &text, size, &attrs));
            report::drawn(pack, &text);
            changed = true;
         },
         _ => out.push(span),
      }
   }
   *spans = out;
   changed
}

/// The host of the pack in use, so [`loads`] can tell the host's answers
/// about its pictures from the rest.
static HOST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn watch_host(pack: &Pack) {
   let host = pack
      .url
      .split_once("://")
      .and_then(|(_, rest)| rest.split('/').next())
      .unwrap_or_default();
   let mut known = HOST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
   if *known != host {
      host.clone_into(&mut known);
   }
}

/// Writes to the Console what the host says about a pack picture (an image
/// that loaded or failed), so a pack whose pictures never load shows why.
/// `frame` is a dispatch frame from the host.
pub fn loads(frame: &[u8]) {
   let host = HOST.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
   if host.is_empty() || memchr::memmem::find(frame, host.as_bytes()).is_none() {
      return;
   }
   let Ok(items) = phoenix_wire::decode_dispatch(frame) else {
      return;
   };
   for item in items {
      let phoenix_wire::DispatchEvent::Host { event, args, .. } = item.event else {
         continue;
      };
      let mut said = format!("{args:?}");
      if said.len() > 300 {
         let mut cut = 300;
         while !said.is_char_boundary(cut) {
            cut -= 1;
         }
         said.truncate(cut);
      }
      report::host_said(event, &said);
   }
}

/// Lines in Rusty's Console saying what the emoji pack met, so a pack that
/// changes nothing can be told apart from one whose pictures don't load.
/// Only code points and the start of picture links are written, never text.
mod report {
   use std::sync::Mutex;

   use phoenix_ui_mobile::Prop;
   use phoenix_wire::Value;

   /// Each kind of line is written once per run, at most this many in all.
   const MAX: usize = 16;
   static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());

   fn once(key: String, line: impl FnOnce() -> String) {
      let mut said = SAID.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
      if said.len() >= MAX || said.contains(&key) {
         return;
      }
      said.push(key);
      drop(said);
      log::info!("emoji pack: {}", line());
   }

   /// `uri` up to its first path segment, without a query.
   fn prefix(uri: &str) -> String {
      let uri = uri.split(['?', '#']).next().unwrap_or(uri);
      let (scheme, rest) = uri.split_once("://").unwrap_or(("", uri));
      let mut parts = rest.split('/');
      let host = parts.next().unwrap_or_default();
      match parts.next() {
         Some(first) => format!("{scheme}://{host}/{first}/…"),
         None => format!("{scheme}://{host}"),
      }
   }

   fn points(text: &str) -> String {
      text
         .chars()
         .filter(|ch| !ch.is_alphanumeric() && !ch.is_whitespace())
         .take(8)
         .map(|ch| format!("U+{:04X}", u32::from(ch)))
         .collect::<Vec<_>>()
         .join(" ")
   }

   pub(super) fn drawn(pack: &super::Pack, text: &str) {
      once("drawn".to_owned(), || {
         format!(
            "drawing emoji in text as pictures from {} (first: {})",
            prefix(&pack.url),
            points(text)
         )
      });
   }

   pub(super) fn swapped(from: &str, to: &str) {
      let from = prefix(from);
      once(format!("swap {from}"), || {
         format!("replacing Discord's emoji pictures from {from} with {}", prefix(to))
      });
   }

   pub(super) fn kept(image: &Value) {
      let Value::Obj(fields) = image else {
         return;
      };
      let Some((_, Value::Str(uri))) = fields.iter().find(|(key, _)| *key == Prop::URI.key())
      else {
         return;
      };
      if super::custom(uri) || uri.starts_with("res://ic_") {
         return;
      }
      let from = prefix(uri);
      once(format!("kept {from}"), || {
         format!("left a picture from {from} alone: it doesn't say which emoji it is")
      });
   }

   pub(super) fn host_said(event: u16, args: &str) {
      once(format!("host {event}"), || {
         format!("the host answered event {event} about a pack picture: {args}")
      });
   }

   pub(super) fn image_view(from: &str, to: &str) {
      let from = prefix(from);
      once(format!("view {from}"), || {
         format!("replacing emoji images from {from} with {}", prefix(to))
      });
   }
}

/// Text views this gave spans in place of their text, so an update that sets
/// plain text on one clears them again.
static PICTURED: std::sync::Mutex<Option<std::collections::HashSet<i32>>> =
   std::sync::Mutex::new(None);

/// Swaps the emoji in `ops`' text for `pack`'s pictures. Whether anything
/// changed.
///
/// A text view draws its `text` over its `spans` when it has both, so a view
/// given spans loses its text. The chat's rows are recycled: an update that
/// sets new text on a row this drew spans on clears them, or the row would
/// keep the last message's pictures.
pub fn apply(ops: &mut [Op], pack: &Pack) -> bool {
   watch_host(pack);
   let mut guard = PICTURED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
   let pictured = guard.get_or_insert_with(Default::default);
   let mut changed = false;
   for op in ops {
      let (id, create, text_view, props) = match op {
         Op::Create { id, kind, props } => (*id, true, *kind == ViewKind::Text, props),
         Op::Update { id, props } => (*id, false, true, props),
         Op::Delete { ids } => {
            for id in ids.iter() {
               pictured.remove(id);
            }
            continue;
         },
         _ => continue,
      };
      let size = match get_prop(props, Prop::FONT_SIZE) {
         Some(Value::F64(size)) => *size,
         _ => 16.0,
      } * 1.15;
      // An image Discord labels with the emoji it shows, as reactions and the
      // picker draw them.
      let label = props.iter().find_map(|(key, value)| {
         match value {
            Value::Str(label) if *key == Prop::ACCESSIBILITY_LABEL => single_emoji(label),
            _ => None,
         }
      });
      if let Some(emoji) = label
         && let Some((_, Value::Str(uri))) = props.iter_mut().find(|(key, _)| *key == Prop::URI)
         && !custom(uri)
         && !uri.starts_with("res://ic_")
      {
         let picture = pack.picture(&emoji);
         if *uri != picture {
            report::image_view(uri, &picture);
            *uri = picture;
            changed = true;
         }
      }
      let spans = props.iter_mut().find(|(key, _)| *key == prop!("spans"));
      if let Some((_, Value::Arr(spans))) = spans {
         changed |= rewrite_spans(pack, spans, size);
         continue;
      }
      if !text_view {
         continue;
      }
      let Some(at) = props.iter().position(|(key, _)| *key == Prop::TEXT) else {
         continue;
      };
      let Value::Str(text) = &props[at].1 else {
         continue;
      };
      if has_emoji(text) {
         report::drawn(pack, text);
         let spans = split_span(pack, text, size, &[]);
         if create {
            props.remove(at);
         } else {
            props[at].1 = Value::Null;
         }
         props.push((prop!("spans"), Value::Arr(spans)));
         pictured.insert(id);
         changed = true;
      } else if !create && pictured.remove(&id) {
         props.push((prop!("spans"), Value::Null));
         changed = true;
      }
   }
   changed
}

#[cfg(test)]
mod tests {
   use super::*;

   fn emoji_of(text: &str) -> Vec<String> {
      runs(text)
         .into_iter()
         .filter_map(|run| {
            match run {
               Run::Emoji(chars) => Some(chars.iter().collect()),
               Run::Text(_) => None,
            }
         })
         .collect()
   }

   #[test]
   fn finds_emoji() {
      assert_eq!(emoji_of("hi 👍🏻 there ❤️"), ["👍🏻", "❤️"]);
      assert_eq!(emoji_of("👨‍👩‍👧 🇷🇴 1️⃣"), ["👨‍👩‍👧", "🇷🇴", "1️⃣"]);
      assert!(emoji_of("© 2026 -> ok").is_empty());
   }

   #[test]
   fn names_pictures() {
      let pack = |naming| Pack {
         url: "{}".to_owned(),
         naming,
      };
      let heart = ['\u{2764}', '\u{FE0F}'];
      assert_eq!(pack(Naming::Twemoji).picture(&heart), "2764");
      assert_eq!(pack(Naming::Unified).picture(&heart), "2764-fe0f");
      assert_eq!(pack(Naming::Noto).picture(&heart), "emoji_u2764");
      assert_eq!(pack(Naming::OpenMoji).picture(&heart), "2764");
   }
}
