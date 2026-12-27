//! The facts about the chosen files, and their permissions.

use argvus_files_core::entry::Link;
use argvus_files_core::operation::{Cancel, Content, measure};
use argvus_files_core::texts::Texts;
use argvus_files_platform::item::Item;
use argvus_files_widgets::controls::{button, label, paragraph};
use gtk::prelude::*;
use gtk::{gio, glib};
use std::fs::{self, File, Permissions};
use std::io::{self, Read};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Rows and columns of the permissions, with their bits.
const CLASSES: [(&str, u32); 3] = [
  ("properties.owner_class", 6),
  ("properties.group_class", 3),
  ("properties.other_class", 0),
];
const RIGHTS: [(&str, u32); 3] = [
  ("properties.read", 0o4),
  ("properties.write", 0o2),
  ("properties.run", 0o1),
];

pub struct Properties {
  pub root: gtk::ScrolledWindow,
  /// Stops counting when the page closes.
  pub cancel: Cancel,
}

struct Table {
  grid: gtk::Grid,
  next: i32,
}

impl Table {
  fn add(&mut self, name: &str, value: &impl IsA<gtk::Widget>) {
    let name = label(name, &["detail"]);
    name.set_wrap(false);
    name.set_valign(gtk::Align::Start);
    self.grid.attach(&name, 0, self.next, 1, 1);
    self.grid.attach(value, 1, self.next, 1, 1);
    self.next += 1;
  }

  fn text(&mut self, name: &str, value: &str) -> gtk::Label {
    let value = paragraph(value, &[]);
    value.set_selectable(true);
    // The first text would take the keyboard and show itself chosen.
    value.set_focusable(false);
    value.set_hexpand(true);
    self.add(name, &value);
    value
  }
}

pub fn page(texts: &Rc<Texts>, items: &[Item], on_error: impl Fn() + 'static) -> Properties {
  let mut table = Table {
    grid: gtk::Grid::builder()
      .column_spacing(20)
      .row_spacing(10)
      .valign(gtk::Align::Start)
      .build(),
    next: 0,
  };
  let cancel = Cancel::default();
  let tr = |key: &str| texts.tr(key);
  if let [item] = items {
    describe(&mut table, texts, item);
  } else {
    let count = texts.tr_args("status.items", [("count", items.len().to_string())]);
    table.text(&tr("column.name"), &count);
  }
  let size = table.text(&tr("column.size"), "…");
  let paths: Vec<_> = items.iter().map(|item| item.entry.path.clone()).collect();
  count_size(size, texts, paths, items, &cancel);
  if let [item] = items {
    describe_dates(&mut table, texts, &item.entry.path);
    if item.entry.link != Link::Broken {
      add_permissions(&mut table, texts, &item.entry.path, on_error);
    }
    if !item.entry.is_folder && item.entry.link != Link::Broken {
      add_checksum(&mut table, texts, &item.entry.path);
    }
  }
  Properties {
    root: gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .child(&table.grid)
      .build(),
    cancel,
  }
}

fn describe(table: &mut Table, texts: &Texts, item: &Item) {
  let tr = |key: &str| texts.tr(key);
  table.text(&tr("column.name"), &item.entry.label);
  let path = item
    .trashed
    .as_ref()
    .map_or(&item.entry.path, |trashed| &trashed.original);
  if let Some(folder) = path.parent() {
    table.text(&tr("column.location"), &folder.display().to_string());
  }
  let kind = format!("{} ({})", item.entry.kind, item.content_type);
  table.text(&tr("column.kind"), &kind);
  if item.entry.link != Link::None {
    let mut target = fs::read_link(&item.entry.path)
      .map(|target| target.display().to_string())
      .unwrap_or_default();
    if item.entry.link == Link::Broken {
      target.push_str(&format!(" ({})", tr("properties.broken")));
    }
    table.text(&tr("properties.target"), &target);
  }
}

fn count_size(
  shown: gtk::Label,
  texts: &Rc<Texts>,
  paths: Vec<PathBuf>,
  items: &[Item],
  cancel: &Cancel,
) {
  let has_folders = items.iter().any(|item| item.entry.is_folder);
  let (texts, stop) = (Rc::clone(texts), cancel.clone());
  glib::spawn_future_local(async move {
    let content = gio::spawn_blocking(move || measure(&paths, &stop))
      .await
      .unwrap_or_default();
    shown.set_label(&size_text(&texts, content, has_folders));
  });
}

fn size_text(texts: &Texts, content: Content, has_folders: bool) -> String {
  let size = glib::format_size_full(content.bytes, glib::FormatSizeFlags::LONG_FORMAT);
  if !has_folders {
    return size.into();
  }
  let count = texts.tr_args("status.items", [("count", content.files.to_string())]);
  format!("{size}, {count}")
}

fn describe_dates(table: &mut Table, texts: &Texts, path: &Path) {
  let Ok(metadata) = fs::symlink_metadata(path) else {
    return;
  };
  for (key, time) in [
    ("column.modified", metadata.modified()),
    ("properties.accessed", metadata.accessed()),
    ("properties.created", metadata.created()),
  ] {
    let text = time
      .ok()
      .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
      .and_then(|time| i64::try_from(time.as_secs()).ok())
      .and_then(|seconds| glib::DateTime::from_unix_local(seconds).ok())
      .and_then(|time| time.format("%x %X").ok());
    if let Some(text) = text {
      table.text(&texts.tr(key), &text);
    }
  }
}

fn add_permissions(table: &mut Table, texts: &Texts, path: &Path, on_error: impl Fn() + 'static) {
  let Ok(metadata) = fs::metadata(path) else {
    return;
  };
  let names = gio::File::for_path(path)
    .query_info(
      "owner::user,owner::group",
      gio::FileQueryInfoFlags::NONE,
      gio::Cancellable::NONE,
    )
    .ok();
  let name = |attribute: &str, number: u32| {
    names
      .as_ref()
      .and_then(|info| info.attribute_string(attribute))
      .map_or_else(|| number.to_string(), String::from)
  };
  let owner = format!(
    "{} : {}",
    name("owner::user", metadata.uid()),
    name("owner::group", metadata.gid())
  );
  table.text(&texts.tr("properties.owner"), &owner);

  let grid = gtk::Grid::builder()
    .column_spacing(18)
    .row_spacing(4)
    .build();
  let on_error = Rc::new(on_error);
  let mode = metadata.mode();
  for (row, (class, shift)) in (0..).zip(CLASSES) {
    grid.attach(&label(&texts.tr(class), &[]), 0, row, 1, 1);
    for (place, (right, bit)) in (1..).zip(RIGHTS) {
      let bit = bit << shift;
      let check = gtk::CheckButton::with_label(&texts.tr(right));
      check.set_active(mode & bit != 0);
      let (path, on_error) = (path.to_path_buf(), Rc::clone(&on_error));
      let is_undoing = std::cell::Cell::new(false);
      check.connect_toggled(move |check| {
        if is_undoing.take() {
          return;
        }
        if let Err(error) = set_bit(&path, bit, check.is_active()) {
          log::info!("the permissions were not changed: {error}");
          is_undoing.set(true);
          check.set_active(!check.is_active());
          on_error();
        }
      });
      grid.attach(&check, place, row, 1, 1);
    }
  }
  table.add(&texts.tr("properties.permissions"), &grid);
}

/// Reads the mode again, since another program may have changed the others.
fn set_bit(path: &Path, bit: u32, is_set: bool) -> io::Result<()> {
  let mode = fs::metadata(path)?.mode() & 0o7777;
  let mode = if is_set { mode | bit } else { mode & !bit };
  fs::set_permissions(path, Permissions::from_mode(mode))
}

fn add_checksum(table: &mut Table, texts: &Rc<Texts>, path: &Path) {
  let place = argvus_files_widgets::controls::line(0);
  let (path, shown, texts_later) = (path.to_path_buf(), place.downgrade(), Rc::clone(texts));
  let start = button(&texts.tr("properties.calculate"), move || {
    let Some(place) = shown.upgrade() else { return };
    argvus_files_widgets::controls::remove_children(&place);
    let text = label("…", &[]);
    text.set_selectable(true);
    place.append(&text);
    let (path, failed) = (path.clone(), texts_later.tr("message.unreadable_file"));
    glib::spawn_future_local(async move {
      let sum = gio::spawn_blocking(move || checksum(&path)).await;
      text.set_label(sum.ok().and_then(Result::ok).as_deref().unwrap_or(&failed));
    });
  });
  place.append(&start);
  table.add("SHA-256", &place);
}

fn checksum(path: &Path) -> io::Result<String> {
  let mut sum = glib::Checksum::new(glib::ChecksumType::Sha256)
    .ok_or_else(|| io::Error::other("SHA-256 is not available"))?;
  let mut file = File::open(path)?;
  let mut buffer = vec![0; 1024 * 1024];
  loop {
    let read = file.read(&mut buffer)?;
    if read == 0 {
      break;
    }
    sum.update(&buffer[..read]);
  }
  sum
    .string()
    .ok_or_else(|| io::Error::other("the sum is empty"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn one_right_changes_and_the_others_stay() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a");
    fs::write(&path, "abc").unwrap();
    fs::set_permissions(&path, Permissions::from_mode(0o640)).unwrap();
    set_bit(&path, 0o100, true).unwrap();
    set_bit(&path, 0o040, false).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o700);
    assert_eq!(
      checksum(&path).unwrap(),
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
  }
}
