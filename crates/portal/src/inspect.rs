//! What is at a path before it is chosen, read outside the window's thread.

use argvus_files_core::name::unique;
use gtk::gio;
use gtk::prelude::*;
use std::collections::HashSet;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
  Folder,
  /// A file that can be replaced.
  File,
  /// Nothing yet, in a folder that accepts new files.
  Free,
  /// The file or its folder does not accept changes.
  ReadOnly,
  /// Its folder does not exist.
  NoFolder,
}

pub async fn inspect(path: PathBuf) -> Target {
  gio::spawn_blocking(move || look_at(&path))
    .await
    .unwrap_or(Target::ReadOnly)
}

fn look_at(path: &Path) -> Target {
  if path.is_dir() {
    return Target::Folder;
  }
  // A broken link is not free: saving there would write to its target.
  if path.symlink_metadata().is_ok() {
    return if can_write(path) {
      Target::File
    } else {
      Target::ReadOnly
    };
  }
  match path.parent() {
    Some(folder) if folder.is_dir() => {
      if can_write(folder) {
        Target::Free
      } else {
        Target::ReadOnly
      }
    }
    _ => Target::NoFolder,
  }
}

fn can_write(path: &Path) -> bool {
  gio::File::for_path(path)
    .query_info(
      gio::FILE_ATTRIBUTE_ACCESS_CAN_WRITE,
      gio::FileQueryInfoFlags::NONE,
      gio::Cancellable::NONE,
    )
    .is_ok_and(|info| info.boolean(gio::FILE_ATTRIBUTE_ACCESS_CAN_WRITE))
}

/// Paths in `folder` for these names. A taken name gets a number, so nothing
/// is replaced, and two equal names stay apart. `None` when the folder does
/// not accept files.
pub async fn free_paths(folder: PathBuf, names: Vec<OsString>) -> Option<Vec<PathBuf>> {
  gio::spawn_blocking(move || {
    if !can_write(&folder) {
      return None;
    }
    let mut given = HashSet::new();
    Some(
      names
        .iter()
        .map(|name| {
          let free = unique(name, |candidate| {
            given.contains(candidate) || folder.join(candidate).symlink_metadata().is_ok()
          });
          given.insert(free.clone());
          folder.join(free)
        })
        .collect(),
    )
  })
  .await
  .unwrap_or_default()
}

pub async fn create_folder(path: PathBuf) -> io::Result<()> {
  gio::spawn_blocking(move || std::fs::create_dir(path))
    .await
    .unwrap_or_else(|_| Err(io::Error::other("the folder was not created")))
}

#[cfg(test)]
mod tests {
  use super::*;
  use gtk::glib;
  use std::fs;
  use std::os::unix::fs::{PermissionsExt, symlink};

  #[test]
  fn each_target_is_told_apart() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name);
    fs::write(path("file"), "").unwrap();
    symlink("missing", path("broken")).unwrap();
    assert_eq!(look_at(folder.path()), Target::Folder);
    assert_eq!(look_at(&path("file")), Target::File);
    assert_eq!(look_at(&path("new")), Target::Free);
    assert_eq!(look_at(&path("missing/new")), Target::NoFolder);
    assert_ne!(look_at(&path("broken")), Target::Free);
    fs::set_permissions(path("file"), fs::Permissions::from_mode(0o444)).unwrap();
    // Root can write to every file.
    if fs::OpenOptions::new()
      .write(true)
      .open(path("file"))
      .is_err()
    {
      assert_eq!(look_at(&path("file")), Target::ReadOnly);
    }
  }

  #[test]
  fn saving_many_files_replaces_none() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a.txt"), "").unwrap();
    let names = ["a.txt", "b.txt", "b.txt"].map(OsString::from).to_vec();
    let paths = glib::MainContext::new()
      .block_on(free_paths(folder.path().into(), names))
      .unwrap();
    let names: Vec<_> = paths
      .iter()
      .filter_map(|path| path.file_name()?.to_str())
      .collect();
    assert_eq!(names, ["a (1).txt", "b.txt", "b (1).txt"]);
  }
}
