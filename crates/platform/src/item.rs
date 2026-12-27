//! A file together with its media type, which decides its icon and filter.

use argvus_files_core::entry::{Entry, Link, read_folder, read_whole_folder};
use argvus_files_core::filter::Filter;
use gio::glib;
use gio::prelude::*;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
  pub entry: Entry,
  pub content_type: glib::GString,
  /// Where it was, for a file in the trash.
  pub trashed: Option<Trashed>,
}

/// A file in the trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trashed {
  /// Its address in the trash, which the operations on it need.
  pub uri: String,
  pub original: PathBuf,
}

impl Item {
  /// Reads files; call it outside the thread of the window.
  pub fn describe(mut entry: Entry) -> Self {
    let content_type = content_type(&entry);
    entry.kind = gio::content_type_get_description(&content_type).into();
    Self {
      content_type,
      entry,
      trashed: None,
    }
  }

  /// Folders always pass: they are the way to other files.
  pub fn passes(&self, filter: &Filter) -> bool {
    self.entry.is_folder
      || filter.accepts(&self.entry.label, |mime| {
        // Handles `image/*` and types derived from others, such as text.
        gio::content_type_is_mime_type(&self.content_type, mime)
          || gio::content_type_from_mime_type(mime)
            .is_some_and(|wanted| gio::content_type_is_a(&self.content_type, &wanted))
      })
  }

  pub fn icon(&self) -> gio::Icon {
    if self.entry.is_folder {
      return gio::ThemedIcon::new("folder-symbolic").upcast();
    }
    if self.entry.link == Link::Broken || gio::content_type_is_unknown(&self.content_type) {
      return gio::ThemedIcon::new("text-x-generic-symbolic").upcast();
    }
    gio::content_type_get_symbolic_icon(&self.content_type)
  }
}

fn content_type(entry: &Entry) -> glib::GString {
  if entry.is_folder {
    return "inode/directory".into();
  }
  let (guess, _) = gio::content_type_guess(Some(&entry.path), None::<&[u8]>);
  if !gio::content_type_is_unknown(&guess) {
    return guess;
  }
  // A name without a known extension: GIO looks at the first bytes.
  gio::File::for_path(&entry.path)
    .query_info(
      gio::FILE_ATTRIBUTE_STANDARD_CONTENT_TYPE,
      gio::FileQueryInfoFlags::NONE,
      gio::Cancellable::NONE,
    )
    .ok()
    .and_then(|info| info.content_type())
    .unwrap_or(guess)
}

/// Reads a folder outside the thread of the window.
///
/// # Errors
///
/// Fails when the folder cannot be read.
pub async fn read_items(folder: &Path) -> io::Result<Vec<Item>> {
  read_with(folder, read_folder).await
}

/// Like [`read_items`], with the broken links too.
///
/// # Errors
///
/// Fails when the folder cannot be read.
pub async fn read_whole_items(folder: &Path) -> io::Result<Vec<Item>> {
  read_with(folder, read_whole_folder).await
}

async fn read_with(
  folder: &Path,
  read: fn(&Path) -> io::Result<Vec<Entry>>,
) -> io::Result<Vec<Item>> {
  let folder = folder.to_path_buf();
  gio::spawn_blocking(move || Ok(read(&folder)?.into_iter().map(Item::describe).collect()))
    .await
    .unwrap_or_else(|_| Err(io::Error::other("the folder reader stopped")))
}

/// Describes files of any folder, in the same order. Missing ones are left out.
pub async fn read_paths(paths: Vec<PathBuf>) -> Vec<Item> {
  gio::spawn_blocking(move || {
    paths
      .into_iter()
      .filter_map(|path| Entry::read(path).ok())
      .map(Item::describe)
      .collect()
  })
  .await
  .unwrap_or_default()
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_files_core::filter::Rule;
  use std::fs;

  #[test]
  fn filters_by_type_accept_families_and_files_without_extension() {
    let folder = tempfile::tempdir().unwrap();
    let item = |name: &str, content: &[u8]| {
      let path = folder.path().join(name);
      fs::write(&path, content).unwrap();
      Item::describe(Entry::read(path).unwrap())
    };
    let accepts = |mime: &str, item: &Item| {
      item.passes(&Filter {
        name: String::new(),
        rules: vec![Rule::Mime(mime.into())],
      })
    };
    let image = item("photo.png", b"");
    assert!(accepts("image/png", &image));
    assert!(accepts("image/*", &image));
    assert!(!accepts("text/plain", &image));
    assert!(accepts("text/plain", &item("README", b"plain words\n")));
    assert!(accepts("text/plain", &item("main.rs", b"fn main() {}\n")));
  }

  #[test]
  fn folders_pass_every_filter() {
    let folder = tempfile::tempdir().unwrap();
    let item = Item::describe(Entry::read(folder.path().into()).unwrap());
    assert!(item.passes(&Filter {
      name: String::new(),
      rules: vec![Rule::Glob("*.png".into())],
    }));
  }
}
