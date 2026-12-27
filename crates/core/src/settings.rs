//! How the user left the file chooser, kept in
//! `$XDG_STATE_HOME/argvus/files/chooser.toml`.
//!
//! The window writes it when the user changes the view, the hidden files or the
//! order, and when a file is chosen, so the next one opens the same way.

use crate::entry::Sort;
use crate::state_file;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::PathBuf;

const FILE: &str = "chooser.toml";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
  #[default]
  List,
  Grid,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
  pub view: View,
  pub shows_hidden: bool,
  /// Where the last file was chosen, for applications that suggest no folder.
  pub last_folder: Option<PathBuf>,
  // A table goes after the plain values in TOML.
  pub sort: Sort,
}

impl Settings {
  /// The saved state, or the defaults when there is none to read.
  pub fn load() -> Self {
    state_file::load(FILE)
  }

  pub fn save(&self) -> io::Result<()> {
    state_file::save(FILE, self)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entry::SortBy;
  use std::fs;

  #[test]
  fn the_state_survives_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("files/chooser.toml");
    let settings = Settings {
      view: View::Grid,
      shows_hidden: true,
      last_folder: Some("/tmp".into()),
      sort: Sort {
        by: SortBy::Modified,
        is_descending: true,
      },
    };
    state_file::write(&path, &settings).unwrap();
    assert_eq!(state_file::read::<Settings>(&path), settings);
  }

  #[test]
  fn a_partial_or_broken_file_falls_back_to_the_defaults() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("chooser.toml");
    fs::write(&path, "shows_hidden = true").unwrap();
    assert!(state_file::read::<Settings>(&path).shows_hidden);
    assert_eq!(state_file::read::<Settings>(&path).sort, Sort::default());
    fs::write(&path, "view = 3").unwrap();
    assert_eq!(state_file::read::<Settings>(&path), Settings::default());
  }
}
