//! Favorite folders, in the file every GTK application shares
//! (`gtk-3.0/bookmarks`): one address per line, with an optional name.

use gio::glib;
use gio::prelude::*;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FILE: &str = "gtk-3.0/bookmarks";

pub fn file_path() -> PathBuf {
  glib::user_config_dir().join(FILE)
}

/// Folders of this computer and their names. They are not looked at, since one
/// on a network drive that does not answer would stop the window.
pub fn load() -> Vec<(PathBuf, String)> {
  parse(&fs::read_to_string(file_path()).unwrap_or_default())
}

/// Adds a folder at the end, once.
pub fn add(folder: &Path) -> io::Result<()> {
  change(&file_path(), |text| with(text, folder))
}

pub fn remove(folder: &Path) -> io::Result<()> {
  change(&file_path(), |text| without(text, folder))
}

fn change(path: &Path, edit: impl FnOnce(&str) -> String) -> io::Result<()> {
  // An unreadable file must not be taken as an empty one and lost.
  let text = match fs::read_to_string(path) {
    Ok(text) => text,
    Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
    Err(error) => return Err(error),
  };
  if let Some(folder) = path.parent() {
    fs::create_dir_all(folder)?;
  }
  let temporary = path.with_extension("argvus-new");
  fs::write(&temporary, edit(&text))?;
  // The file may be a link kept elsewhere: write where it points.
  fs::rename(
    temporary,
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf()),
  )
}

fn with(text: &str, folder: &Path) -> String {
  if text
    .lines()
    .any(|line| parse_line(line).is_some_and(|(path, _)| path == folder))
  {
    return text.to_owned();
  }
  let mut text = text.to_owned();
  if !text.is_empty() && !text.ends_with('\n') {
    text.push('\n');
  }
  text.push_str(&gio::File::for_path(folder).uri());
  text.push('\n');
  text
}

/// The other lines stay as they are, remote addresses included.
fn without(text: &str, folder: &Path) -> String {
  text
    .lines()
    .filter(|line| parse_line(line).is_none_or(|(path, _)| path != folder))
    .flat_map(|line| [line, "\n"])
    .collect()
}

fn parse(text: &str) -> Vec<(PathBuf, String)> {
  text.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<(PathBuf, String)> {
  let (address, name) = line.split_once(' ').unwrap_or((line, ""));
  let path = address
    .starts_with("file://")
    .then(|| gio::File::for_uri(address).path())??;
  let name = if name.trim().is_empty() {
    name_of(&path)
  } else {
    name.trim().to_owned()
  };
  Some((path, name))
}

pub fn name_of(path: &Path) -> String {
  path
    .file_name()
    .unwrap_or(path.as_os_str())
    .to_string_lossy()
    .into_owned()
}

#[cfg(test)]
mod tests {
  use super::*;

  const TEXT: &str = "file:///work/a%20b\nfile:///work/c My project\nsftp://host/x\n";

  #[test]
  fn bookmarks_keep_their_names_and_remote_ones_are_left_out() {
    assert_eq!(
      parse(TEXT),
      [
        (PathBuf::from("/work/a b"), "a b".to_owned()),
        (PathBuf::from("/work/c"), "My project".to_owned()),
      ]
    );
  }

  #[test]
  fn changes_keep_the_other_lines() {
    let folder = Path::new("/work/ü d");
    let added = with(TEXT, folder);
    assert_eq!(added, format!("{TEXT}file:///work/%C3%BC%20d\n"));
    assert_eq!(with(&added, folder), added);
    assert_eq!(without(&added, folder), TEXT);
    assert_eq!(with("file:///a", Path::new("/b")), "file:///a\nfile:///b\n");
  }

  #[test]
  fn a_linked_file_is_written_where_it_points() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().join("real");
    fs::write(&real, "").unwrap();
    let link = root.path().join("bookmarks");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    change(&link, |text| with(text, Path::new("/a"))).unwrap();
    assert!(link.symlink_metadata().unwrap().is_symlink());
    assert_eq!(fs::read_to_string(real).unwrap(), "file:///a\n");
  }
}
