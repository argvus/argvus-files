//! The trash, through GIO.
//!
//! Sending files needs only GIO; seeing what is there needs GVfs. A file that
//! cannot go to the trash is reported and never deleted in its place.

use crate::item::{Item, Trashed};
use argvus_files_core::entry::Entry;
use argvus_files_core::operation::{Cancel, Done, Progress, Reason, Report, Watcher};
use gio::glib;
use gio::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

const ADDRESS: &str = "trash:///";
const ATTRIBUTES: &str = "standard::name,standard::target-uri,trash::orig-path";

/// What the trash holds.
///
/// # Errors
///
/// Fails when nothing serves the trash.
pub fn list() -> Result<Vec<Item>, glib::Error> {
  let root = gio::File::for_uri(ADDRESS);
  let files = root.enumerate_children(
    ATTRIBUTES,
    gio::FileQueryInfoFlags::NOFOLLOW_SYMLINKS,
    gio::Cancellable::NONE,
  )?;
  let mut items = Vec::new();
  for info in files {
    let info = info?;
    let Some(item) = describe(&root, &info) else {
      log::info!(
        "a file of the trash was left out: {}",
        info.name().display()
      );
      continue;
    };
    items.push(item);
  }
  Ok(items)
}

fn describe(root: &gio::File, info: &gio::FileInfo) -> Option<Item> {
  let stored = gio::File::for_uri(&info.attribute_string("standard::target-uri")?).path()?;
  let original = PathBuf::from(info.attribute_byte_string("trash::orig-path")?.as_str());
  let mut entry = Entry::read_any(stored).ok()?;
  if let Some(name) = original.file_name() {
    entry.rename(name.to_string_lossy().into_owned());
  }
  let mut item = Item::describe(entry);
  item.trashed = Some(Trashed {
    uri: root.child(info.name()).uri().into(),
    original,
  });
  Some(item)
}

/// Whether there is something in the trash.
pub fn has_items() -> bool {
  gio::File::for_uri(ADDRESS)
    .query_info(
      gio::FILE_ATTRIBUTE_TRASH_ITEM_COUNT,
      gio::FileQueryInfoFlags::NONE,
      gio::Cancellable::NONE,
    )
    .is_ok_and(|info| info.attribute_uint32(gio::FILE_ATTRIBUTE_TRASH_ITEM_COUNT) > 0)
}

pub fn send(paths: &[PathBuf], cancel: &Cancel, watcher: &mut dyn Watcher) -> Report {
  each(paths, cancel, watcher, |path| {
    gio::File::for_path(path)
      .trash(gio::Cancellable::NONE)
      .map_err(reason)?;
    Ok((path.clone(), path.clone()))
  })
}

/// Puts files back where they were, making the folders that are missing.
pub fn restore(items: &[Trashed], cancel: &Cancel, watcher: &mut dyn Watcher) -> Report {
  each(items, cancel, watcher, |item| {
    if item.original.symlink_metadata().is_ok() {
      return Err(Reason::Exists);
    }
    if let Some(folder) = item.original.parent() {
      fs::create_dir_all(folder)?;
    }
    gio::File::for_uri(&item.uri)
      .move_(
        &gio::File::for_path(&item.original),
        gio::FileCopyFlags::NOFOLLOW_SYMLINKS | gio::FileCopyFlags::ALL_METADATA,
        gio::Cancellable::NONE,
        None,
      )
      .map_err(reason)?;
    Ok((item.original.clone(), item.original.clone()))
  })
}

/// Deletes files of the trash for good.
pub fn discard(items: &[Trashed], cancel: &Cancel, watcher: &mut dyn Watcher) -> Report {
  each(items, cancel, watcher, |item| {
    gio::File::for_uri(&item.uri)
      .delete(gio::Cancellable::NONE)
      .map_err(reason)?;
    Ok((item.original.clone(), item.original.clone()))
  })
}

/// The files that were last sent to the trash from `originals`.
pub fn find(originals: &[PathBuf]) -> Vec<Trashed> {
  let root = gio::File::for_uri(ADDRESS);
  let Ok(files) = root.enumerate_children(
    "standard::name,trash::orig-path,trash::deletion-date",
    gio::FileQueryInfoFlags::NOFOLLOW_SYMLINKS,
    gio::Cancellable::NONE,
  ) else {
    return Vec::new();
  };
  let mut found: Vec<(String, Trashed)> = files
    .filter_map(Result::ok)
    .filter_map(|info| {
      let original = PathBuf::from(info.attribute_byte_string("trash::orig-path")?.as_str());
      let date = info
        .attribute_as_string("trash::deletion-date")
        .unwrap_or_default();
      let uri = root.child(info.name()).uri().into();
      Some((date.into(), Trashed { uri, original }))
    })
    .collect();
  // ISO dates: the last one is the newest.
  found.sort_by(|(left, _), (right, _)| right.cmp(left));
  originals
    .iter()
    .filter_map(|path| {
      let (_, trashed) = found.iter().find(|(_, item)| item.original == *path)?;
      Some(trashed.clone())
    })
    .collect()
}

fn reason(error: glib::Error) -> Reason {
  match error.kind::<gio::IOErrorEnum>() {
    Some(gio::IOErrorEnum::NotSupported) => Reason::NoTrash,
    Some(gio::IOErrorEnum::PermissionDenied) => Reason::NoPermission,
    Some(gio::IOErrorEnum::NotFound) => Reason::Missing,
    Some(gio::IOErrorEnum::Exists) => Reason::Exists,
    Some(gio::IOErrorEnum::NoSpace) => Reason::NoSpace,
    Some(gio::IOErrorEnum::ReadOnly) => Reason::ReadOnly,
    _ => Reason::Other(error.message().to_owned()),
  }
}

/// Something with a name to show and to report.
trait Named {
  fn path(&self) -> &Path;
}

impl Named for PathBuf {
  fn path(&self) -> &Path {
    self
  }
}

impl Named for Trashed {
  fn path(&self) -> &Path {
    &self.original
  }
}

fn each<T: Named>(
  items: &[T],
  cancel: &Cancel,
  watcher: &mut dyn Watcher,
  run: impl Fn(&T) -> Result<(PathBuf, PathBuf), Reason>,
) -> Report {
  let mut report = Report::default();
  let mut progress = Progress {
    total_files: items.len() as u64,
    ..Progress::default()
  };
  for item in items {
    if cancel.is_requested() {
      break;
    }
    progress.name = crate::bookmarks::name_of(item.path());
    watcher.progress(&progress);
    match run(item) {
      Ok((source, target)) => report.done.push(Done {
        source,
        target,
        has_replaced: false,
      }),
      Err(reason) => report.fail(item.path(), reason),
    }
    progress.files += 1;
  }
  report.is_cancelled = cancel.is_requested();
  report
}
