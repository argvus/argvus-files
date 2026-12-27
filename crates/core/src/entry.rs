//! What a folder holds, and the order it is shown in.

use rustix::fs::Access;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Whether a file stands for another one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Link {
  #[default]
  None,
  Working,
  /// Its target does not exist or cannot be reached.
  Broken,
}

/// One file or folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
  pub path: PathBuf,
  /// The name as the user reads it; bytes that are not UTF-8 are replaced.
  /// The file is always reached through `path`.
  pub label: String,
  /// Whether it is a folder, or a link to one.
  pub is_folder: bool,
  pub is_hidden: bool,
  /// A folder whose content the user cannot see.
  pub is_locked: bool,
  pub size: u64,
  pub modified: Option<SystemTime>,
  pub link: Link,
  /// What kind of file it is, in the language of the user. Whoever knows the
  /// media types fills it.
  pub kind: String,
  /// `label` in the form names are compared.
  key: Vec<NamePart>,
}

impl Entry {
  /// Reads the file at `path`. A broken link has no target to describe, so it
  /// is an error, like a file that disappeared.
  pub fn read(path: PathBuf) -> io::Result<Self> {
    let metadata = fs::metadata(&path)?;
    let is_link = fs::symlink_metadata(&path).is_ok_and(|own| own.is_symlink());
    let link = if is_link { Link::Working } else { Link::None };
    Ok(Self::new(path, &metadata, link))
  }

  /// Like [`Entry::read`], but a broken link is described as it is, so that it
  /// can be seen and removed.
  pub fn read_any(path: PathBuf) -> io::Result<Self> {
    match Self::read(path.clone()) {
      Ok(entry) => Ok(entry),
      Err(error) => {
        let metadata = fs::symlink_metadata(&path).map_err(|_| error)?;
        let link = if metadata.is_symlink() {
          Link::Broken
        } else {
          Link::None
        };
        Ok(Self::new(path, &metadata, link))
      }
    }
  }

  fn new(path: PathBuf, metadata: &fs::Metadata, link: Link) -> Self {
    let name = path
      .file_name()
      .map_or_else(|| path.clone().into_os_string(), OsString::from);
    let label = name.to_string_lossy().into_owned();
    Self {
      key: name_key(&label),
      is_hidden: label.starts_with('.'),
      is_locked: metadata.is_dir()
        && rustix::fs::access(&path, Access::READ_OK | Access::EXEC_OK).is_err(),
      is_folder: metadata.is_dir(),
      size: metadata.len(),
      modified: metadata.modified().ok(),
      link,
      kind: String::new(),
      label,
      path,
    }
  }

  /// Shows another name, such as the one a file had before the trash.
  pub fn rename(&mut self, label: String) {
    self.key = name_key(&label);
    self.label = label;
  }
}

/// Everything in `folder` that can be opened, in no particular order.
///
/// # Errors
///
/// Fails when the folder itself cannot be read. A file that cannot be
/// described is left out.
pub fn read_folder(folder: &Path) -> io::Result<Vec<Entry>> {
  Ok(
    fs::read_dir(folder)?
      .filter_map(Result::ok)
      .filter_map(|item| Entry::read(item.path()).ok())
      .collect(),
  )
}

/// Everything in `folder`, broken links included, in no particular order.
///
/// # Errors
///
/// Fails when the folder itself cannot be read.
pub fn read_whole_folder(folder: &Path) -> io::Result<Vec<Entry>> {
  Ok(
    fs::read_dir(folder)?
      .filter_map(Result::ok)
      .filter_map(|item| Entry::read_any(item.path()).ok())
      .collect(),
  )
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortBy {
  #[default]
  Name,
  Size,
  Kind,
  Modified,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sort {
  pub by: SortBy,
  pub is_descending: bool,
}

impl Sort {
  /// Folders come first in both directions; equal files follow their names.
  pub fn compare(self, left: &Entry, right: &Entry) -> Ordering {
    right
      .is_folder
      .cmp(&left.is_folder)
      .then(self.compare_mixed(left, right))
  }

  /// Like [`Sort::compare`], with folders among the files.
  pub fn compare_mixed(self, left: &Entry, right: &Entry) -> Ordering {
    let by_name = || left.key.cmp(&right.key).then(left.path.cmp(&right.path));
    let ordering = match self.by {
      SortBy::Name => by_name(),
      SortBy::Size => left.size.cmp(&right.size).then_with(by_name),
      SortBy::Kind => left.kind.cmp(&right.kind).then_with(by_name),
      SortBy::Modified => left.modified.cmp(&right.modified).then_with(by_name),
    };
    if self.is_descending {
      ordering.reverse()
    } else {
      ordering
    }
  }
}

/// Part of a name: digits are compared by value, so `page 9` is before
/// `page 10`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum NamePart {
  /// Digits without leading zeros: a longer number is a larger one.
  Number(usize, String),
  Text(String),
}

fn name_key(name: &str) -> Vec<NamePart> {
  let mut parts = Vec::new();
  let mut rest = name;
  while let Some(first) = rest.chars().next() {
    let is_number = first.is_ascii_digit();
    let end = rest
      .find(|character: char| character.is_ascii_digit() != is_number)
      .unwrap_or(rest.len());
    let (part, remaining) = rest.split_at(end);
    parts.push(if is_number {
      let digits = part.trim_start_matches('0');
      NamePart::Number(digits.len(), digits.to_owned())
    } else {
      NamePart::Text(without_accents(part))
    });
    rest = remaining;
  }
  parts
}

/// Lower case letters without accents, so `Álbum` is near `album`.
pub fn without_accents(text: &str) -> String {
  text
    .to_lowercase()
    .nfd()
    .filter(|character| !is_combining_mark(*character))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::ffi::OsStrExt;
  use std::os::unix::fs::symlink;

  fn labels(folder: &Path, sort: Sort) -> Vec<String> {
    let mut entries = read_folder(folder).unwrap();
    entries.sort_by(|left, right| sort.compare(left, right));
    entries.into_iter().map(|entry| entry.label).collect()
  }

  #[test]
  fn folders_come_first_and_numbers_follow_their_value() {
    let folder = tempfile::tempdir().unwrap();
    for name in ["page 10.txt", "Page 9.txt", "a.txt"] {
      fs::write(folder.path().join(name), name).unwrap();
    }
    fs::create_dir(folder.path().join("zoo")).unwrap();
    assert_eq!(
      labels(folder.path(), Sort::default()),
      ["zoo", "a.txt", "Page 9.txt", "page 10.txt"]
    );
    let by_size = Sort {
      by: SortBy::Size,
      is_descending: true,
    };
    assert_eq!(
      labels(folder.path(), by_size),
      ["zoo", "page 10.txt", "Page 9.txt", "a.txt"]
    );
  }

  #[test]
  fn accents_and_case_do_not_move_a_name() {
    let folder = tempfile::tempdir().unwrap();
    for name in ["zebra", "Álbum", "banana", "album"] {
      fs::write(folder.path().join(name), "").unwrap();
    }
    assert_eq!(
      labels(folder.path(), Sort::default()),
      ["album", "Álbum", "banana", "zebra"]
    );
  }

  #[test]
  fn links_to_folders_are_folders_and_broken_links_are_left_out() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("real")).unwrap();
    symlink("real", folder.path().join("link")).unwrap();
    symlink("missing", folder.path().join("broken")).unwrap();
    let entries = read_folder(folder.path()).unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.is_folder));
    let whole = read_whole_folder(folder.path()).unwrap();
    let link_of = |name: &str| whole.iter().find(|entry| entry.label == name).unwrap().link;
    assert_eq!(link_of("real"), Link::None);
    assert_eq!(link_of("link"), Link::Working);
    assert_eq!(link_of("broken"), Link::Broken);
  }

  #[test]
  fn folders_may_be_among_the_files() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a"), "").unwrap();
    fs::create_dir(folder.path().join("b")).unwrap();
    let mut entries = read_folder(folder.path()).unwrap();
    entries.sort_by(|left, right| Sort::default().compare_mixed(left, right));
    assert_eq!(entries[0].label, "a");
  }

  #[test]
  fn a_name_that_is_not_utf8_keeps_its_bytes() {
    let folder = tempfile::tempdir().unwrap();
    let name = std::ffi::OsStr::from_bytes(b"caf\xe9.txt");
    fs::write(folder.path().join(name), "").unwrap();
    let entries = read_folder(folder.path()).unwrap();
    assert_eq!(entries[0].path.file_name(), Some(name));
    assert_eq!(entries[0].label, "caf\u{fffd}.txt");
  }

  #[test]
  fn a_missing_folder_is_an_error() {
    assert!(read_folder(Path::new("/nonexistent/folder")).is_err());
  }
}
