//! Sunbird stylesheets and JSON manifests painted into Phoenix mobile color
//! tables.
//!
//! Theming is [`Off`] on a build whose tables are not found or do not fit the
//! slot list Sunbird ships, and every other part of Sunbird runs as before.
//! Painting always starts from Phoenix's stock colors, so applying the same
//! theme twice changes nothing and no theme is exactly stock.
//!
//! Rusty paints its own color themes here and keeps its own Themes pages, so
//! Sunbird's page helpers (health, looks import and download) stay unused;
//! they are kept as Sunbird has them, so upstream changes merge cleanly.
#![allow(dead_code, reason = "Sunbird's Themes page helpers, unused by Rusty's pages")]

mod live;
pub mod looks;
mod tables;

use std::{
   path::{
      Path,
      PathBuf,
   },
   sync::{
      Mutex,
      OnceLock,
      PoisonError,
   },
   time::Instant,
};

use phoenix_hook::image::Image;
use phoenix_sigs::locate::mobile_theme::BASES;
use phoenix_themes::{
   ThemeSpec,
   load_active_spec,
   load_config,
   color::Color,
   mobile::{
      Base,
      Painted,
      Rgba,
      from_rgba,
      to_rgba,
   },
};
use phoenix_wire::{
   HostCall,
   Value,
   decode_dispatch,
};
pub use tables::Off;
use tables::Tables;

use crate::{
   bridge::Action,
   host::{
      self,
      Event,
      Field,
   },
};

static TABLES: OnceLock<Result<Tables, Off>> = OnceLock::new();

/// What the theme showing painted.
static PAINTED: Mutex<Option<Painted>> = Mutex::new(None);

/// The layers painted last, so Rusty's color theme can repaint over them.
static LAYERS: Mutex<Vec<ThemeSpec>> = Mutex::new(Vec::new());

/// `painted` with Rusty's color theme over it: every slot through
/// [`crate::theming::table_color`], so the whole app takes the theme from its
/// first frame, wherever Discord draws a color from.
fn with_rusty_colors(mut painted: Painted) -> Painted {
   for table in &mut painted.tables {
      for slot in table.iter_mut() {
         let color = from_rgba(*slot);
         let argb = u32::from(color.a) << 24
            | u32::from(color.r) << 16
            | u32::from(color.g) << 8
            | u32::from(color.b);
         let themed = crate::theming::table_color(argb);
         if themed != argb {
            let [a, r, g, b] = themed.to_be_bytes();
            *slot = to_rgba(Color::rgba(r, g, b, a));
         }
      }
   }
   painted
}

/// Paints the tables again over the last layers, for a new pick of Rusty's
/// color theme or a theme plugin that registered or went away. Live where
/// Phoenix redraws.
pub fn repaint() {
   let layers = LAYERS.lock().unwrap_or_else(PoisonError::into_inner).clone();
   let Ok(tables) = ready() else {
      return;
   };
   // A repaint that changes nothing would still pulse the screen, and a live
   // change reaches only what Phoenix redraws: skip it.
   let painted = with_rusty_colors(tables.map.paint(&layers));
   let same = PAINTED
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .as_ref()
      .is_some_and(|shown| shown.tables == painted.tables);
   if same {
      return;
   }
   log::info!("themes: repainting the color tables for a new color theme");
   let shown = painted.tables.clone();
   *PAINTED.lock().unwrap_or_else(PoisonError::into_inner) = Some(painted);
   live::show(shown);
}

pub fn themes_dir(home: &Path) -> PathBuf {
   home.join("themes")
}

fn config_path(home: &Path) -> PathBuf {
   home.join("themes.json")
}

/// Finds the tables, paints the saved theme into the copies and repoints
/// Phoenix at them. Runs once, before the guest's first render where it can:
/// from the loader's constructor on Android, and ahead of the bridge on iOS.
pub fn start(image: &'static Image<'static>, home: &Path) {
   let began = Instant::now();
   let found = Tables::find(image);
   let located = began.elapsed();
   let result = found.and_then(|tables| {
      let spec = load_active_spec(&themes_dir(home), &load_config(&config_path(home)));
      spec.as_slice().clone_into(&mut LAYERS.lock().unwrap_or_else(PoisonError::into_inner));
      let painted = with_rusty_colors(tables.map.paint(spec.as_slice()));
      log::info!(
         "themes: painting Rusty's color theme {} from the first frame",
         crate::theming::colors().id
      );
      // SAFETY: the pointer words still hold the const tables, so nothing
      // reads the buffers yet.
      unsafe { tables.write(&painted.tables) };
      tables.swap(image)?;
      *PAINTED.lock().unwrap_or_else(PoisonError::into_inner) = Some(painted);
      Ok(tables)
   });
   match &result {
      Ok(_) => {
         log::info!(
            "themes: swapped the color tables (locate {:.1} ms, paint and swap {:.1} ms)",
            located.as_secs_f64() * 1000.0,
            began.elapsed().saturating_sub(located).as_secs_f64() * 1000.0
         );
      },
      Err(off) => log::warn!("themes: off, {off}"),
   }
   let _ = TABLES.set(result);
}

fn ready() -> Result<&'static Tables, Off> {
   match TABLES.get() {
      Some(Ok(tables)) => Ok(tables),
      Some(Err(off)) => Err(off.clone()),
      None => Err(Off::NotFound("Sunbird has not started".to_owned())),
   }
}

/// Paints `layers` over stock and shows them, live where Phoenix redraws.
pub fn show(layers: &[ThemeSpec]) -> Result<(), Off> {
   let tables = ready()?;
   layers.clone_into(&mut LAYERS.lock().unwrap_or_else(PoisonError::into_inner));
   let painted = with_rusty_colors(tables.map.paint(layers));
   let shown = painted.tables.clone();
   *PAINTED.lock().unwrap_or_else(PoisonError::into_inner) = Some(painted);
   live::show(shown);
   Ok(())
}

/// Advances a theme change. Runs on the guest thread as each dispatch starts.
pub fn tick() {
   if let Some(Ok(tables)) = TABLES.get() {
      live::tick(tables);
   }
}

/// Watches a dispatch frame for the host's `@appearance` events, before the
/// guest handles them.
pub fn observe(payload: &[u8]) {
   let (Some(Ok(tables)), Some(event)) = (
      TABLES.get(),
      host::table().and_then(|table| table.event(Event::Appearance)),
   ) else {
      return;
   };
   let [low, high] = event.to_le_bytes();
   // A host event frame starts with kind 3, a zero byte, module 0 and the
   // event, which skips decoding every other frame.
   if memchr::memmem::find(payload, &[3, 0, 0, 0, low, high]).is_none() {
      return;
   }
   let Ok(items) = decode_dispatch(payload) else {
      return;
   };
   for item in items {
      if let phoenix_wire::DispatchEvent::Host {
         event: got, args, ..
      } = item.event
         && got == event
         && let Some(&Value::Bool(dark)) = host::field(&args, Field::Dark)
      {
         live::appeared(tables, dark);
      }
   }
}

/// What the host gets of an `AppState.setTheme` call. The interim call an
/// appearance pulse causes is dropped, so the system bars never flip. While a
/// theme repaints the background, the fields no table feeds follow it: the
/// window background, and the dark and bar-icon flags.
pub fn set_theme(frame: &[u8]) -> Action {
   let (Ok(tables), Some(host)) = (ready(), host::table()) else {
      return Action::Pass;
   };
   let (Some(dark_key), Some(background_key)) =
      (host.key(Field::Dark), host.key(Field::Background))
   else {
      return Action::Pass;
   };
   // The Themes page's notice follows the base the guest moves to.
   live::look_again();
   let Ok(mut call) = HostCall::decode(frame) else {
      return Action::Pass;
   };
   let Some(&Value::Bool(dark)) = call.args.field(dark_key) else {
      return Action::Pass;
   };
   if live::interim(dark) {
      return Action::Drop;
   }
   let Some(background) = call.args.field(background_key).cloned() else {
      return Action::Pass;
   };
   let Some(color) = argb(&background) else {
      return Action::Pass;
   };
   // A background the theme left alone keeps Discord's own call.
   if stock_backgrounds(tables).any(|stock| near(stock, color)) {
      return Action::Pass;
   }
   // The host lights the bars' icons when either flag is set, and keeps
   // `dark` for the next start's splash screen.
   let want_dark = luminance(color) < 0.5;
   let window = host.key(Field::WindowBackground);
   let bar_icons = [Field::LightBarIcons, Field::StatusBarLight].map(|field| host.key(field));
   let Value::Obj(fields) = &mut call.args else {
      return Action::Pass;
   };
   for (key, value) in fields {
      if Some(*key) == window {
         *value = background.clone();
      } else if (*key == dark_key || bar_icons.contains(&Some(*key)))
         && let Value::Bool(flag) = value
      {
         *flag = want_dark;
      }
   }
   Action::Replace(call.encode())
}

/// Phoenix's own `background_base_lowest`, which `setTheme` sends as its
/// background, in each base.
fn stock_backgrounds(tables: &Tables) -> impl Iterator<Item = u32> + '_ {
   let slot = tables.map.slot_of("background_base_lowest");
   tables
      .map
      .stock()
      .iter()
      .filter_map(move |table| table.get(slot?).copied())
      .map(|rgba: Rgba| from_rgba(rgba).to_argb_u32())
}

/// ARGB colors are 32-bit patterns, even when the wire carries them signed.
#[expect(
   clippy::cast_possible_truncation,
   clippy::cast_sign_loss,
   reason = "ARGB colors are 32-bit bit patterns"
)]
const fn argb(value: &Value) -> Option<u32> {
   match *value {
      Value::I32(color) => Some(color.cast_unsigned()),
      Value::I64(color) => Some(color as u32),
      _ => None,
   }
}

/// Whether two ARGB colors differ by at most one step per channel, which the
/// guest's float to byte rounding can add.
fn near(a: u32, b: u32) -> bool {
   a.to_be_bytes()
      .iter()
      .zip(b.to_be_bytes())
      .all(|(&x, y)| x.abs_diff(y) <= 1)
}

fn luminance(argb: u32) -> f64 {
   let [_, red, green, blue] = argb.to_be_bytes().map(f64::from);
   0.0722f64.mul_add(blue, 0.7152f64.mul_add(green, 0.2126 * red)) / 255.0
}

/// A UI batch went to the host.
pub fn rendered() {
   live::rendered();
}

/// The host's names loaded, which sending `@appearance` waits on.
pub fn names_loaded() {
   live::names_loaded();
}

/// Whether this build can be themed.
pub fn supported() -> bool {
   ready().is_ok()
}

/// What the Themes page shows about theming as a whole.
pub enum Health {
   Off(Off),
   Ready {
      slots:         usize,
      /// Slots the theme showing wrote, in the dark bases and the light one.
      dark:          usize,
      light:         usize,
      /// The base Discord shows, once the guest has read a table.
      base:          Option<Base>,
      /// A change timed out redrawing, so the screen shows it fully after a
      /// restart.
      needs_restart: bool,
   },
}

pub fn health() -> Health {
   let tables = match ready() {
      Ok(tables) => tables,
      Err(off) => return Health::Off(off),
   };
   let written = PAINTED
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .as_ref()
      .map_or([0; BASES], |painted| {
         Base::ALL.map(|base| painted.coverage[base.index()].written)
      });
   let dark = Base::ALL
      .iter()
      .filter(|base| **base != Base::Light)
      .map(|base| written[base.index()])
      .max()
      .unwrap_or_default();
   Health::Ready {
      slots: tables.slots(),
      dark,
      light: written[Base::Light.index()],
      base: live::base(),
      needs_restart: live::needs_restart(),
   }
}

/// Restarts Discord so a change the screen could not redraw shows fully.
/// Android starts a new process; iOS restarts the guest in place, where
/// `AppState.restart` does nothing.
pub fn restart() -> Result<(), String> {
   #[cfg(target_os = "android")]
   return crate::install::restart();
   #[cfg(target_os = "ios")]
   {
      host::send(host::Method::UpdatesRestart, &[], Vec::new()).map_err(|err| err.to_string())?;
      // The new guest renders everything from the tables as they are.
      live::restarted();
      Ok(())
   }
}
