//! How the user left the file manager, kept in
//! `$XDG_STATE_HOME/argvus/files/manager.toml`.

use crate::entry::{Entry, Sort};
use crate::settings::View;
use crate::state_file;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::io;
use std::path::PathBuf;

const FILE: &str = "manager.toml";
/// Number of sizes the files can be shown in.
pub const ZOOM_LEVELS: usize = 5;
const DEFAULT_ZOOM: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
  pub view: View,
  pub shows_hidden: bool,
  pub folders_first: bool,
  /// Position among the sizes; [`Preferences::zoom`] keeps it valid.
  zoom: usize,
  pub shows_places: bool,
  pub places_width: i32,
  /// Whether a window without a folder to open shows the last tabs again.
  pub reopens_tabs: bool,
  pub tabs: Vec<PathBuf>,
  // A table goes after the plain values in TOML.
  pub sort: Sort,
}

impl Default for Preferences {
  fn default() -> Self {
    Self {
      view: View::default(),
      shows_hidden: false,
      folders_first: true,
      zoom: DEFAULT_ZOOM,
      shows_places: true,
      places_width: 220,
      reopens_tabs: false,
      tabs: Vec::new(),
      sort: Sort::default(),
    }
  }
}

impl Preferences {
  pub fn load() -> Self {
    state_file::load(FILE)
  }

  pub fn save(&self) -> io::Result<()> {
    state_file::save(FILE, self)
  }

  pub fn zoom(&self) -> usize {
    self.zoom.min(ZOOM_LEVELS - 1)
  }

  pub fn zoom_in(&mut self) {
    self.zoom = (self.zoom() + 1).min(ZOOM_LEVELS - 1);
  }

  pub fn zoom_out(&mut self) {
    self.zoom = self.zoom().saturating_sub(1);
  }

  pub fn reset_zoom(&mut self) {
    self.zoom = DEFAULT_ZOOM;
  }

  pub fn compare(&self, left: &Entry, right: &Entry) -> Ordering {
    if self.folders_first {
      self.sort.compare(left, right)
    } else {
      self.sort.compare_mixed(left, right)
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::fs;

  #[test]
  fn preferences_survive_a_restart_and_broken_ones_are_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("files/manager.toml");
    let mut preferences = Preferences {
      shows_hidden: true,
      places_width: 300,
      ..Preferences::default()
    };
    preferences.zoom_in();
    state_file::write(&path, &preferences).unwrap();
    assert_eq!(state_file::read::<Preferences>(&path), preferences);
    fs::write(&path, "zoom = \"large\"").unwrap();
    assert_eq!(
      state_file::read::<Preferences>(&path),
      Preferences::default()
    );
  }

  #[test]
  fn the_zoom_stays_among_the_sizes() {
    let mut preferences: Preferences = toml::from_str("zoom = 99").unwrap();
    assert_eq!(preferences.zoom(), ZOOM_LEVELS - 1);
    preferences.zoom_in();
    assert_eq!(preferences.zoom(), ZOOM_LEVELS - 1);
    for _ in 0..10 {
      preferences.zoom_out();
    }
    assert_eq!(preferences.zoom(), 0);
  }
}
