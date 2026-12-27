//! Looks for names in a folder and everything below it.

use crate::entry::{Entry, without_accents};
use crate::operation::Cancel;
use std::fs;
use std::path::Path;

/// Files found at most: more than this is not a useful answer.
pub const LARGEST_RESULT: usize = 5000;

/// A name to look for; case and accents do not matter.
#[derive(Debug, Clone)]
pub struct Query(String);

impl Query {
  /// `None` when there is nothing to look for.
  pub fn new(text: &str) -> Option<Self> {
    let text = without_accents(text.trim());
    (!text.is_empty()).then_some(Self(text))
  }

  pub fn matches(&self, name: &str) -> bool {
    without_accents(name).contains(&self.0)
  }
}

/// Whether the search saw everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
  Complete,
  /// It stopped at [`LARGEST_RESULT`].
  Full,
  Cancelled,
}

/// Calls `found` for each match below `folder`. Links to folders are not
/// followed, so a cycle cannot trap the search, and folders that cannot be
/// read are left out.
pub fn search(
  folder: &Path,
  query: &Query,
  with_hidden: bool,
  cancel: &Cancel,
  mut found: impl FnMut(Entry),
) -> End {
  let mut waiting = vec![folder.to_path_buf()];
  let mut count = 0;
  while let Some(folder) = waiting.pop() {
    let Ok(items) = fs::read_dir(&folder) else {
      continue;
    };
    for item in items.filter_map(Result::ok) {
      if cancel.is_requested() {
        return End::Cancelled;
      }
      let name = item.file_name();
      let name = name.to_string_lossy();
      if !with_hidden && name.starts_with('.') {
        continue;
      }
      if query.matches(&name)
        && let Ok(entry) = Entry::read_any(item.path())
      {
        found(entry);
        count += 1;
        if count >= LARGEST_RESULT {
          return End::Full;
        }
      }
      if item.file_type().is_ok_and(|kind| kind.is_dir()) {
        waiting.push(item.path());
      }
    }
  }
  End::Complete
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::symlink;

  fn names(folder: &Path, text: &str, with_hidden: bool) -> Vec<String> {
    let mut names = Vec::new();
    let query = Query::new(text).unwrap();
    let end = search(folder, &query, with_hidden, &Cancel::default(), |entry| {
      names.push(entry.label);
    });
    assert_eq!(end, End::Complete);
    names.sort();
    names
  }

  #[test]
  fn names_are_found_below_without_following_links() {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(folder.path().join("a/b/.secret")).unwrap();
    fs::write(folder.path().join("a/Relatório.txt"), "").unwrap();
    fs::write(folder.path().join("a/b/relatorio 2.txt"), "").unwrap();
    fs::write(folder.path().join("a/b/.secret/relatorio 3.txt"), "").unwrap();
    // A cycle.
    symlink(folder.path(), folder.path().join("a/b/loop")).unwrap();
    assert_eq!(
      names(folder.path(), "RELATÓRIO", false),
      ["Relatório.txt", "relatorio 2.txt"]
    );
    assert_eq!(names(folder.path(), "relatorio", true).len(), 3);
  }

  #[test]
  fn a_cancelled_search_stops() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a"), "").unwrap();
    let cancel = Cancel::default();
    cancel.request();
    let query = Query::new("a").unwrap();
    let end = search(folder.path(), &query, true, &cancel, |_| {
      panic!("nothing is found after the end")
    });
    assert_eq!(end, End::Cancelled);
    assert!(Query::new("  ").is_none());
  }
}
