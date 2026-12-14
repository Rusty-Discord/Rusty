//! The runtime calls behind presses, submits and picked files. Outcomes show
//! as toasts, like Valenced's.

use std::sync::atomic::Ordering;

use phoenix_runtime::{
   Chosen,
   Control,
   PluginInfo,
   installer::Installed,
   repos,
};

use crate::settings::{
   Field,
   Job,
   LOG_QUEUED,
   Listing,
   Overlay,
   Press,
   ReloadFor,
   layout,
   settings,
};

fn plugin(index: usize) -> Option<PluginInfo> {
   settings().plugins.get(index).cloned()
}

fn toast(message: &str) {
   if let Err(err) = crate::picker::toast(message) {
      log::warn!("toast {message:?}: {err}");
   }
}

/// Asks to reload Discord, for a change that reaches every screen only then.
/// The dialog opens over the page the press came from.
fn ask_reload(reason: ReloadFor) {
   settings().overlay = Some(Overlay::ConfirmReload(reason));
}

/// Makes the runtime calls `job` asks for. They take the engine lock, so they
/// run before the settings lock is taken.
pub fn act(job: &Job) {
   match *job {
      Job::Log => LOG_QUEUED.store(false, Ordering::Relaxed),
      // The editor is multiline: Enter is a newline there, and Save saves.
      // The search bars filter as they change, so their search key does
      // nothing more.
      Job::Submit(Field::Code(_) | Field::SearchPlugins | Field::SearchBrowse)
      | Job::NavigateTo(_)
      | Job::Draft(..)
      | Job::Refresh
      | Job::ThemeChanged => {},
      Job::Submit(field) => submit(field),
      Job::Picked(ref picked) => {
         match picked {
            Ok(Some((file, bytes))) => {
               // The picker names no file for some providers.
               let file = if file.is_empty() { "plugin.js" } else { file.as_str() };
               installed(phoenix_runtime::install_file(file, bytes.clone()), file);
            },
            Ok(None) => {},
            Err(err) => {
               log::error!("file picker: {err}");
               toast(&format!("The file picker failed: {err}"));
            },
         }
      },
      Job::Press(pressed) => press(pressed),
   }
}

/// Why the last Add repository failed, shown under its field.
fn repo_error(message: Option<String>) {
   *super::REPO_ERROR.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = message;
}

fn submit(field: Field) {
   let Some(draft) = settings().drafts.remove(&field) else {
      if field == Field::AddRepo {
         repo_error(Some("Type or paste a repository link first.".to_owned()));
      }
      return;
   };
   let input = draft.trim();
   match field {
      Field::Eval if !input.is_empty() => phoenix_runtime::evaluate(input),
      Field::Install if !input.is_empty() => {
         installed(phoenix_runtime::install(input), input);
      },
      Field::IconPack if !input.is_empty() => {
         match crate::theming::add_icon_pack(input) {
            Ok(name) => toast(&format!("Added {name}")),
            Err(err) => {
               toast(&format!("Couldn't add the icon pack: {err}"));
               settings().drafts.insert(field, draft);
            },
         }
      },
      Field::EmojiPack if !input.is_empty() => {
         match crate::theming::add_emoji_pack(input) {
            Ok(name) => toast(&format!("Added {name}")),
            Err(err) => {
               toast(&format!("Couldn't add the emoji pack: {err}"));
               settings().drafts.insert(field, draft);
            },
         }
      },
      Field::FontUrl if !input.is_empty() => {
         match install_font(input) {
            Ok(()) => toast("Installed the font"),
            Err(err) => {
               toast(&format!("Couldn't install the font: {err}"));
               settings().drafts.insert(field, draft);
            },
         }
      },
      Field::AddRepo if !input.is_empty() => {
         match repos::add(input) {
            Ok(url) => {
               repo_error(None);
               toast(&format!("Added {}", repos::label(&url)));
            },
            Err(err) => {
               repo_error(Some(format!("Couldn't add it: {err}")));
               toast(&format!("Couldn't add the repository: {err}"));
               // Keep what was typed, to fix it.
               settings().drafts.insert(field, draft);
            },
         }
      },
      Field::Setting(index, at) => {
         let Some(plugin) = plugin(index) else {
            return;
         };
         let Some(setting) = plugin.settings.get(at) else {
            return;
         };
         let value = match setting.control {
            Control::Text(_) | Control::Secret(_) => Chosen::Text(draft.clone()),
            Control::Number(_) => {
               let Ok(number) = input.parse::<f64>() else {
                  log::error!(
                     "[{}] {}: {input:?} is not a number",
                     plugin.name,
                     setting.key
                  );
                  return;
               };
               Chosen::Number(number)
            },
            Control::Switch(_)
            | Control::Select { .. }
            | Control::Multi { .. }
            | Control::Button
            | Control::Notice { .. }
            | Control::Heading
            | Control::Shortcut { .. } => return,
         };
         phoenix_runtime::set_setting(&plugin.name, &setting.key, value);
      },
      Field::AddRepo => repo_error(Some("Type or paste a repository link first.".to_owned())),
      Field::Eval
      | Field::Install
      | Field::SearchPlugins
      | Field::SearchBrowse
      | Field::IconPack
      | Field::FontUrl
      | Field::EmojiPack
      | Field::Code(_) => {},
   }
}

fn press(pressed: Press) {
   match pressed {
      Press::PickFile => crate::picker::pick(super::picked),
      Press::ImportIconPack => crate::picker::pick(|picked| {
         match picked {
            Ok(Some((file, bytes))) => {
               match crate::theming::import_icon_pack(&file, &bytes) {
                  Ok(name) => {
                     toast(&format!("Added {name}"));
                     ask_reload(ReloadFor::Icons);
                  },
                  Err(err) => toast(&format!("Couldn't add the icon pack: {err}")),
               }
            },
            Ok(None) => {},
            Err(err) => toast(&format!("The file picker failed: {err}")),
         }
         phoenix_runtime::refresh_settings();
      }),
      Press::ImportEmojiPack => crate::picker::pick(|picked| {
         match picked {
            Ok(Some((_, bytes))) => {
               match crate::theming::import_emoji_pack(&bytes) {
                  Ok(name) => toast(&format!("Added {name}")),
                  Err(err) => toast(&format!("Couldn't add the emoji pack: {err}")),
               }
            },
            Ok(None) => {},
            Err(err) => toast(&format!("The file picker failed: {err}")),
         }
         phoenix_runtime::refresh_settings();
      }),
      // The editor starts from the plugin's code, kept as the field's draft.
      Press::EditCode(index) => {
         if let Some(plugin) = plugin(index)
            && let Some(source) = phoenix_runtime::source(&plugin.name)
         {
            settings().drafts.insert(Field::Code(index), source);
         }
      },
      Press::SaveCode(index) => {
         let draft = settings().drafts.get(&Field::Code(index)).cloned();
         if let (Some(plugin), Some(source)) = (plugin(index), draft) {
            match phoenix_runtime::save_source(&plugin.name, source) {
               Ok(()) => log::info!("saved {} and restarted it", plugin.name),
               Err(err) => {
                  log::error!("saving {} failed: {err}", plugin.name);
                  toast(&err.to_string());
               },
            }
         }
      },
      Press::Toggle(index) => {
         if let Some(plugin) = plugin(index) {
            phoenix_runtime::set_enabled(&plugin.name, !plugin.state.is_on());
            // A plugin that applies only after a reload asks for one now;
            // Not now leaves the Plugins page's banner.
            if phoenix_runtime::needs_restart_to_apply(&plugin.name) {
               ask_reload(ReloadFor::Restart);
            }
         }
      },
      Press::Reload(index) => {
         if let Some(plugin) = plugin(index) {
            phoenix_runtime::reload(&plugin.name);
         }
      },
      Press::ReloadAll => {
         phoenix_runtime::reload_all();
         toast("Reloaded every plugin");
      },
      Press::Setting(index, at) => {
         let Some(plugin) = plugin(index) else {
            return;
         };
         match plugin
            .settings
            .get(at)
            .map(|setting| (&setting.key, &setting.control))
         {
            Some((key, Control::Switch(on))) => {
               phoenix_runtime::set_setting(&plugin.name, key, Chosen::Switch(!on));
            },
            Some((key, Control::Button)) => phoenix_runtime::press(&plugin.name, key),
            _ => {},
         }
      },
      Press::Choose(index, at, option) => {
         if let Some(plugin) = plugin(index)
            && let Some(setting) = plugin.settings.get(at)
            && let Some(value) = setting.control.pick(option)
         {
            phoenix_runtime::set_setting(&plugin.name, &setting.key, value);
         }
      },
      // A second tap lands after the first closed the dialog: running the
      // install again over the one in flight froze Discord.
      Press::Confirm(overlay) if settings().overlay == Some(overlay) => {
         // The dialog leaves first, the way Cancel closes it, so its exit runs
         // while the install downloads instead of it vanishing afterwards.
         super::close_overlay_now();
         confirm(overlay);
      },
      Press::Confirm(_) => {},
      Press::AddRepo => submit(Field::AddRepo),
      Press::RestoreRepo => restore_repo(),
      Press::RefreshRepos => {
         repos::fetch_all(true);
         toast("Refreshing repositories");
         // With automatic updates on, a refresh also brings in what the
         // repositories now have, like Check for updates.
         if phoenix_runtime::update::auto_update() {
            phoenix_runtime::update::check_now();
         }
      },
      Press::MoveRepo(index, up) => {
         if let Some(repo) = repos::list().into_iter().nth(index)
            && let Err(err) = repos::move_by(&repo.url, up)
         {
            toast(&format!("Couldn't move {}: {err}", repo.label()));
         }
      },
      Press::RefreshRepo(index) => {
         if let Some(repo) = repos::list().into_iter().nth(index) {
            repos::refresh(&repo.url);
            toast(&format!("Refreshing {}", repo.label()));
         }
      },
      Press::CopyRepoUrl(index) => {
         if let Some(repo) = repos::list().into_iter().nth(index) {
            match crate::picker::copy(&repo.url) {
               Ok(()) => toast("Copied to clipboard"),
               Err(err) => toast(&format!("Couldn't copy: {err}")),
            }
         }
      },
      Press::OpenAuthor(of, person, contact) => {
         let plugins = settings().plugins.clone();
         let people = layout::people_of(of, &plugins);
         let contact = usize::from(contact);
         let url = people.get(usize::from(person)).and_then(|person| {
            match person.discord.get(contact) {
               // Discord opens its own link in place, not in the browser.
               Some(id) => Some(format!("discord://-/users/{id}")),
               // Past the profiles: `contact` counts them first.
               None => {
                  person
                     .links
                     .get(contact - person.discord.len())
                     .map(|(url, _)| url.clone())
               },
            }
         });
         let opened = url.map(|url| {
            if url.starts_with("discord://") {
               crate::open_in_discord(&url)
            } else {
               crate::picker::open(&url)
            }
         });
         if let Some(Err(err)) = opened {
            toast(&format!("Couldn't open it: {err}"));
         }
      },
      Press::ToggleRepo(index) => {
         if let Some(repo) = repos::list().into_iter().nth(index)
            && let Err(err) = repos::set_enabled(&repo.url, !repos::enabled(&repo.url))
         {
            toast(&format!("Couldn't change {}: {err}", repo.label()));
         }
      },
      Press::ToggleHeld(index) => {
         if let Some(plugin) = plugin(index)
            && let Err(err) = repos::set_held(&plugin.name, !repos::held(&plugin.name))
         {
            toast(&format!("Couldn't change updates of {}: {err}", plugin.name));
         }
      },
      Press::ToggleAutoUpdate => {
         if let Err(err) =
            phoenix_runtime::update::set_auto_update(!phoenix_runtime::update::auto_update())
         {
            toast(&format!("Couldn't change automatic updates: {err}"));
         }
      },
      Press::ToggleSkipMetered => {
         if let Err(err) =
            phoenix_runtime::update::set_skip_metered(!phoenix_runtime::update::skip_metered())
         {
            toast(&format!("Couldn't change that: {err}"));
         }
      },
      Press::CopyId(index) => {
         if let Some(plugin) = plugin(index) {
            let text = plugin
               .state
               .error()
               .map_or_else(|| plugin.name.clone(), str::to_owned);
            match crate::picker::copy(&text) {
               Ok(()) => toast("Copied to clipboard"),
               Err(err) => toast(&format!("Couldn't copy: {err}")),
            }
         }
      },
      Press::EnterRecovery => {
         match phoenix_runtime::request_recovery() {
            Ok(()) => {
               toast("Recovery Mode starts the next time Discord opens. Close and reopen it.");
            },
            Err(err) => toast(&format!("Couldn't enter Recovery Mode: {err}")),
         }
      },
      Press::ToggleCapture => crate::capture::set_enabled(!crate::capture::enabled()),
      Press::PickPluginIcons(index) => {
         let key = crate::theming::plugin_icon_packs()
            .into_iter()
            .nth(usize::from(index))
            .map(|(key, _)| key);
         if key.is_some() && crate::theming::plugin_pack() != key {
            crate::theming::set_plugin_pack(key);
            ask_reload(ReloadFor::Icons);
         }
      },
      Press::PickColors(index) => {
         if let Some(theme) = crate::theming::all_colors().get(index).copied() {
            let changed = crate::theming::colors().id != theme.id;
            crate::theming::set_colors(theme.id);
            // Painted into Discord's color tables, a theme shows live.
            if changed && !crate::themes::supported() {
               ask_reload(ReloadFor::Colors);
            }
         }
      },
      Press::PickIconPack(index) => {
         let changed = crate::theming::icon_pack() != index || crate::theming::plugin_pack().is_some();
         crate::theming::set_icon_pack(index);
         if changed {
            ask_reload(ReloadFor::Icons);
         }
      },
      Press::RemoveIconPack(index) => {
         let active = crate::theming::icon_pack() == Some(index);
         crate::theming::remove_icon_pack(index);
         if active {
            ask_reload(ReloadFor::Icons);
         }
      },
      Press::AddIconPack => submit(Field::IconPack),
      Press::ResetThemes => {
         crate::theming::reset();
         ask_reload(ReloadFor::Theming);
      },
      Press::ToggleTheming => {
         crate::theming::set_disabled(!crate::theming::disabled());
         ask_reload(ReloadFor::Theming);
      },
      Press::PickEmojiPack(index) => {
         let key = index.and_then(|index| {
            crate::theming::emoji_choices()
               .into_iter()
               .nth(usize::from(index))
               .map(|choice| choice.key)
         });
         crate::theming::set_emoji_pack(key);
      },
      Press::AddEmojiPack => submit(Field::EmojiPack),
      Press::RemoveEmojiPack(index) => crate::theming::remove_emoji_pack(index),
      Press::PickFont(face) => pick_font(face),
      Press::ImportFont => import_font(),
      Press::AddFont => submit(Field::FontUrl),
      Press::CopyCaptures => {
         match crate::capture::next_part() {
            None => toast("Nothing captured yet"),
            Some((part, parts, captures)) => {
               match crate::picker::copy(&captures) {
                  Ok(()) if parts == 1 => toast("Copied the captures"),
                  Ok(()) => {
                     toast(&format!(
                        "Copied part {part} of {parts}. Press again for the next"
                     ));
                  },
                  Err(err) => toast(&format!("Couldn't copy: {err}")),
               }
            },
         }
      },
      Press::ClearCaptures => {
         crate::capture::clear();
         toast("Cleared the captures");
      },
      Press::CheckUpdates => phoenix_runtime::update::check_now(),
      Press::ApplyUpdate => {
         phoenix_runtime::update::apply();
      },
      Press::OpenSite => {
         if let Err(err) = crate::picker::open(phoenix_runtime::update::SITE) {
            log::error!("opening {}: {err}", phoenix_runtime::update::SITE);
         }
      },
      Press::OpenLicense => {
         let url = format!("{}/blob/main/LICENSE.txt", phoenix_runtime::update::SITE);
         if let Err(err) = crate::picker::open(&url) {
            log::error!("opening {url}: {err}");
         }
      },
      Press::ToggleStaff => {
         phoenix_runtime::set_staff_enabled(!phoenix_runtime::staff_enabled());
      },
      Press::ToggleBugReports => {
         let on = !crate::bug_reports::enabled();
         crate::bug_reports::set_enabled(on);
         toast(if on {
            "Bug reports turn on after a relaunch"
         } else {
            "Bug reports turn off after a relaunch"
         });
      },
      Press::OpenInstall | Press::OpenInstallThemes => repos::fetch_all(false),
      Press::ToggleTelemetry => {
         let on = !phoenix_runtime::telemetry::blocking();
         match phoenix_runtime::telemetry::set_blocking(on) {
            Ok(()) if on => toast("Blocking Discord telemetry"),
            Ok(()) => toast("Discord telemetry allowed"),
            Err(err) => toast(&format!("Couldn't change the telemetry blocker: {err}")),
         }
      },
      Press::RefreshPlugin(index) => {
         if let Some(plugin) = plugin(index) {
            match repos::sources().get(&plugin.name) {
               Some(repo) => {
                  repos::refresh(repo);
                  phoenix_runtime::update::check_now();
                  toast(&format!("Checking {} for updates", layout::display_name(&plugin.name)));
               },
               None => toast("It isn't from a repository, so it has nothing to check"),
            }
         }
      },
      Press::PickChannel(index, at) => pick_ref(index, at, true),
      Press::PickVersion(index, at) => pick_ref(index, at, false),
      Press::OpenAdvanced => repos::fetch_all(false),
      Press::GetIpa => crate::open_ios_update(),
      Press::OpenManager => {
         #[cfg(target_os = "android")]
         crate::manager::open();
      },
      Press::OpenMain
      | Press::OpenThemes
      | Press::OpenThemeColors
      | Press::OpenThemeIcons
      | Press::OpenThemePlugins
      | Press::OpenThemeFonts
      | Press::OpenThemeEmojis
      | Press::OpenPlugins
      | Press::OpenConsole
      | Press::OpenPlugin(_)
      | Press::Show(_)
      | Press::CloseOverlay
      | Press::ToggleFilter(_)
      | Press::ToggleMatchAll
      | Press::Sort(_)
      | Press::ToggleReverse(_)
      | Press::ToggleRepoFilter(_)
      | Press::Measure
      | Press::Back => {},
   }
}

/// Asks whether to install `listing` anyway when the scanner blocked it.
fn blocked(result: &Result<Installed, phoenix_runtime::Error>, listing: Listing) -> bool {
   let Err(phoenix_runtime::Error::Unsafe { why, .. }) = result else {
      return false;
   };
   log::warn!("the plugin scanner blocked an install: it {why}");
   why.clone_into(&mut super::BLOCKED.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
   settings().overlay = Some(Overlay::ConfirmUnsafe(listing));
   true
}

/// What the open dialog's confirm button does.
fn confirm(overlay: Overlay) {
   match overlay {
      Overlay::ConfirmInstall(listing) => {
         let Some((item, _)) = layout::listing(listing) else {
            toast("That plugin is no longer listed");
            return;
         };
         let result = phoenix_runtime::update::install_item(&item);
         if blocked(&result, listing) {
            return;
         }
         if let Ok(done) = &result {
            settings().browse_kept.push(done.name.clone());
         }
         installed(result, &layout::display_name(&item.name));
      },
      Overlay::ConfirmUnsafe(listing) => {
         let Some((item, _)) = layout::listing(listing) else {
            toast("That plugin is no longer listed");
            return;
         };
         phoenix_runtime::scan::allow_once(&item.name);
         let result = phoenix_runtime::update::install_item(&item);
         if let Ok(done) = &result {
            settings().browse_kept.push(done.name.clone());
         }
         installed(result, &layout::display_name(&item.name));
      },
      Overlay::ConfirmVersion(listing, at) => {
         let Some((item, _)) = layout::listing(listing) else {
            toast("That plugin is no longer listed");
            return;
         };
         let Some((version, _)) = item.versions.get(usize::from(at)).cloned() else {
            toast("That version is no longer listed");
            return;
         };
         let result = phoenix_runtime::update::install_version(&item, &version);
         if blocked(&result, listing) {
            return;
         }
         if let Ok(done) = &result {
            settings().browse_kept.push(done.name.clone());
         }
         installed(result, &format!("{} {version}", layout::display_name(&item.name)));
      },
      Overlay::ConfirmUninstall(index) => {
         if let Some(plugin) = plugin(index) {
            let name = layout::display_name(&plugin.name);
            match phoenix_runtime::uninstall(&plugin.name) {
               Ok(phoenix_runtime::Uninstalled::Removed) => toast(&format!("Uninstalled {name}")),
               Ok(phoenix_runtime::Uninstalled::RestoredBundled) => {
                  toast(&format!("Restored the built-in {name}"));
               },
               Err(err) => toast(&format!("Couldn't uninstall {name}: {err}")),
            }
         }
      },
      Overlay::ConfirmClearData(index) => {
         if let Some(plugin) = plugin(index) {
            let name = layout::display_name(&plugin.name);
            match phoenix_runtime::clear_data(&plugin.name) {
               Ok(()) => toast(&format!("Cleared the data of {name}")),
               Err(err) => toast(&format!("Couldn't clear the data of {name}: {err}")),
            }
         }
      },
      Overlay::ConfirmRemoveRepo(index) => {
         if let Some(repo) = repos::list().into_iter().nth(index) {
            match repos::remove(&repo.url) {
               Ok(()) => toast(&format!("Removed {}", repo.label())),
               Err(err) => toast(&format!("Couldn't remove {}: {err}", repo.label())),
            }
         }
      },
      Overlay::ConfirmReload(reason) => {
         phoenix_runtime::clear_pending_restart();
         let relaunched = if reason == ReloadFor::Font {
            crate::relaunch_fully()
         } else {
            crate::relaunch()
         };
         if let Err(err) = relaunched {
            toast(&format!("Couldn't reload Discord: {err}"));
         }
      },
      Overlay::ConfirmChannel(listing, at) => {
         let Some((item, _)) = layout::listing(listing) else {
            toast("That plugin is no longer listed");
            return;
         };
         let Some((channel, version)) = item.channels.get(usize::from(at)).cloned() else {
            toast("That channel is no longer listed");
            return;
         };
         let result = phoenix_runtime::update::follow_channel(&item, &channel);
         if blocked(&result, listing) {
            return;
         }
         if let Ok(done) = &result {
            settings().browse_kept.push(done.name.clone());
         }
         installed(result, &format!("{} {version} ({channel})", layout::display_name(&item.name)));
      },
      Overlay::PickRef(_)
      | Overlay::TelemetryOptions
      | Overlay::PluginOptions(_)
      | Overlay::ListingDetails(_)
      | Overlay::Filters(_)
      | Overlay::RepoOptions(_)
      | Overlay::Updates
      | Overlay::Authors(_) => {},
   }
}

#[cfg(target_os = "android")]
fn pick_font(face: u8) {
   crate::theming::set_font(face);
   let face = match face {
      0 => {
         ask_reload(ReloadFor::Font);
         return;
      },
      1 => crate::fonts::Face::System,
      _ => crate::fonts::Face::Imported,
   };
   match crate::fonts::apply("rusty", face) {
      Ok(()) => ask_reload(ReloadFor::Font),
      Err(err) => toast(&format!("Couldn't set the font: {err}")),
   }
}

/// iOS swaps gg sans when Discord starts, so a new font shows after a
/// reload; the font is checked now so a broken one is caught here.
#[cfg(target_os = "ios")]
fn pick_font(face: u8) {
   if face == 2 && let Err(err) = crate::ios_fonts::apply("rusty", crate::ios_fonts::Face::Imported) {
      toast(&format!("Couldn't set the font: {err}"));
      return;
   }
   crate::theming::set_font(face);
   ask_reload(ReloadFor::Font);
}

#[cfg(target_os = "android")]
fn import_font() {
   match crate::fonts::import("rusty") {
      Ok(true) => pick_font(2),
      Ok(false) => {},
      Err(err) => toast(&format!("Couldn't import the font: {err}")),
   }
}

#[cfg(target_os = "ios")]
fn import_font() {
   match crate::ios_fonts::import("rusty") {
      Ok(true) => pick_font(2),
      Ok(false) => {},
      Err(err) => toast(&format!("Couldn't import the font: {err}")),
   }
}

/// Has installed plugin `index` follow channel `at` of its listing
/// (`channel`), or stay on version `at`, and installs what that points to.
fn pick_ref(index: usize, at: u16, channel: bool) {
   let Some(plugin) = plugin(index) else {
      return;
   };
   let name = layout::display_name(&plugin.name);
   if channel && at == layout::FOLLOW_LATEST {
      match repos::set_plugin_ref(&plugin.name, None) {
         Ok(()) => {
            phoenix_runtime::update::check_now();
            toast(&format!("{name} follows latest again"));
         },
         Err(err) => toast(&format!("Couldn't change updates of {name}: {err}")),
      }
      return;
   }
   let Some(item) = repos::sources()
      .get(&plugin.name)
      .and_then(|repo| repos::find(repo, &plugin.name))
   else {
      toast(&format!("{name}'s repository doesn't list it right now, refresh and try again"));
      return;
   };
   let at = usize::from(at);
   let result = if channel {
      let Some((channel, version)) = item.channels.get(at).cloned() else {
         return;
      };
      phoenix_runtime::update::follow_channel(&item, &channel)
         .map(|done| (done, format!("{name} {version} ({channel})")))
   } else {
      let Some((version, _)) = item.versions.get(at).cloned() else {
         return;
      };
      phoenix_runtime::update::install_version(&item, &version)
         .map(|done| (done, format!("{name} {version}")))
   };
   match result {
      Ok((done, label)) => installed(Ok(done), &label),
      Err(err) => installed(Err(err), &name),
   }
}

/// Downloads the font at `url`, a TTF or OTF file, and uses it as the
/// imported font. Call it off Discord's UI thread.
fn install_font(url: &str) -> Result<(), String> {
   if !url.starts_with("https://") {
      return Err("give an https:// link to a .ttf or .otf file".to_owned());
   }
   let bytes = phoenix_runtime::fetch::get(url).map_err(|err| err.to_string())?;
   // Links to fonts often carry no extension (Google Fonts' don't), so the
   // file's own header names its kind; the import still checks it.
   let name = if bytes.starts_with(b"OTTO") { "font.otf" } else { "font.ttf" };
   #[cfg(target_os = "android")]
   let saved = crate::fonts::import_bytes("rusty", name, bytes)?;
   #[cfg(target_os = "ios")]
   let saved = crate::ios_fonts::import_bytes("rusty", name, bytes)?;
   if saved {
      pick_font(2);
   }
   Ok(())
}

/// Adds Sunbird Plugins back, which every install starts with.
fn restore_repo() {
   let sunbird = repos::SUNBIRD_PLUGINS;
   if repos::list().iter().any(|repo| repo.url == sunbird) {
      toast("Sunbird Plugins is already added");
      return;
   }
   match repos::add(sunbird) {
      Ok(_) => toast("Added Sunbird Plugins back"),
      Err(err) => toast(&format!("Couldn't add Sunbird Plugins: {err}")),
   }
}

/// Toasts an install's outcome.
fn installed(result: Result<Installed, phoenix_runtime::Error>, from: &str) {
   match result {
      Ok(installed) if !installed.cautions.is_empty() => {
         log::warn!("{installed} from {from}; the scanner notes it {:?}", installed.cautions);
         toast(&format!("{installed}. Scanner: it {}", installed.cautions.join("; ")));
      },
      Ok(installed) => {
         log::info!("{installed} from {from}");
         toast(&format!("{installed}"));
      },
      Err(err) => {
         log::error!("install failed: {err}");
         toast(&format!("Couldn't install {from}: {err}"));
      },
   }
}
