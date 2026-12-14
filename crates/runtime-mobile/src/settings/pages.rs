//! The update card the pages share.

use phoenix_ui_mobile::{
   Prop,
   templates,
};

use crate::settings::{
   ICON_RELOAD,
   Press,
   cards::{
      GREEN,
      badge,
      card,
      column,
      heading,
      pill,
   },
   tree::{
      Tree,
      text,
   },
};

/// The card for a new Rusty, shown only while one is out. Plugin updates live
/// on the Plugins page; a new Rusty comes from Rusty Manager on Android and
/// from a new IPA on iOS.
pub fn updates_section() -> Option<Tree> {
   let item = rusty_item()?;
   let mut header = Tree::from_template(&templates().header);
   header.set(Prop::TEXT, Some(text("Updates")));
   Some(column(0.0, vec![header, card(vec![item])]))
}

fn rusty_item() -> Option<Tree> {
   let version = phoenix_runtime::update::found().and_then(|update| update.loader)?;
   let (subtitle, trailing) = if cfg!(target_os = "android") {
      ("Install it with Rusty Manager", pill("Open", Press::OpenManager))
   } else {
      ("Get the new IPA in the Rusty channel", pill("Get", Press::GetIpa))
   };
   Some(column(12.0, vec![heading(
      badge(GREEN, 44.0, ICON_RELOAD),
      &format!("Rusty {version}"),
      subtitle,
      Some(trailing),
   )]))
}
