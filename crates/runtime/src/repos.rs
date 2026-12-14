//! Plugin repositories the user adds beside the official catalog.
//!
//! A repository is an https URL to a JSON array of plugins, shaped like the
//! site's `plugins/index.json` or the `external.json` a GitHub release carries
//! (`web/tools/bundle-plugins.ts`). Each entry has a `name` and may have a
//! `description`, `warning`, `platform`, `format`, a `url` (absolute, or
//! relative to the index, else `<name>.js` or `<name>.wasm` beside it) and a
//! `sha256` the download must match. `owner/repo` stands for that GitHub
//! repo's latest release `external.json`.
//!
//! An index may also be an object, `{ "name", "description", "plugins": [...] }`,
//! whose `name` is what Rusty calls the repository (Valenced's indexes carry
//! one too). Entries may list `channels` (`latest`, `beta`, ...) pointing at
//! `versions`, as Valenced's do, and a `type` of `theme` for theme plugins.
//!
//! `repos.json` in Sunbird's home lists the repositories, and
//! `plugin-sources.json` the repository each installed plugin came from, so
//! its updates come from there and never from the official site.

use std::{
   collections::BTreeMap,
   io::{
      self,
      ErrorKind,
   },
   path::{
      Path,
      PathBuf,
   },
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
   thread,
};

use sha2::Digest;

use crate::{
   atomic_file,
   update::{
      Format,
      Listed,
   },
};

/// Indexes list a few dozen plugins, so anything far larger is a wrong URL.
const INDEX_LIMIT: usize = 1 << 20;
const LIST_FILE: &str = "repos.json";
/// Sunbird's own plugin catalog, which every install starts with as a
/// repository the user may remove.
pub const SUNBIRD_PLUGINS: &str = "https://assets.sunbird.tools/plugins/index.json";
/// Rusty's community repository (`Rusty-Discord/rusty-community-plugins`),
/// which every install starts with as a repository the user may remove.
pub const COMMUNITY_PLUGINS: &str =
   "https://rusty-discord.github.io/rusty-community-plugins/index.json";
/// Sunbird Plugins its index doesn't mark desktop-only, though everything they
/// do is desktop-only: tweaks and hidden ids (`dm.nitro`, `composer.gift`,
/// `dm.call`) only Desktop Phoenix has. On a phone they load and do nothing.
const DESKTOP_IN_PRACTICE: [&str; 4] =
   ["always-super", "hide-composer-buttons", "no-accidental-calls", "no-ads"];

/// Where [`COMMUNITY_PLUGINS`] was before GitHub Pages served it. It still
/// serves the same index, so installs that have it keep it (their plugins
/// update from it), and it counts as having offered the new address.
const COMMUNITY_PLUGINS_RAW: &str =
   "https://raw.githubusercontent.com/Rusty-Discord/rusty-community-plugins/main/index.json";
/// The repositories an install starts with, and their names until their
/// indexes load.
pub const DEFAULTS: [(&str, &str); 2] = [
   (COMMUNITY_PLUGINS, "Rusty Community Plugins"),
   (SUNBIRD_PLUGINS, "Sunbird Plugins"),
];
/// The defaults already added once, so one the user removed stays removed.
const OFFERED_FILE: &str = "repos-offered.json";
/// Each repository's name, as its index last gave it.
const NAMES_FILE: &str = "repo-names.json";
/// The channel or version the user picked for each plugin.
const REFS_FILE: &str = "plugin-refs.json";
const SOURCES_FILE: &str = "plugin-sources.json";
/// Plugins the user keeps at their installed version.
const HELD_FILE: &str = "held-plugins.json";
/// Repositories the user turned off: their plugins are not listed and do not
/// update until turned on again.
const DISABLED_FILE: &str = "repos-disabled.json";

#[derive(Debug, flub::Error)]
pub enum RepoError {
   #[error("{0}: give an https:// link to a plugin index, or a GitHub owner/repo")]
   Address(String),
   #[error("{0} is already added")]
   Duplicate(String),
   /// The index did not download or parse, which the message says with its
   /// URL.
   #[error("{0}")]
   Fetch(String),
   #[error("{0} lists no plugins Rusty can install")]
   Empty(String),
   #[error("the runtime has not started")]
   NotStarted,
   #[error("{path}: {source}")]
   Io {
      path:   PathBuf,
      #[source]
      source: io::Error,
   },
}

/// Where a repository serves a plugin, and the SHA-256 it must have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
   pub url:    String,
   /// Lowercase hex.
   pub sha256: Option<String>,
}

/// What the last fetch of a repository's index found.
#[derive(Clone)]
pub enum Fetch {
   Unfetched,
   Loading,
   Loaded(Vec<Listed>),
   Failed(String),
}

#[derive(Clone)]
pub struct Repo {
   /// The index's URL, as `repos.json` keeps it.
   pub url:   String,
   pub state: Fetch,
}

impl Repo {
   /// The name its index gives, else [`label`]'s fallback.
   #[must_use]
   pub fn label(&self) -> String {
      label(&self.url)
   }
}

/// What a plugin follows: a channel's version as the channel moves, or one
/// version, held there. Valenced's plugin ref.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginRef {
   Channel(String),
   Version(String),
}

/// The channel installs and updates follow unless the user picks another.
pub const LATEST: &str = "latest";

/// A plugin's author or contributor, in Valenced's contributor format:
/// `Name <DISCORD_ID> (https://link "Label")`, every part after the name
/// optional and repeatable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
   pub name:    String,
   /// Discord user IDs, at most 5.
   pub discord: Vec<String>,
   /// Links with their labels, at most 5.
   pub links:   Vec<(String, Option<String>)>,
}

impl Person {
   /// Reads `text`. One that does not follow the format is a plain name.
   #[must_use]
   pub fn parse(text: &str) -> Self {
      let text = text.trim();
      let plain = || {
         Self {
            name: text.to_owned(),
            ..Self::default()
         }
      };
      let cut = text.find(['<', '(']).unwrap_or(text.len());
      let name = text[..cut].trim();
      if name.is_empty() {
         return plain();
      }
      let mut person = Self {
         name: name.to_owned(),
         ..Self::default()
      };
      let mut rest = &text[cut..];
      loop {
         rest = rest.trim_start();
         if rest.is_empty() {
            return person;
         }
         if let Some(after) = rest.strip_prefix('<') {
            let Some((id, tail)) = after.split_once('>') else {
               return plain();
            };
            let id = id.trim();
            if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) || !person.links.is_empty() {
               return plain();
            }
            if person.discord.len() < 5 {
               person.discord.push(id.to_owned());
            }
            rest = tail;
         } else if let Some(after) = rest.strip_prefix('(') {
            let Some((inside, tail)) = after.split_once(')') else {
               return plain();
            };
            let inside = inside.trim();
            let (url, label) = match inside.split_once(char::is_whitespace) {
               Some((url, label)) => {
                  let label = label.trim().trim_matches('"').trim();
                  (url, (!label.is_empty()).then(|| label.to_owned()))
               },
               None => (inside, None),
            };
            if !["https://", "http://", "mailto:"]
               .iter()
               .any(|scheme| url.starts_with(scheme))
            {
               return plain();
            }
            if person.links.len() < 5 {
               person.links.push((url.to_owned(), label));
            }
            rest = tail;
         } else {
            return plain();
         }
      }
   }
}

/// The people an index names for a plugin: its author, then contributors.
fn people(author: Option<&str>, contributors: &[String]) -> Vec<Person> {
   author
      .into_iter()
      .chain(contributors.iter().map(String::as_str))
      .filter(|text| !text.trim().is_empty())
      .map(Person::parse)
      .collect()
}

/// A plugin name safe as a file stem, from a display name like `Silent
/// Typing`: lowercase words joined by `-`.
fn kebab(name: &str) -> String {
   let mut out = String::new();
   for word in name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()) {
      if !out.is_empty() {
         out.push('-');
      }
      out.push_str(&word.to_ascii_lowercase());
   }
   out
}

/// A lowercase hex SHA-256, or why `hash` is not one.
fn checked_sha256(name: &str, hash: Option<String>) -> Result<Option<String>, String> {
   hash.map(|hash| {
      let hash = hash.trim().to_ascii_lowercase();
      if hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
         Ok(hash)
      } else {
         Err(format!("{name}: {hash:?} is not a SHA-256"))
      }
   })
   .transpose()
}

/// Orders dotted version numbers by their numbers, so `1.10.0` is above
/// `1.9.0`; a pre-release label sorts below its release.
fn version_order(a: &str, b: &str) -> std::cmp::Ordering {
   let split = |version: &str| {
      let (numbers, label) = version.split_once('-').map_or((version, None), |(n, l)| (n, Some(l.to_owned())));
      let numbers = numbers
         .split('.')
         .map(|part| part.parse::<u64>().unwrap_or(0))
         .collect::<Vec<_>>();
      (numbers, label)
   };
   let (a_numbers, a_label) = split(a);
   let (b_numbers, b_label) = split(b);
   a_numbers.cmp(&b_numbers).then_with(|| {
      match (a_label, b_label) {
         (None, None) => std::cmp::Ordering::Equal,
         (None, Some(_)) => std::cmp::Ordering::Greater,
         (Some(_), None) => std::cmp::Ordering::Less,
         (Some(a), Some(b)) => a.cmp(&b),
      }
   })
}

/// A Valenced repository's `index.json`: `{ "format": 1, "plugins": { id:
/// { name, author, contributors, channels, versions } } }`.
#[derive(serde::Deserialize)]
struct ValencedIndex {
   format:  u32,
   #[serde(default)]
   name:    Option<String>,
   plugins: BTreeMap<String, ValencedPlugin>,
}

/// An index that names itself: `{ "name", "plugins": [entries] }`.
#[derive(serde::Deserialize)]
struct NamedIndex {
   #[serde(default)]
   name:    Option<String>,
   plugins: Vec<Entry>,
}

/// A repository's index: its name, when it gives one, and its plugins.
pub struct Index {
   pub name:   Option<String>,
   pub listed: Vec<Listed>,
}

#[derive(serde::Deserialize)]
struct ValencedPlugin {
   #[serde(default)]
   name:         Option<String>,
   #[serde(default)]
   description:  String,
   #[serde(default)]
   author:       Option<String>,
   #[serde(default)]
   contributors: Vec<String>,
   #[serde(default)]
   channels:     BTreeMap<String, String>,
   #[serde(default)]
   versions:     BTreeMap<String, ValencedVersion>,
   #[serde(default, rename = "type")]
   kind:         Option<String>,
   #[serde(default)]
   tags:         Vec<String>,
   /// What it brings: `colors`, `icons`, `fonts`, `emojis`, `plugin`.
   #[serde(default)]
   contains:     Vec<String>,
}

#[derive(serde::Deserialize)]
struct ValencedVersion {
   url:    String,
   #[serde(default)]
   sha256: Option<String>,
}

impl ValencedPlugin {
   /// The plugin as the catalog lists it: the version its `latest` channel
   /// points to, else its newest unlabeled one.
   fn resolve(self, id: &str, index: &str) -> Result<Listed, String> {
      let display = self.name.clone().unwrap_or_else(|| id.rsplit('.').next().unwrap_or(id).to_owned());
      let name = kebab(&display);
      if !plugin_name(&name) {
         return Err(format!("{id}: {display:?} gives no plugin name"));
      }
      let versions = checked_versions(index, id, self.versions);
      let channels = checked_channels(index, id, self.channels, &versions);
      let (version, download) = current(&channels, &versions)
         .ok_or_else(|| format!("{id} lists no version Rusty can download"))?;
      let format = if names_wasm(&download.url) { Format::Wasm } else { Format::Js };
      let theme = theme_tagged(self.kind.as_deref(), &self.tags);
      let contains = crate::plugin_themes::contents::parse(
         self.contains
            .iter()
            .chain(&self.tags)
            .map(String::as_str)
            .chain(self.kind.as_deref()),
      );
      Ok(Listed {
         name,
         description: self.description,
         warning: None,
         platform: crate::PluginPlatform::default(),
         format,
         repo: Some(index.to_owned()),
         download: Some(download),
         authors: people(self.author.as_deref(), &self.contributors),
         version: Some(version),
         versions,
         channels,
         theme,
         contains,
      })
   }
}

/// The versions an index lists that Rusty can download, newest first.
fn checked_versions(
   index: &str,
   id: &str,
   listed: BTreeMap<String, ValencedVersion>,
) -> Vec<(String, Download)> {
   let mut versions = Vec::new();
   for (version, entry) in listed {
      let url = crate::fetch::resolve(index, entry.url.trim());
      if !url.starts_with("https://") {
         log::info!("plugin repo {index}: {id}@{version}: {url} is not an https:// link");
         continue;
      }
      match checked_sha256(id, entry.sha256) {
         Ok(sha256) => versions.push((version, Download { url, sha256 })),
         Err(err) => log::info!("plugin repo {index}: {err}"),
      }
   }
   versions.sort_by(|(a, _), (b, _)| version_order(b, a));
   versions
}

/// The channels that point at a version in `versions`, `latest` first.
fn checked_channels(
   index: &str,
   id: &str,
   listed: BTreeMap<String, String>,
   versions: &[(String, Download)],
) -> Vec<(String, String)> {
   let mut channels = listed
      .into_iter()
      .filter(|(channel, version)| {
         let found = versions.iter().any(|(listed, _)| listed == version);
         if !found {
            log::info!("plugin repo {index}: {id}/{channel} points to missing version {version}");
         }
         found && !channel.trim().is_empty()
      })
      .collect::<Vec<_>>();
   channels.sort_by_key(|(channel, _)| channel != LATEST);
   channels
}

/// The version installs and updates take by default: the one `latest`
/// points to, else the newest release, else the newest of any.
fn current(
   channels: &[(String, String)],
   versions: &[(String, Download)],
) -> Option<(String, Download)> {
   channels
      .iter()
      .find(|(channel, _)| channel == LATEST)
      .and_then(|(_, latest)| versions.iter().find(|(version, _)| version == latest))
      .or_else(|| versions.iter().find(|(version, _)| !version.contains('-')))
      .or_else(|| versions.first())
      .cloned()
}

/// Whether an index's `type` or `tags` mark a theme plugin.
fn theme_tagged(kind: Option<&str>, tags: &[String]) -> bool {
   const THEMES: [&str; 6] = ["theme", "themes", "colors", "fonts", "icons", "emojis"];
   kind.into_iter()
      .chain(tags.iter().map(String::as_str))
      .any(|tag| THEMES.contains(&tag.trim().to_ascii_lowercase().as_str()))
}

/// One plugin as an index lists it.
#[derive(serde::Deserialize)]
struct Entry {
   name:        String,
   #[serde(default)]
   description: String,
   #[serde(default)]
   warning:     Option<String>,
   #[serde(default)]
   platform:    crate::PluginPlatform,
   #[serde(default)]
   format:      Option<Format>,
   #[serde(default)]
   url:         Option<String>,
   #[serde(default)]
   sha256:      Option<String>,
   #[serde(default)]
   author:       Option<String>,
   #[serde(default)]
   contributors: Vec<String>,
   #[serde(default)]
   version:      Option<String>,
   /// Valenced's channels and versions, for an index that serves more than
   /// one version of the plugin.
   #[serde(default)]
   channels:     BTreeMap<String, String>,
   #[serde(default)]
   versions:     BTreeMap<String, ValencedVersion>,
   #[serde(default, rename = "type")]
   kind:         Option<String>,
   #[serde(default)]
   tags:         Vec<String>,
   /// What it brings: `colors`, `icons`, `fonts`, `emojis`, `plugin`.
   #[serde(default)]
   contains:     Vec<String>,
}

impl Entry {
   /// The entry as the catalog lists it, its download resolved against
   /// `index`.
   fn resolve(self, index: &str) -> Result<Listed, String> {
      if !plugin_name(&self.name) {
         return Err(format!("{:?} is not a plugin name", self.name));
      }
      let format = self.format.unwrap_or_else(|| {
         if self.url.as_deref().is_some_and(names_wasm) {
            Format::Wasm
         } else {
            Format::Js
         }
      });
      let url = match &self.url {
         Some(url) => crate::fetch::resolve(index, url.trim()),
         None => crate::fetch::resolve(index, &format!("{}.{}", self.name, format.extension())),
      };
      if !url.starts_with("https://") {
         return Err(format!("{}: {url} is not an https:// link", self.name));
      }
      let sha256 = checked_sha256(&self.name, self.sha256)?;
      let mut download = Download { url, sha256 };
      let mut version = self.version;
      let mut versions = checked_versions(index, &self.name, self.versions);
      if let Some(listed) = &version
         && !versions.iter().any(|(other, _)| other == listed)
      {
         versions.push((listed.clone(), download.clone()));
         versions.sort_by(|(a, _), (b, _)| version_order(b, a));
      }
      let channels = checked_channels(index, &self.name, self.channels, &versions);
      // Channels decide the default download when the entry lists them.
      if channels.iter().any(|(channel, _)| channel == LATEST)
         && let Some((latest, at)) = current(&channels, &versions)
      {
         version = Some(latest);
         download = at;
      }
      let theme = theme_tagged(self.kind.as_deref(), &self.tags);
      let contains = crate::plugin_themes::contents::parse(
         self.contains
            .iter()
            .chain(&self.tags)
            .map(String::as_str)
            .chain(self.kind.as_deref()),
      );
      let platform = if index == SUNBIRD_PLUGINS && DESKTOP_IN_PRACTICE.contains(&self.name.as_str()) {
         crate::PluginPlatform::AnyOf(vec!["desktop".to_owned()])
      } else {
         self.platform
      };
      Ok(Listed {
         authors: people(self.author.as_deref(), &self.contributors),
         name: self.name,
         description: self.description,
         warning: self.warning.filter(|warning| !warning.is_empty()),
         platform,
         format,
         repo: Some(index.to_owned()),
         download: Some(download),
         version,
         versions,
         channels,
         theme,
         contains,
      })
   }
}

/// Whether `name` is safe as a file stem under `plugins/`.
pub(crate) fn plugin_name(name: &str) -> bool {
   (1..=64).contains(&name.len())
      && name
         .bytes()
         .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn names_wasm(url: &str) -> bool {
   url.split(['?', '#'])
      .next()
      .unwrap_or_default()
      .to_ascii_lowercase()
      .ends_with(".wasm")
}

/// A GitHub owner or repository name.
fn github_name(part: &str) -> bool {
   !part.is_empty()
      && part != "."
      && part != ".."
      && part
         .bytes()
         .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// The latest release's `external.json`, which `bundle-plugins.ts` reads for
/// `{ "repo": "owner/repo" }` too.
fn release_index(owner: &str, repo: &str) -> String {
   format!("https://github.com/{owner}/{repo}/releases/latest/download/external.json")
}

/// The index URL `input` names: an https URL, `owner/repo`, or a GitHub repo
/// page, both of which stand for its latest release's `external.json`.
pub fn index_url(input: &str) -> Result<String, RepoError> {
   let input = input.trim();
   let bad = || RepoError::Address(input.to_owned());
   if input.is_empty() || input.chars().any(char::is_whitespace) {
      return Err(bad());
   }
   if let Some(rest) = input.strip_prefix("https://") {
      let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
      if host.is_empty() {
         return Err(bad());
      }
      let path = path.split(['?', '#']).next().unwrap_or_default();
      let segments = path
         .split('/')
         .filter(|segment| !segment.is_empty())
         .collect::<Vec<_>>();
      if host.eq_ignore_ascii_case("github.com")
         && let [owner, repo] = segments.as_slice()
         && github_name(owner)
         && github_name(repo)
      {
         return Ok(release_index(owner, repo.trim_end_matches(".git")));
      }
      return Ok(input.to_owned());
   }
   match input.split_once('/') {
      Some((owner, repo)) if github_name(owner) && github_name(repo) => {
         Ok(release_index(owner, repo))
      },
      _ => Err(bad()),
   }
}

/// Repository `url`'s name: what its index last called it, a default's own
/// name, else [`fallback_label`].
#[must_use]
pub fn label(url: &str) -> String {
   if let Some(name) = names().get(url) {
      return name.clone();
   }
   if let Some((_, name)) = DEFAULTS.iter().find(|(default, _)| *default == url) {
      return (*name).to_owned();
   }
   fallback_label(url)
}

/// A short name for an index that gives none: `owner/repo` for a GitHub
/// release or raw file, else the host and path without the index's file
/// name (`plugins.example.com/rusty`).
#[must_use]
pub fn fallback_label(url: &str) -> String {
   if let Some(repo) = url
      .strip_prefix("https://github.com/")
      .and_then(|rest| rest.strip_suffix("/releases/latest/download/external.json"))
      .filter(|repo| repo.split('/').count() == 2)
   {
      return repo.to_owned();
   }
   if let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/") {
      let parts = rest.split('/').collect::<Vec<_>>();
      if let [owner, repo, ..] = parts.as_slice() {
         return format!("{owner}/{repo}");
      }
   }
   let bare = url
      .strip_prefix("https://")
      .unwrap_or(url)
      .split(['?', '#'])
      .next()
      .unwrap_or_default()
      .trim_end_matches('/');
   let bare = match bare.rsplit_once('/') {
      Some((rest, file)) if file.to_ascii_lowercase().ends_with(".json") => rest,
      _ => bare,
   };
   let bare = bare.strip_prefix("www.").unwrap_or(bare);
   if bare.is_empty() { url.to_owned() } else { bare.to_owned() }
}

/// A repository name fit for a row: trimmed, one line, at most 64 chars.
fn clean_name(name: Option<String>) -> Option<String> {
   let name = name?
      .split_whitespace()
      .collect::<Vec<_>>()
      .join(" ");
   (!name.is_empty()).then(|| name.chars().take(64).collect())
}

/// The plugins index `index` lists. An entry that names no safe plugin or
/// download is left out, and the rest still load.
pub fn parse_index(index: &str, body: &[u8]) -> Result<Index, String> {
   if body.len() > INDEX_LIMIT {
      return Err(format!("the index is over {} KiB", INDEX_LIMIT >> 10));
   }
   let (name, resolved) = match serde_json::from_slice::<Vec<Entry>>(body) {
      Ok(entries) => {
         (None, entries.into_iter().map(|entry| entry.resolve(index)).collect::<Vec<_>>())
      },
      Err(err) => {
         if let Ok(named) = serde_json::from_slice::<NamedIndex>(body) {
            let resolved = named
               .plugins
               .into_iter()
               .map(|entry| entry.resolve(index))
               .collect::<Vec<_>>();
            (named.name, resolved)
         } else {
            // Valenced's format: one object with the plugins by ID.
            let valenced = serde_json::from_slice::<ValencedIndex>(body)
               .map_err(|_| format!("not a plugin index: {err}"))?;
            if valenced.format != 1 {
               return Err(format!(
                  "index format {} is newer than Rusty reads",
                  valenced.format
               ));
            }
            let resolved = valenced
               .plugins
               .into_iter()
               .map(|(id, plugin)| plugin.resolve(&id, index))
               .collect::<Vec<_>>();
            (valenced.name, resolved)
         }
      },
   };
   let mut listed = Vec::<Listed>::new();
   for item in resolved {
      match item {
         Ok(item) if listed.iter().any(|other| other.name == item.name) => {
            log::info!("plugin repo {index}: {} is listed twice", item.name);
         },
         Ok(item) => listed.push(item),
         Err(err) => log::info!("plugin repo {index}: {err}"),
      }
   }
   Ok(Index {
      name: clean_name(name),
      listed,
   })
}

/// Downloads and reads repository `url`'s index, remembering its name.
fn fetch_index(url: &str) -> Result<Vec<Listed>, String> {
   let body = crate::fetch::get(url).map_err(|err| err.to_string())?;
   let index = parse_index(url, &body)?;
   remember_name(url, index.name);
   Ok(index.listed)
}

fn home_file(name: &str) -> Option<PathBuf> {
   crate::state().map(|state| state.home.join(name))
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> RepoError + '_ {
   move |source| {
      RepoError::Io {
         path: path.to_owned(),
         source,
      }
   }
}

/// A JSON file in Sunbird's home, or `T`'s default when it is missing or
/// does not parse.
fn read_json<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
   match std::fs::read(path) {
      Ok(bytes) => {
         serde_json::from_slice(&bytes).unwrap_or_else(|err| {
            log::warn!("{}: {err}", path.display());
            T::default()
         })
      },
      Err(err) if err.kind() == ErrorKind::NotFound => T::default(),
      Err(err) => {
         log::warn!("{}: {err}", path.display());
         T::default()
      },
   }
}

fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<(), RepoError> {
   let bytes = serde_json::to_vec_pretty(value)
      .map_err(|err| io_error(path)(io::Error::new(ErrorKind::InvalidData, err)))?;
   atomic_file::write_if_changed(path, &bytes).map_err(io_error(path))
}

fn read_names(file: &str) -> Vec<String> {
   home_file(file)
      .map(|path| read_json::<Vec<String>>(&path))
      .unwrap_or_default()
}

fn set_name(file: &str, name: &str, present: bool) -> Result<(), RepoError> {
   let path = home_file(file).ok_or(RepoError::NotStarted)?;
   let mut names = read_json::<Vec<String>>(&path);
   names.retain(|other| other != name);
   if present {
      names.push(name.to_owned());
   }
   write_json(&path, &names)?;
   crate::refresh_settings();
   Ok(())
}

/// Whether plugin `name` is kept at its installed version.
#[must_use]
pub fn held(name: &str) -> bool {
   read_names(HELD_FILE).iter().any(|other| other == name)
}

/// Keeps plugin `name` at its installed version, or lets it update again.
pub fn set_held(name: &str, held: bool) -> Result<(), RepoError> {
   // Letting it update again leaves the version it stayed on.
   if !held
      && matches!(plugin_ref(name), Some(PluginRef::Version(_)))
      && let Some(path) = home_file(REFS_FILE)
   {
      let mut refs = read_json::<BTreeMap<String, PluginRef>>(&path);
      refs.remove(name);
      write_json(&path, &refs)?;
   }
   set_name(HELD_FILE, name, held)
}

/// What plugin `name` follows, `None` for the `latest` channel.
#[must_use]
pub fn plugin_ref(name: &str) -> Option<PluginRef> {
   home_file(REFS_FILE)
      .map(|path| read_json::<BTreeMap<String, PluginRef>>(&path))
      .and_then(|mut refs| refs.remove(name))
}

/// Has plugin `name` follow `pick`, or `latest` with `None`. A version holds
/// the plugin there, a channel lets it update along the channel.
pub fn set_plugin_ref(name: &str, pick: Option<PluginRef>) -> Result<(), RepoError> {
   let path = home_file(REFS_FILE).ok_or(RepoError::NotStarted)?;
   let mut refs = read_json::<BTreeMap<String, PluginRef>>(&path);
   let held = matches!(pick, Some(PluginRef::Version(_)));
   match pick {
      Some(PluginRef::Channel(channel)) if channel == LATEST => refs.remove(name),
      Some(pick) => refs.insert(name.to_owned(), pick),
      None => refs.remove(name),
   };
   write_json(&path, &refs)?;
   set_held(name, held)
}

/// Where `item` serves what plugin `name` follows: its channel's version, or
/// the default download when the channel is gone or none was picked.
#[must_use]
pub fn followed(item: &Listed) -> Option<(Option<String>, Download)> {
   let channel = match plugin_ref(&item.name) {
      Some(PluginRef::Channel(channel)) => Some(channel),
      Some(PluginRef::Version(_)) | None => None,
   };
   channel
      .and_then(|channel| item.channels.iter().find(|(other, _)| *other == channel))
      .and_then(|(_, version)| item.versions.iter().find(|(other, _)| other == version))
      .map(|(version, download)| (Some(version.clone()), download.clone()))
      .or_else(|| item.download.clone().map(|download| (item.version.clone(), download)))
}

/// The version of plugin `name` that runs, as repository `repo`'s listing
/// knows it by its SHA-256.
#[must_use]
pub fn installed_version(name: &str) -> Option<String> {
   let running = crate::code_sha256(name)?;
   let repo = sources().get(name).cloned()?;
   let item = find(&repo, name)?;
   item
      .versions
      .iter()
      .find(|(_, download)| download.sha256.as_deref() == Some(running.as_str()))
      .map(|(version, _)| version.clone())
}

/// Whether repository `url` is on: listed, and updating its plugins.
#[must_use]
pub fn enabled(url: &str) -> bool {
   !read_names(DISABLED_FILE).iter().any(|other| other == url)
}

/// Turns repository `url` on or off.
pub fn set_enabled(url: &str, on: bool) -> Result<(), RepoError> {
   set_name(DISABLED_FILE, url, !on)
}

/// The repositories `path` lists, without any that are not https. A list
/// never saved starts with [`DEFAULTS`].
fn read_list(path: &Path) -> Vec<String> {
   if !path.exists() {
      return DEFAULTS.iter().map(|(url, _)| (*url).to_owned()).collect();
   }
   let mut urls = read_json::<Vec<String>>(path);
   urls.retain(|url| url.starts_with("https://"));
   urls.dedup();
   urls
}

/// Adds each default `list` has never had to it, first, once: an install
/// that predates a default gets it, and one the user removed stays removed.
/// Returns whether `list` changed.
fn offer_defaults(list: &mut Vec<String>, offered: &mut Vec<String>) -> bool {
   let mut changed = false;
   for (at, (url, _)) in DEFAULTS.iter().enumerate() {
      if offered.iter().any(|other| other == url) {
         continue;
      }
      offered.push((*url).to_owned());
      if !list.iter().any(|other| other == url) {
         list.insert(at.min(list.len()), (*url).to_owned());
         changed = true;
      }
   }
   changed
}

/// Repository names by index URL, read from [`NAMES_FILE`] once.
static NAMES: Mutex<Option<BTreeMap<String, String>>> = Mutex::new(None);

fn names() -> BTreeMap<String, String> {
   let mut guard = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
   if guard.is_none() {
      *guard = home_file(NAMES_FILE).map(|path| read_json(&path));
   }
   guard.clone().unwrap_or_default()
}

/// Keeps the name repository `url`'s index gives, for its rows before the
/// index loads again.
fn remember_name(url: &str, name: Option<String>) {
   let Some(path) = home_file(NAMES_FILE) else {
      return;
   };
   let mut guard = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
   let map = guard.get_or_insert_with(|| read_json(&path));
   let changed = match name {
      Some(name) => map.insert(url.to_owned(), name.clone()).as_ref() != Some(&name),
      None => map.remove(url).is_some(),
   };
   if changed && let Err(err) = write_json(&path, &*map) {
      log::warn!("saving repository names: {err}");
   }
}

/// The user's repositories, read from `repos.json` once the runtime started.
static REPOS: Mutex<Option<Vec<Repo>>> = Mutex::new(None);

fn with_repos<T>(f: impl FnOnce(&mut Vec<Repo>) -> T) -> T {
   let mut guard = REPOS.lock().unwrap_or_else(PoisonError::into_inner);
   if guard.is_none()
      && let Some(path) = home_file(LIST_FILE)
   {
      let existed = path.exists();
      let mut list = read_list(&path);
      if let Some(offered_path) = home_file(OFFERED_FILE) {
         let mut offered = read_json::<Vec<String>>(&offered_path);
         // Installs from before this file had Sunbird Plugins from the start.
         if existed && !offered_path.exists() {
            offered.push(SUNBIRD_PLUGINS.to_owned());
         }
         if offered.iter().any(|url| url == COMMUNITY_PLUGINS_RAW)
            && !offered.iter().any(|url| url == COMMUNITY_PLUGINS)
         {
            offered.push(COMMUNITY_PLUGINS.to_owned());
         }
         let before = offered.len();
         if offer_defaults(&mut list, &mut offered)
            && let Err(err) = write_json(&path, &list)
         {
            log::warn!("adding default repositories: {err}");
         }
         if offered.len() != before
            && let Err(err) = write_json(&offered_path, &offered)
         {
            log::warn!("{err}");
         }
      }
      *guard = Some(
         list
            .into_iter()
            .map(|url| {
               Repo {
                  url,
                  state: Fetch::Unfetched,
               }
            })
            .collect(),
      );
   }
   match guard.as_mut() {
      Some(repos) => f(repos),
      None => f(&mut Vec::new()),
   }
}

/// The user's repositories and what each last fetch found.
#[must_use]
pub fn list() -> Vec<Repo> {
   with_repos(|repos| repos.clone())
}

/// Adds the repository `input` names once its index loads and lists a
/// plugin, so a wrong address is never saved. It downloads the index, so
/// call it off Discord's UI thread. Returns its index URL.
pub fn add(input: &str) -> Result<String, RepoError> {
   let given = index_url(input)?;
   let path = home_file(LIST_FILE).ok_or(RepoError::NotStarted)?;
   let present = |url: &str| with_repos(|repos| repos.iter().any(|repo| repo.url == url));
   if present(&given) {
      return Err(RepoError::Duplicate(label(&given)));
   }
   // `https://site/rusty` stands for `https://site/rusty/index.json` when it is
   // not an index itself.
   let (url, listed) = match fetch_index(&given) {
      Ok(listed) => (given, listed),
      Err(err) if given.starts_with("https://") && !given.ends_with(".json") => {
         let nested = format!("{}/index.json", given.trim_end_matches('/'));
         match fetch_index(&nested) {
            Ok(listed) => (nested, listed),
            Err(_) => return Err(RepoError::Fetch(err)),
         }
      },
      Err(err) => return Err(RepoError::Fetch(err)),
   };
   if present(&url) {
      return Err(RepoError::Duplicate(label(&url)));
   }
   let added = |repos: &[Repo]| repos.iter().any(|repo| repo.url == url);
   if listed.is_empty() {
      return Err(RepoError::Empty(label(&url)));
   }
   with_repos(|repos| {
      // Another add of the same address may have finished while this one
      // downloaded.
      if added(repos) {
         return Err(RepoError::Duplicate(label(&url)));
      }
      let mut urls = repos
         .iter()
         .map(|repo| repo.url.clone())
         .collect::<Vec<_>>();
      urls.push(url.clone());
      write_json(&path, &urls)?;
      repos.push(Repo {
         url:   url.clone(),
         state: Fetch::Loaded(listed),
      });
      Ok(())
   })?;
   log::info!("added plugin repo {url}");
   crate::refresh_settings();
   Ok(url)
}

/// Removes repository `url`. Plugins installed from it stay, without updates.
pub fn remove(url: &str) -> Result<(), RepoError> {
   let path = home_file(LIST_FILE).ok_or(RepoError::NotStarted)?;
   with_repos(|repos| {
      let urls = repos
         .iter()
         .map(|repo| repo.url.clone())
         .filter(|other| other != url)
         .collect::<Vec<_>>();
      write_json(&path, &urls)?;
      repos.retain(|repo| repo.url != url);
      Ok::<_, RepoError>(())
   })?;
   log::info!("removed plugin repo {url}");
   crate::refresh_settings();
   Ok(())
}

/// Moves repository `url` one place up (`up`) or down the list, which orders
/// Browse and decides which repository's copy of a plugin wins.
pub fn move_by(url: &str, up: bool) -> Result<(), RepoError> {
   let path = home_file(LIST_FILE).ok_or(RepoError::NotStarted)?;
   with_repos(|repos| {
      let Some(from) = repos.iter().position(|repo| repo.url == url) else {
         return Ok::<_, RepoError>(());
      };
      let to = if up { from.checked_sub(1) } else { Some(from + 1) };
      let Some(to) = to.filter(|to| *to < repos.len()) else {
         return Ok(());
      };
      repos.swap(from, to);
      let urls = repos
         .iter()
         .map(|repo| repo.url.clone())
         .collect::<Vec<_>>();
      write_json(&path, &urls)
   })?;
   crate::refresh_settings();
   Ok(())
}

/// Fetches repository `url`'s index again, in the background.
pub fn refresh(url: &str) {
   fetch(url);
}

/// Fetches repository `url`'s index in the background.
fn fetch(url: &str) {
   let set = |url: &str, state: Fetch| {
      with_repos(|repos| {
         if let Some(repo) = repos.iter_mut().find(|repo| repo.url == url) {
            repo.state = state;
         }
      });
      crate::refresh_settings();
   };
   set(url, Fetch::Loading);
   let url = url.to_owned();
   thread::spawn(move || {
      let state = match fetch_index(&url) {
         Ok(listed) => Fetch::Loaded(listed),
         Err(err) => {
            log::info!("plugin repo {url}: {err}");
            Fetch::Failed(err)
         },
      };
      set(&url, state);
   });
}

/// Fetches every repository not fetched yet, or with `again` every one not
/// on its way.
pub fn fetch_all(again: bool) {
   let due = with_repos(|repos| {
      repos
         .iter()
         .filter(|repo| {
            match repo.state {
               Fetch::Unfetched => true,
               Fetch::Loading => false,
               Fetch::Loaded(_) | Fetch::Failed(_) => again,
            }
         })
         .map(|repo| repo.url.clone())
         .collect::<Vec<_>>()
   });
   for url in due {
      fetch(&url);
   }
}

/// Plugin `name` as repository `repo` last listed it.
#[must_use]
pub fn find(repo: &str, name: &str) -> Option<Listed> {
   with_repos(|repos| {
      repos
         .iter()
         .find(|other| other.url == repo)
         .and_then(|repo| {
            match &repo.state {
               Fetch::Loaded(listed) => listed.iter().find(|item| item.name == name).cloned(),
               Fetch::Unfetched | Fetch::Loading | Fetch::Failed(_) => None,
            }
         })
   })
}

/// Each plugin installed from a repository, with that repository's index.
pub type Sources = BTreeMap<String, String>;

/// Read from `plugin-sources.json` once the runtime started.
static SOURCES: Mutex<Option<Sources>> = Mutex::new(None);

fn sources_lock() -> Option<(MutexGuard<'static, Option<Sources>>, PathBuf)> {
   let path = home_file(SOURCES_FILE)?;
   let mut guard = SOURCES.lock().unwrap_or_else(PoisonError::into_inner);
   if guard.is_none() {
      *guard = Some(read_json(&path));
   }
   Some((guard, path))
}

/// The repository each plugin installed from one came from.
#[must_use]
pub fn sources() -> Sources {
   sources_lock()
      .and_then(|(guard, _)| guard.clone())
      .unwrap_or_default()
}

/// Records that plugin `name` came from `repo`, or from no repository.
pub(crate) fn record(name: &str, repo: Option<&str>) {
   let Some((mut guard, path)) = sources_lock() else {
      return;
   };
   let Some(sources) = guard.as_mut() else {
      return;
   };
   let changed = match repo {
      Some(repo) => sources.insert(name.to_owned(), repo.to_owned()).as_deref() != Some(repo),
      None => sources.remove(name).is_some(),
   };
   if changed && let Err(err) = write_json(&path, &*sources) {
      log::error!("recording where {name} came from: {err}");
   }
}

#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
   crate::hex(&sha2::Sha256::digest(bytes))
}

/// Downloads `download` and checks it against its SHA-256, when known.
pub fn fetch_verified(download: &Download) -> Result<Vec<u8>, crate::Error> {
   let bytes = crate::fetch::get(&download.url)?;
   if let Some(expected) = &download.sha256 {
      let actual = sha256(&bytes);
      if actual != *expected {
         return Err(crate::Error::HashMismatch {
            url: download.url.clone(),
            expected: expected.clone(),
            actual,
         });
      }
   }
   Ok(bytes)
}

/// Installs plugin `name` from repository `repo` through the same checks as
/// any other install, and remembers the repository for its updates.
pub fn install(
   repo: &str,
   name: &str,
   download: &Download,
) -> Result<crate::installer::Installed, crate::Error> {
   let bytes = fetch_verified(download)?;
   crate::add(name.to_owned(), bytes, &download.url, Some(repo))
}

/// A newer copy of a plugin installed from a repository.
pub(crate) struct Newer {
   pub name:     String,
   /// With the SHA-256 of what this check downloaded, so the update installs
   /// those bytes or nothing.
   pub download: Download,
   pub crc:      u32,
   pub wasm:     bool,
}

/// What the repositories in `installed` (plugin, repository) list newer than
/// the running copies. A repository the user removed, or that does not
/// answer, offers nothing.
pub(crate) fn updates(installed: &[(String, String)]) -> Vec<Newer> {
   let added = with_repos(|repos| {
      repos
         .iter()
         .map(|repo| repo.url.clone())
         .collect::<Vec<_>>()
   });
   let mut by_repo = BTreeMap::<&str, Vec<&str>>::new();
   for (name, repo) in installed {
      if added.contains(repo) && enabled(repo) && !held(name) {
         by_repo.entry(repo).or_default().push(name);
      }
   }
   let mut newer = Vec::new();
   for (repo, names) in by_repo {
      let listed = match fetch_index(repo) {
         Ok(listed) => listed,
         Err(err) => {
            log::info!("update check: plugin repo {repo}: {err}");
            continue;
         },
      };
      for name in names {
         let Some((_, download)) = listed.iter().find(|item| item.name == name).and_then(followed)
         else {
            continue;
         };
         if download.sha256.is_some() && download.sha256 == crate::code_sha256(name) {
            continue;
         }
         let bytes = match fetch_verified(&download) {
            Ok(bytes) => bytes,
            Err(err) => {
               log::info!("update check: {name} from {repo}: {err}");
               continue;
            },
         };
         // A zip artifact is compared by the plugin it carries.
         let plugin = match crate::payload(name, bytes.clone()) {
            Ok(plugin) => plugin,
            Err(err) => {
               log::info!("update check: {name} from {repo}: {err}");
               continue;
            },
         };
         let crc = crc32fast::hash(&plugin);
         if crate::code_crc(name).is_none_or(|running| running == crc) {
            continue;
         }
         let listed = if bytes.starts_with(crate::WASM_MAGIC) {
            crate::wasm::version_of(&bytes)
         } else {
            std::str::from_utf8(&bytes)
               .ok()
               .and_then(|source| crate::Header::from(source).version)
         };
         let running = crate::plugins()
            .into_iter()
            .find(|plugin| plugin.name == name)
            .and_then(|plugin| plugin.header.version);
         // A different build under the same version is an update: Sunbird
         // rebuilds its plugins without bumping them. Only an older one waits.
         if let (Some(listed), Some(running)) = (listed, running)
            && crate::update::newer_version(&running, &listed) == Some(true)
         {
            continue;
         }
         newer.push(Newer {
            name: name.to_owned(),
            download: Download {
               url:    download.url,
               sha256: Some(sha256(&bytes)),
            },
            crc,
            wasm: plugin.starts_with(crate::WASM_MAGIC),
         });
      }
   }
   newer
}

#[cfg(test)]
mod tests {
   use super::*;

   const INDEX: &str = "https://example.com/sunbird/index.json";

   #[test]
   fn reads_addresses() {
      assert_eq!(
         index_url(" someone/plugins ").unwrap(),
         "https://github.com/someone/plugins/releases/latest/download/external.json"
      );
      assert_eq!(
         index_url("https://github.com/someone/plugins.git").unwrap(),
         "https://github.com/someone/plugins/releases/latest/download/external.json"
      );
      assert_eq!(index_url(INDEX).unwrap(), INDEX);
      for bad in [
         "",
         "http://example.com/index.json",
         "someone",
         "some one/plugins",
         "../plugins",
         "a/b/c",
         "https://",
      ] {
         assert!(index_url(bad).is_err(), "{bad}");
      }
      assert_eq!(
         label("https://github.com/someone/plugins/releases/latest/download/external.json"),
         "someone/plugins"
      );
      assert_eq!(fallback_label(INDEX), "example.com/sunbird");
      assert_eq!(
         fallback_label("https://plugins.dariussbezy.fun/rusty/index.json"),
         "plugins.dariussbezy.fun/rusty"
      );
      assert_eq!(fallback_label(COMMUNITY_PLUGINS_RAW), "Rusty-Discord/rusty-community-plugins");
      assert_eq!(label(COMMUNITY_PLUGINS), "Rusty Community Plugins");
      assert_eq!(label(SUNBIRD_PLUGINS), "Sunbird Plugins");
   }

   #[test]
   fn reads_site_and_release_indexes() {
      let site = br#"[
         {"name": "translate", "description": "Translates", "warning": ""},
         {"name": "shader", "description": "Shades", "format": "wasm",
          "platform": ["linux-x86_64"]}
      ]"#;
      let listed = parse_index(INDEX, site).unwrap().listed;
      assert_eq!(listed.len(), 2);
      assert_eq!(listed[0].warning, None);
      assert_eq!(listed[0].repo.as_deref(), Some(INDEX));
      assert_eq!(
         listed[0].download,
         Some(Download {
            url:    "https://example.com/sunbird/translate.js".to_owned(),
            sha256: None,
         })
      );
      assert_eq!(
         listed[1].download.as_ref().unwrap().url,
         "https://example.com/sunbird/shader.wasm"
      );

      let hash = "AB".repeat(32);
      let release = format!(
         r#"[{{"name": "pin-dms", "url": "dist/pin.wasm?raw=1", "sha256": "{hash}"}},
            {{"name": "abs", "url": "https://cdn.example.org/abs.js"}}]"#
      );
      let listed = parse_index(INDEX, release.as_bytes()).unwrap().listed;
      assert!(listed[0].format == Format::Wasm);
      assert_eq!(
         listed[0].download,
         Some(Download {
            url:    "https://example.com/sunbird/dist/pin.wasm?raw=1".to_owned(),
            sha256: Some(hash.to_ascii_lowercase()),
         })
      );
      assert_eq!(
         listed[1].download.as_ref().unwrap().url,
         "https://cdn.example.org/abs.js"
      );
   }

   #[test]
   fn leaves_out_unsafe_entries() {
      let body = br#"[
         {"name": "../escape"},
         {"name": "plain-http", "url": "http://example.com/a.js"},
         {"name": "bad-hash", "sha256": "1234"},
         {"name": "good"},
         {"name": "good", "url": "other.js"}
      ]"#;
      let listed = parse_index(INDEX, body).unwrap().listed;
      assert_eq!(
         listed
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
         ["good"]
      );
      assert!(parse_index(INDEX, b"{\"plugins\": {}}").is_err());
      assert!(parse_index(INDEX, b"<html>").is_err());
      let huge = format!("[{}]", " ".repeat(INDEX_LIMIT));
      assert!(parse_index(INDEX, huge.as_bytes()).is_err());
   }

   #[test]
   fn keeps_lists_and_sources_on_disk() {
      let dir = std::env::temp_dir().join(format!(
         "sunbird-repos-{}-{}",
         std::process::id(),
         std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
      ));
      std::fs::create_dir_all(&dir).unwrap();
      let list = dir.join(LIST_FILE);
      assert_eq!(read_list(&list), [COMMUNITY_PLUGINS, SUNBIRD_PLUGINS]);
      write_json(&list, &[INDEX, "http://example.com/old.json"]).unwrap();
      assert_eq!(read_list(&list), [INDEX]);
      std::fs::write(&list, b"not json").unwrap();
      assert_eq!(read_list(&list), Vec::<String>::new());

      let sources = dir.join(SOURCES_FILE);
      let mut map = BTreeMap::new();
      map.insert("pin-dms".to_owned(), INDEX.to_owned());
      write_json(&sources, &map).unwrap();
      assert_eq!(read_json::<Sources>(&sources), map);
      std::fs::remove_dir_all(dir).unwrap();
   }

   #[test]
   fn reads_names_channels_and_themes() {
      let hash = "ab".repeat(32);
      let named = format!(
         r#"{{"name": "  My\n Plugins ", "plugins": [
            {{"name": "ocean", "type": "theme", "version": "1.0.0",
              "channels": {{"latest": "1.0.0", "beta": "1.1.0-beta.1"}},
              "versions": {{"1.1.0-beta.1": {{"url": "ocean-beta.js", "sha256": "{hash}"}}}}}},
            {{"name": "plain"}}]}}"#
      );
      let index = parse_index(INDEX, named.as_bytes()).unwrap();
      assert_eq!(index.name.as_deref(), Some("My Plugins"));
      let ocean = &index.listed[0];
      assert!(ocean.theme);
      assert!(!index.listed[1].theme);
      assert_eq!(ocean.version.as_deref(), Some("1.0.0"));
      assert_eq!(
         ocean
            .channels
            .iter()
            .map(|(channel, _)| channel.as_str())
            .collect::<Vec<_>>(),
         ["latest", "beta"]
      );
      assert_eq!(ocean.versions[0].0, "1.1.0-beta.1");

      let valenced = format!(
         r#"{{"format": 1, "name": "Valenced Community Plugins", "plugins": {{
            "a.b.SilentTyping": {{"name": "Silent Typing", "tags": ["fonts"],
               "channels": {{"latest": "2.0.0", "beta": "9.0.0"}},
               "versions": {{"2.0.0": {{"url": "https://x.example/2.zip", "sha256": "{hash}"}}}}}}}}}}"#
      );
      let index = parse_index(INDEX, valenced.as_bytes()).unwrap();
      assert_eq!(index.name.as_deref(), Some("Valenced Community Plugins"));
      let silent = &index.listed[0];
      assert_eq!(silent.name, "silent-typing");
      assert!(silent.theme);
      // `beta` points to a version the index doesn't serve.
      assert_eq!(silent.channels.len(), 1);
   }

   #[test]
   fn offers_each_default_once() {
      let mut list = vec![SUNBIRD_PLUGINS.to_owned(), INDEX.to_owned()];
      let mut offered = vec![SUNBIRD_PLUGINS.to_owned()];
      assert!(offer_defaults(&mut list, &mut offered));
      assert_eq!(list, [COMMUNITY_PLUGINS, SUNBIRD_PLUGINS, INDEX]);
      list.remove(0);
      assert!(!offer_defaults(&mut list, &mut offered));
      assert_eq!(list, [SUNBIRD_PLUGINS, INDEX]);
   }

   #[test]
   fn checks_downloads_against_their_hash() {
      assert_eq!(
         sha256(b"abc"),
         "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
      );
   }
}
