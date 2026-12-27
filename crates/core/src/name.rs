//! Names of new files and folders, and paths the user writes.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

/// Longest name the usual Linux file systems store, in bytes.
const LONGEST_NAME: usize = 255;

/// Whether `name` can be one file inside a folder.
pub fn is_valid(name: &OsStr) -> bool {
  let bytes = name.as_bytes();
  !bytes.is_empty()
    && bytes.len() <= LONGEST_NAME
    && bytes != b"."
    && bytes != b".."
    && !bytes.contains(&b'/')
    && !bytes.contains(&0)
}

/// The name of a path an application suggests, so that it never leaves the
/// folder the user chose.
pub fn file_name_only(suggested: &OsStr) -> Option<OsString> {
  Path::new(suggested)
    .file_name()
    .filter(|name| is_valid(name))
    .map(OsStr::to_owned)
}

/// The first of `name`, `name (1)`, `name (2)`… that is not taken.
pub fn unique(name: &OsStr, is_taken: impl Fn(&OsStr) -> bool) -> OsString {
  if !is_taken(name) {
    return name.to_owned();
  }
  let path = Path::new(name);
  let stem = path.file_stem().unwrap_or(name);
  (1_u64..)
    .map(|number| {
      let mut candidate = stem.to_owned();
      candidate.push(format!(" ({number})"));
      if let Some(extension) = path.extension() {
        candidate.push(".");
        candidate.push(extension);
      }
      candidate
    })
    .find(|candidate| !is_taken(candidate))
    .unwrap_or_else(|| name.to_owned())
}

/// Turns what the user wrote into an absolute path: `~` is the home folder,
/// and a relative path starts at `folder`. `.` and `..` are resolved as text.
pub fn resolve(text: &str, folder: &Path, home: &Path) -> PathBuf {
  let written = match text.strip_prefix('~') {
    Some("") => home.to_path_buf(),
    Some(rest) if rest.starts_with('/') => home.join(rest.trim_start_matches('/')),
    _ => folder.join(text),
  };
  let mut path = PathBuf::new();
  for component in written.components() {
    match component {
      Component::ParentDir => {
        path.pop();
      }
      Component::CurDir => {}
      other => path.push(other),
    }
  }
  path
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn names_that_leave_the_folder_are_refused() {
    for name in ["", ".", "..", "a/b", "/etc/passwd", "a\0b"] {
      assert!(!is_valid(OsStr::new(name)), "{name:?}");
    }
    assert!(!is_valid(OsStr::new(&"é".repeat(128))));
    for name in ["a", ".hidden", "a b.txt", "...", "line\nbreak"] {
      assert!(is_valid(OsStr::new(name)), "{name:?}");
    }
  }

  #[test]
  fn a_suggested_path_is_cut_to_its_name() {
    let only = |text: &str| file_name_only(OsStr::new(text));
    assert_eq!(only("../../.bashrc"), Some(".bashrc".into()));
    assert_eq!(only("report.pdf"), Some("report.pdf".into()));
    assert_eq!(only(".."), None);
    assert_eq!(only(""), None);
  }

  #[test]
  fn a_taken_name_gets_a_number_before_its_extension() {
    let taken = ["a.txt", "a (1).txt", "folder"];
    let next = |name: &str| {
      unique(OsStr::new(name), |name| {
        taken.iter().any(|item| *item == name)
      })
    };
    assert_eq!(next("a.txt"), "a (2).txt");
    assert_eq!(next("folder"), "folder (1)");
    assert_eq!(next("b.txt"), "b.txt");
  }

  #[test]
  fn written_paths_start_at_the_folder_or_at_home() {
    let resolve = |text| resolve(text, Path::new("/work/here"), Path::new("/home/user"));
    assert_eq!(resolve("a.txt"), Path::new("/work/here/a.txt"));
    assert_eq!(resolve("../b"), Path::new("/work/b"));
    assert_eq!(resolve("~"), Path::new("/home/user"));
    assert_eq!(resolve("~/x"), Path::new("/home/user/x"));
    assert_eq!(resolve("~backup"), Path::new("/work/here/~backup"));
    assert_eq!(resolve("/etc/../tmp/"), Path::new("/tmp"));
    assert_eq!(resolve("/../.."), Path::new("/"));
  }
}
