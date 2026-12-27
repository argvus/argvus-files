//! How the user left the file chooser, kept in
//! `$XDG_STATE_HOME/argvus/files/chooser.toml`.
//!
//! The window writes it when the user changes the view, the hidden files or the
//! order, and when a file is chosen, so the next one opens the same way.

use crate::entry::Sort;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FILE: &str = "argvus/files/chooser.toml";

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
    file_path().map_or_else(Self::default, |path| Self::read(&path))
  }

  pub fn save(&self) -> io::Result<()> {
    let path = file_path().ok_or_else(|| io::Error::other("HOME is not set"))?;
    self.write(&path)
  }

  fn read(path: &Path) -> Self {
    let Ok(text) = fs::read_to_string(path) else {
      return Self::default();
    };
    toml::from_str(&text).unwrap_or_else(|error| {
      log::warn!("{} is not valid: {error}", path.display());
      Self::default()
    })
  }

  fn write(&self, path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
      fs::create_dir_all(folder)?;
    }
    // A reader never sees half a file.
    let temporary = path.with_extension("toml.new");
    fs::write(&temporary, toml::to_string(self).map_err(io::Error::other)?)?;
    fs::rename(temporary, path)
  }
}

fn file_path() -> Option<PathBuf> {
  let absolute = |name| {
    env::var_os(name)
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
  };
  absolute("XDG_STATE_HOME")
    .or_else(|| absolute("HOME").map(|home| home.join(".local/state")))
    .map(|folder| folder.join(FILE))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entry::SortBy;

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
    settings.write(&path).unwrap();
    assert_eq!(Settings::read(&path), settings);
  }

  #[test]
  fn a_partial_or_broken_file_falls_back_to_the_defaults() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("chooser.toml");
    fs::write(&path, "shows_hidden = true").unwrap();
    assert!(Settings::read(&path).shows_hidden);
    assert_eq!(Settings::read(&path).sort, Sort::default());
    fs::write(&path, "view = 3").unwrap();
    assert_eq!(Settings::read(&path), Settings::default());
  }
}
