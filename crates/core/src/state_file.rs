//! Small TOML files in `$XDG_STATE_HOME/argvus/files`.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FOLDER: &str = "argvus/files";

/// The saved state, or the defaults when there is none that can be read.
pub fn load<T: DeserializeOwned + Default>(name: &str) -> T {
  file_path(name).map_or_else(T::default, |path| read(&path))
}

pub fn save<T: Serialize>(name: &str, state: &T) -> io::Result<()> {
  let path = file_path(name).ok_or_else(|| io::Error::other("HOME is not set"))?;
  write(&path, state)
}

pub fn read<T: DeserializeOwned + Default>(path: &Path) -> T {
  let Ok(text) = fs::read_to_string(path) else {
    return T::default();
  };
  toml::from_str(&text).unwrap_or_else(|error| {
    log::warn!("{} is not valid: {error}", path.display());
    T::default()
  })
}

pub fn write<T: Serialize>(path: &Path, state: &T) -> io::Result<()> {
  if let Some(folder) = path.parent() {
    fs::create_dir_all(folder)?;
  }
  // A reader never sees half a file.
  let temporary = path.with_extension("toml.new");
  fs::write(
    &temporary,
    toml::to_string(state).map_err(io::Error::other)?,
  )?;
  fs::rename(temporary, path)
}

fn file_path(name: &str) -> Option<PathBuf> {
  let absolute = |name| {
    env::var_os(name)
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
  };
  absolute("XDG_STATE_HOME")
    .or_else(|| absolute("HOME").map(|home| home.join(".local/state")))
    .map(|folder| folder.join(FOLDER).join(name))
}
