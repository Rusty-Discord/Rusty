//! Native in-app notification banners over the root view.

use std::{
   sync::atomic::{
      AtomicU32,
      Ordering,
   },
   thread,
   time::{
      Duration,
      Instant,
   },
};

use phoenix_ui_mobile::{
   Node,
   Op,
   Prop,
   ViewKind,
   motion,
   prop,
   templates,
};
use phoenix_wire::Value;

use crate::{
   bridge,
   js::ui::{
      banner_closed,
      banner_press,
   },
   patches::{
      ACTIVE,
      BACKGROUND,
      Before,
      Draft,
      Handler,
      Patches,
      Place,
      Slot,
      SlotKind,
      patches,
      worker::{
         Job,
         queue,
      },
   },
};

/// What happens when the user taps an in-app notification banner.
pub enum BannerAction {
   None,
   ApplyUpdate,
   /// Opens the site, where iOS users patch a new IPA.
   OpenSite,
   /// Opens Rusty Manager, which installs Android's updates.
   OpenManager,
   JsCallback,
}

/// Specification for a native Discord in-app notification banner.
pub struct BannerSpec {
   pub id:          u32,
   pub title:       String,
   pub body:        Option<String>,
   pub icon:        Option<String>,
   pub accent:      Option<i64>,
   pub duration_ms: u64,
   pub action:      BannerAction,
   /// Drawn like Discord's own toast ("Link Copied!") instead of a
   /// notification banner.
   pub toast:       bool,
}

/// Shows a native Discord in-app notification banner at the top of the screen.
/// Returns the banner id so it can be dismissed early with [`dismiss_banner`].
pub fn show_banner(
   title: String,
   body: Option<String>,
   icon: Option<String>,
   accent: Option<i64>,
   duration_ms: u64,
   action: BannerAction,
) -> u32 {
   static NEXT: AtomicU32 = AtomicU32::new(1);
   let id = NEXT.fetch_add(1, Ordering::Relaxed);
   ACTIVE.store(true, Ordering::Release);
   queue(Job::ShowBanner(BannerSpec {
      id,
      title,
      body,
      icon,
      accent,
      duration_ms,
      action,
      toast: false,
   }));
   id
}

/// Shows `text` the way Discord shows its own toasts, with `icon` before it.
pub fn show_toast(text: String, icon: Option<String>, duration_ms: u64) -> u32 {
   static NEXT: AtomicU32 = AtomicU32::new(1 << 30);
   let id = NEXT.fetch_add(1, Ordering::Relaxed);
   ACTIVE.store(true, Ordering::Release);
   queue(Job::ShowBanner(BannerSpec {
      id,
      title: text,
      body: None,
      icon,
      accent: None,
      duration_ms,
      action: BannerAction::None,
      toast: true,
   }));
   id
}

/// Dismisses an in-app notification banner early if it is still visible.
pub fn dismiss_banner(id: u32) {
   queue(Job::DismissBanner(id));
}

/// Delay after the first `Op::Root` before showing cold-start banners so they
/// appear over the live screen rather than behind the splash animation.
const BANNER_STARTUP_DELAY: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct BannerQueue {
   startup:         Startup,
   pending:         Vec<BannerSpec>,
   flush_scheduled: bool,
}

#[derive(Default)]
enum Startup {
   #[default]
   NoRoot,
   Settling(Instant),
   Settled,
}

impl Startup {
   /// How long banners still wait, `None` before the root view exists.
   fn remaining(&mut self) -> Option<Duration> {
      match *self {
         Self::NoRoot => None,
         Self::Settling(since) => {
            let left = BANNER_STARTUP_DELAY.saturating_sub(since.elapsed());
            if left.is_zero() {
               *self = Self::Settled;
            }
            Some(left)
         },
         Self::Settled => Some(Duration::ZERO),
      }
   }
}

impl Patches {
   pub fn note_root_ready(&mut self) {
      let banners = &mut self.banner_queue;
      if matches!(banners.startup, Startup::NoRoot) {
         banners.startup = Startup::Settling(Instant::now());
      }
      if banners.pending.is_empty() || banners.flush_scheduled {
         return;
      }
      banners.flush_scheduled = true;
      let delay = banners.startup.remaining().unwrap_or_default();
      thread::spawn(move || {
         if !delay.is_zero() {
            thread::sleep(delay);
         }
         queue(Job::FlushBanners);
      });
   }

   pub fn show_banner(&mut self, spec: BannerSpec) -> Vec<Op> {
      let ready = self.mirror.root().is_some()
         && bridge::ready()
         && self.banner_queue.startup.remaining() == Some(Duration::ZERO);
      if !ready {
         self.banner_queue.pending.push(spec);
         if self.mirror.root().is_some() {
            self.note_root_ready();
         }
         return Vec::new();
      }
      self.open_banner(spec)
   }

   pub fn flush_banners(&mut self) -> Vec<Op> {
      self.banner_queue.flush_scheduled = false;
      if self.mirror.root().is_none() || !bridge::ready() {
         return Vec::new();
      }
      if self.banner_queue.startup.remaining() != Some(Duration::ZERO) {
         self.note_root_ready();
         return Vec::new();
      }
      let queued = std::mem::take(&mut self.banner_queue.pending);
      let mut out = Vec::new();
      for spec in queued {
         out.extend(self.open_banner(spec));
      }
      out
   }

   /// Attaches a native Phoenix `banner` overlay to the root view.
   fn open_banner(&mut self, spec: BannerSpec) -> Vec<Op> {
      let Some(root) = self.mirror.root() else {
         self.banner_queue.pending.push(spec);
         return Vec::new();
      };
      // Replace any currently visible banner so notifications don't pile up.
      let mut out = Vec::new();
      let existing = self
         .slots
         .iter()
         .filter_map(|slot| {
            match slot.kind {
               SlotKind::Banner(id) => Some(id),
               _ => None,
            }
         })
         // A toast already fading out finishes on its own.
         .filter(|id| !self.toasts.get(id).is_some_and(|toast| toast.leaving))
         .collect::<Vec<_>>();
      for old_id in existing {
         let (close_ops, _) = self.close_banner(old_id);
         out.extend(close_ops);
      }

      let id = spec.id;
      let announce = match spec.body.as_deref().filter(|text| !text.is_empty()) {
         Some(body) => format!("{}. {body}", spec.title),
         None => spec.title.clone(),
      };
      let icon_uri = spec
         .icon
         .unwrap_or_else(|| "res://ic_mana_puzzle_piece_plus".to_owned());
      let accent = spec.accent.unwrap_or(0xFF58_65F2);

      if spec.toast {
         out.extend(self.open_toast(id, root, &spec.title, icon_uri));
         if spec.duration_ms > 0 {
            let dur = Duration::from_millis(spec.duration_ms);
            thread::spawn(move || {
               thread::sleep(dur);
               queue(Job::DismissBanner(id));
            });
         }
         return out;
      }
      let banner = banner_view(id, announce, spec.title, spec.body, icon_uri, accent);

      let mut all = Vec::new();
      let banner_root = self.emit(banner, None, &mut out, &mut all);
      self.slots.push(Slot {
         kind: SlotKind::Banner(id),
         anchor: root,
         parent: root,
         before: Before::End,
         place: Place::Screen,
         roots: vec![banner_root],
         all,
      });
      self.banner_actions.insert(id, spec.action);
      out.push(Op::Children {
         id:  root,
         ids: self.merged(root),
      });
      if spec.duration_ms > 0 {
         let dur = Duration::from_millis(spec.duration_ms);
         thread::spawn(move || {
            thread::sleep(dur);
            queue(Job::DismissBanner(id));
         });
      }
      out
   }

   /// Draws Discord's own toast, as captured, on fresh motion slots, and runs
   /// its enter motion.
   fn open_toast(&mut self, id: u32, root: i32, text: &str, icon_uri: String) -> Vec<Op> {
      let native = &templates().native.toast;
      let count = i32::try_from(native.slots.len()).unwrap_or(0);
      let first = motion::fresh_slots(count);
      let remap = native.slots.iter().copied().zip(first..).collect::<Vec<_>>();
      let mut out = Vec::new();
      let mut all = Vec::new();
      let mut seen = Vec::new();
      let draft = toast_draft(&native.node, &remap, text, &icon_uri);
      let banner = self.emit_seen(draft, None, &mut out, &mut all, &mut seen);
      // Each view's portal is keyed by its own id, which the capture has as
      // its own.
      for op in &mut out {
         let Op::Create { id: made, props, .. } = op else {
            continue;
         };
         let Some(&(src, _)) = seen.iter().find(|(_, seen_id)| *seen_id == *made) else {
            continue;
         };
         let Ok(src) = i32::try_from(src) else {
            continue;
         };
         for (_, value) in props.iter_mut() {
            rebind(value, &[(PORTAL | src, PORTAL | *made)]);
         }
      }
      // The banner holds only the card, so everything else is the card's.
      let card_ids = all.iter().copied().filter(|made| *made != banner).collect();
      self.slots.push(Slot {
         kind: SlotKind::Banner(id),
         anchor: root,
         parent: root,
         before: Before::End,
         place: Place::Screen,
         roots: vec![banner],
         all,
      });
      self.banner_actions.insert(id, BannerAction::None);
      self.toasts.insert(id, Toast {
         banner,
         card: card_ids,
         slots: (first..first + count).collect(),
         leaving: false,
      });
      out.push(Op::Children {
         id:  root,
         ids: self.merged(root),
      });
      let mut enter = native.enter.clone();
      for word in &mut enter {
         *word = remap
            .iter()
            .find(|&&(from, _)| from == *word)
            .map_or(*word, |&(_, to)| to);
      }
      out.push(Op::Motion { words: enter });
      out
   }

   /// Starts a toast's exit the way Discord does: the card goes first and
   /// the host fades it out on its slots, and the banner holding it goes
   /// once that ran. `None` for a banner that is no toast or already left.
   fn leave_toast(&mut self, id: u32) -> Option<Vec<Op>> {
      let toast = self.toasts.get_mut(&id)?;
      if toast.leaving {
         return None;
      }
      toast.leaving = true;
      let (banner, card) = (toast.banner, std::mem::take(&mut toast.card));
      if let Some(slot) = self
         .slots
         .iter_mut()
         .find(|slot| slot.kind == SlotKind::Banner(id))
      {
         slot.all.retain(|made| !card.contains(made));
      }
      self.forget_ids(&card);
      thread::spawn(move || {
         thread::sleep(TOAST_EXIT);
         queue(Job::DismissBanner(id));
      });
      Some(vec![
         Op::Children {
            id:  banner,
            ids: Vec::new(),
         },
         Op::Delete { ids: card },
      ])
   }

   fn close_banner(&mut self, id: u32) -> (Vec<Op>, bool) {
      if let Some(ops) = self.leave_toast(id) {
         return (ops, false);
      }
      // Discord frees a toast's slots once it is gone.
      let freed = self.toasts.remove(&id).map(|toast| {
         Op::Motion {
            words: toast.slots.iter().flat_map(|&slot| [RELEASE, slot]).collect(),
         }
      });
      let (mut ops, had_js) = self.close_banner_now(id);
      ops.extend(freed);
      (ops, had_js)
   }

   fn close_banner_now(&mut self, id: u32) -> (Vec<Op>, bool) {
      let mut had_js = false;
      self.banner_queue.pending.retain(|spec| {
         if spec.id == id {
            if matches!(spec.action, BannerAction::JsCallback) {
               had_js = true;
            }
            false
         } else {
            true
         }
      });
      if matches!(
         self.banner_actions.remove(&id),
         Some(BannerAction::JsCallback)
      ) {
         had_js = true;
      }
      let Some(at) = self
         .slots
         .iter()
         .position(|slot| slot.kind == SlotKind::Banner(id))
      else {
         return (Vec::new(), had_js);
      };
      let slot = self.slots.remove(at);
      self.forget_ids(&slot.all);
      let mut out = Vec::new();
      if self.mirror.has_kids(slot.parent) {
         out.push(Op::Children {
            id:  slot.parent,
            ids: self.merged(slot.parent),
         });
      }
      out.push(Op::Delete { ids: slot.all });
      (out, had_js)
   }

   fn press_banner(&mut self, id: u32) -> (Vec<Op>, BannerAction) {
      let action = self
         .banner_actions
         .remove(&id)
         .unwrap_or(BannerAction::None);
      let (ops, _) = self.close_banner(id);
      (ops, action)
   }
}

fn banner_view(
   id: u32,
   announce: String,
   title: String,
   body: Option<String>,
   icon_uri: String,
   accent: i64,
) -> Draft {
   let badge = banner_badge(icon_uri, accent);
   let text_col = banner_text(title, body);
   let dismiss_btn = banner_dismiss(id);

   let body_hit = Draft {
      kind:  ViewKind::View,
      props: vec![
         (prop!("direction"), Value::Str("row".to_owned())),
         (prop!("flex"), Value::F64(1.0)),
         (prop!("align"), Value::Str("center".to_owned())),
         (Prop::GAP, Value::F64(12.0)),
         (Prop::PADDING, Value::Rect([12.0, 12.0, 6.0, 12.0])),
         (prop!("activeBackground"), Value::I64(0xFF2B_2D31)),
         (Prop::ROLE, Value::Str("button".to_owned())),
         (Prop::ACCESSIBILITY_LABEL, Value::Str(announce.clone())),
         (
            Prop::ACCESSIBILITY_ID,
            Value::Str("phoenix.in-app-notification.body".to_owned()),
         ),
         (Prop::ON, Value::Arr(vec![Value::Str("press".to_owned())])),
      ],
      kids:  vec![badge, text_col],
      press: Some(Handler::BannerPress(id)),
      src:   None,
   };

   let card = Draft {
      kind:  ViewKind::View,
      props: vec![
         (prop!("direction"), Value::Str("row".to_owned())),
         (prop!("width"), Value::Str("fill".to_owned())),
         (prop!("align"), Value::Str("center".to_owned())),
         (Prop::MARGIN, Value::Rect([12.0, 8.0, 12.0, 0.0])),
         (BACKGROUND, Value::I64(0xFF23_2428)),
         (Prop::RADIUS, Value::F64(16.0)),
         (prop!("clip"), Value::Bool(true)),
         (prop!("borderWidth"), Value::F64(1.0)),
         (prop!("borderColor"), Value::I64(0x26FF_FFFF)),
         (
            Prop::ACCESSIBILITY_ID,
            Value::Str("phoenix.in-app-notification".to_owned()),
         ),
      ],
      kids:  vec![body_hit, dismiss_btn],
      press: None,
      src:   None,
   };

   Draft {
      kind:  ViewKind::Banner,
      props: vec![
         (prop!("edge"), Value::Str("top".to_owned())),
         (prop!("passthrough"), Value::Bool(false)),
         (prop!("announce"), Value::Str(announce)),
         (prop!("announcePolite"), Value::Bool(true)),
      ],
      kids:  vec![card],
      press: None,
      src:   None,
   }
}

/// A toast on screen.
pub struct Toast {
   banner:  i32,
   /// The card and the views in it, deleted first so the host runs its exit.
   card:    Vec<i32>,
   slots:   Vec<i32>,
   leaving: bool,
}

const TOAST_ICON: u32 = 2535;
const TOAST_TEXT: u32 = 2536;
/// How long Discord's toast takes to fade out before its banner goes.
const TOAST_EXIT: Duration = Duration::from_millis(450);
/// The motion command Discord sends for a toast's slots once it is gone.
const RELEASE: i32 = 9;
/// Phoenix keys a view's portal by its id over this bit.
const PORTAL: i32 = 0x7000_0000;

/// `value` with the slot or portal words in `remap` replaced.
fn rebind(value: &mut Value, remap: &[(i32, i32)]) {
   let swap = |word: i32| {
      remap
         .iter()
         .find(|(from, _)| *from == word)
         .map_or(word, |&(_, to)| to)
   };
   match value {
      Value::Words(words) => {
         for word in words {
            *word = swap(*word);
         }
      },
      Value::Arr(items) => {
         for item in items {
            match item {
               Value::I32(word) => *word = swap(*word),
               Value::I64(word) => {
                  if let Ok(small) = i32::try_from(*word) {
                     *word = i64::from(swap(small));
                  }
               },
               _ => {},
            }
         }
      },
      _ => {},
   }
}

/// Discord's toast as captured ("Username Copied"), saying `text` with
/// `icon_uri` before it, its slots rebound by `remap`.
fn toast_draft(node: &Node, remap: &[(i32, i32)], text: &str, icon_uri: &str) -> Draft {
   let mut props = node.props.clone();
   for (_, value) in &mut props {
      rebind(value, remap);
   }
   let mut set = |key: Prop, value: Value| {
      match props.iter_mut().find(|(existing, _)| *existing == key) {
         Some((_, old)) => *old = value,
         None => props.push((key, value)),
      }
   };
   match node.src {
      Some(TOAST_TEXT) => set(Prop::TEXT, Value::Str(text.to_owned())),
      Some(TOAST_ICON) => set(Prop::URI, Value::Str(icon_uri.to_owned())),
      _ if node.kind == ViewKind::Banner => set(prop!("announce"), Value::Str(text.to_owned())),
      _ => {},
   }
   Draft {
      kind: node.kind.clone(),
      props,
      kids: node
         .kids
         .iter()
         .map(|kid| toast_draft(kid, remap, text, icon_uri))
         .collect(),
      press: None,
      src: node.src,
   }
}

fn banner_badge(icon_uri: String, accent: i64) -> Draft {
   let icon = Draft {
      kind:  ViewKind::Image,
      props: vec![
         (Prop::URI, Value::Str(icon_uri)),
         (prop!("width"), Value::F64(22.0)),
         (Prop::HEIGHT, Value::F64(22.0)),
         (Prop::TINT, Value::I64(0xFFFF_FFFF)),
         (prop!("scale"), Value::Str("fit".to_owned())),
      ],
      kids:  Vec::new(),
      press: None,
      src:   None,
   };
   Draft {
      kind:  ViewKind::View,
      props: vec![
         (prop!("width"), Value::F64(40.0)),
         (Prop::HEIGHT, Value::F64(40.0)),
         (Prop::RADIUS, Value::F64(20.0)),
         (BACKGROUND, Value::I64(accent)),
         (prop!("align"), Value::Str("center".to_owned())),
         (prop!("justify"), Value::Str("center".to_owned())),
      ],
      kids:  vec![icon],
      press: None,
      src:   None,
   }
}

fn banner_text(title: String, body: Option<String>) -> Draft {
   let mut text_kids = vec![Draft {
      kind:  ViewKind::Text,
      props: vec![
         (Prop::TEXT, Value::Str(title)),
         (Prop::COLOR, Value::I64(0xFFF2_F3F5)),
         (Prop::FONT_SIZE, Value::F64(15.0)),
         (prop!("fontWeight"), Value::I32(700)),
         (Prop::LINE_HEIGHT, Value::F64(19.0)),
         (prop!("maxLines"), Value::I32(1)),
         (prop!("ellipsize"), Value::Str("end".to_owned())),
      ],
      kids:  Vec::new(),
      press: None,
      src:   None,
   }];
   if let Some(body) = body.filter(|text| !text.is_empty()) {
      text_kids.push(Draft {
         kind:  ViewKind::Text,
         props: vec![
            (Prop::TEXT, Value::Str(body)),
            (Prop::COLOR, Value::I64(0xFFB5_BAC1)),
            (Prop::FONT_SIZE, Value::F64(13.0)),
            (prop!("fontWeight"), Value::I32(400)),
            (Prop::LINE_HEIGHT, Value::F64(17.0)),
            (prop!("maxLines"), Value::I32(2)),
            (prop!("ellipsize"), Value::Str("end".to_owned())),
         ],
         kids:  Vec::new(),
         press: None,
         src:   None,
      });
   }
   Draft {
      kind:  ViewKind::View,
      props: vec![
         (prop!("direction"), Value::Str("column".to_owned())),
         (prop!("flex"), Value::F64(1.0)),
         (Prop::GAP, Value::F64(2.0)),
      ],
      kids:  text_kids,
      press: None,
      src:   None,
   }
}

fn banner_dismiss(id: u32) -> Draft {
   let dismiss_icon = Draft {
      kind:  ViewKind::Image,
      props: vec![
         (Prop::URI, Value::Str("res://ic_mana_x_small".to_owned())),
         (prop!("width"), Value::F64(16.0)),
         (Prop::HEIGHT, Value::F64(16.0)),
         (Prop::TINT, Value::I64(0xFF94_9BA4)),
         (prop!("scale"), Value::Str("fit".to_owned())),
      ],
      kids:  Vec::new(),
      press: None,
      src:   None,
   };
   Draft {
      kind:  ViewKind::View,
      props: vec![
         (prop!("width"), Value::F64(36.0)),
         (Prop::HEIGHT, Value::F64(36.0)),
         (Prop::MARGIN, Value::Rect([0.0, 0.0, 8.0, 0.0])),
         (Prop::RADIUS, Value::F64(18.0)),
         (prop!("align"), Value::Str("center".to_owned())),
         (prop!("justify"), Value::Str("center".to_owned())),
         (prop!("activeBackground"), Value::I64(0x1AFF_FFFF)),
         (Prop::ROLE, Value::Str("button".to_owned())),
         (Prop::ACCESSIBILITY_LABEL, Value::Str("Dismiss".to_owned())),
         (
            Prop::ACCESSIBILITY_ID,
            Value::Str("phoenix.in-app-notification.dismiss".to_owned()),
         ),
         (Prop::ON, Value::Arr(vec![Value::Str("press".to_owned())])),
      ],
      kids:  vec![dismiss_icon],
      press: Some(Handler::BannerDismiss(id)),
      src:   None,
   }
}

pub fn dismiss(id: u32) -> Vec<Op> {
   let (ops, notify_js) = patches().close_banner(id);
   if notify_js && let Some(engine) = phoenix_runtime::engine() {
      banner_closed(&engine, id);
   }
   ops
}

pub fn pressed(id: u32) -> Vec<Op> {
   let (ops, action) = patches().press_banner(id);
   match action {
      BannerAction::None => {},
      BannerAction::ApplyUpdate => {
         phoenix_runtime::update::apply();
      },
      BannerAction::OpenSite => {
         if let Err(err) = crate::picker::open(phoenix_runtime::update::SITE) {
            log::error!("opening {}: {err}", phoenix_runtime::update::SITE);
         }
      },
      BannerAction::OpenManager => {
         #[cfg(target_os = "android")]
         crate::manager::open();
      },
      BannerAction::JsCallback => {
         if let Some(engine) = phoenix_runtime::engine() {
            banner_press(&engine, id);
         }
      },
   }
   ops
}
