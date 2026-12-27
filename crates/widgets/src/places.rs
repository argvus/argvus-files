//! The side list: recent files, usual folders, bookmarks and devices.

use argvus_files_core::texts::Texts;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Bookmarks shared by the GTK applications, one address per line with an
/// optional name.
const BOOKMARKS: &str = "gtk-3.0/bookmarks";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
  Recent,
  Folder(PathBuf),
}

struct Row {
  icon: gio::Icon,
  name: String,
  place: Place,
}

pub struct Places {
  root: gtk::ScrolledWindow,
  list: gtk::ListBox,
  rows: Rc<RefCell<Vec<Row>>>,
  monitor: gio::VolumeMonitor,
  handlers: RefCell<Vec<glib::SignalHandlerId>>,
}

impl Places {
  pub fn new(texts: &Texts, has_recent: bool, on_open: impl Fn(Place) + 'static) -> Self {
    let list = gtk::ListBox::builder()
      .selection_mode(gtk::SelectionMode::Single)
      .css_classes(["files-places"])
      .build();
    list.update_property(&[gtk::accessible::Property::Label(&texts.tr("view.places"))]);
    let root = gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .width_request(210)
      .child(&list)
      .build();
    let rows = Rc::<RefCell<Vec<Row>>>::default();
    let opened = Rc::clone(&rows);
    list.connect_row_activated(move |_, row| {
      let place = usize::try_from(row.index())
        .ok()
        .and_then(|index| opened.borrow().get(index).map(|row| row.place.clone()));
      if let Some(place) = place {
        on_open(place);
      }
    });
    let monitor = gio::VolumeMonitor::get();
    let places = Self {
      root,
      list,
      rows,
      monitor,
      handlers: RefCell::default(),
    };
    let names = Rc::new(Names::load(texts, has_recent));
    fill(&places.list, &places.rows, &names, &places.monitor);
    // Devices come and go while the window is open.
    let refresh = {
      let (list, rows) = (places.list.downgrade(), Rc::clone(&places.rows));
      move |monitor: &gio::VolumeMonitor, _: &gio::Mount| {
        if let Some(list) = list.upgrade() {
          fill(&list, &rows, &names, monitor);
        }
      }
    };
    let added = places.monitor.connect_mount_added(refresh.clone());
    let removed = places.monitor.connect_mount_removed(refresh);
    places.handlers.borrow_mut().extend([added, removed]);
    places
  }

  pub fn widget(&self) -> &gtk::ScrolledWindow {
    &self.root
  }

  /// Marks the open place, when it is one of the list.
  pub fn mark(&self, place: &Place) {
    let index = self
      .rows
      .borrow()
      .iter()
      .position(|row| row.place == *place)
      .and_then(|index| i32::try_from(index).ok());
    let row = index.and_then(|index| self.list.row_at_index(index));
    self.list.select_row(row.as_ref());
  }

  pub fn grab_focus(&self) {
    let row = self
      .list
      .selected_row()
      .or_else(|| self.list.row_at_index(0));
    if let Some(row) = row {
      row.grab_focus();
    }
  }
}

impl Drop for Places {
  fn drop(&mut self) {
    // The monitor lives as long as the process; the list does not.
    for handler in self.handlers.take() {
      self.monitor.disconnect(handler);
    }
  }
}

/// Translated names, kept to fill the list again.
struct Names {
  recent: Option<String>,
  home: String,
  system: String,
}

impl Names {
  fn load(texts: &Texts, has_recent: bool) -> Self {
    Self {
      recent: has_recent.then(|| texts.tr("place.recent")),
      home: texts.tr("place.home"),
      system: texts.tr("place.system"),
    }
  }
}

fn fill(
  list: &gtk::ListBox,
  rows: &Rc<RefCell<Vec<Row>>>,
  names: &Names,
  monitor: &gio::VolumeMonitor,
) {
  let selected = list
    .selected_row()
    .and_then(|row| usize::try_from(row.index()).ok())
    .and_then(|index| rows.borrow().get(index).map(|row| row.place.clone()));
  let found = collect(names, monitor);
  list.remove_all();
  for row in &found {
    let content = crate::controls::line(10);
    let icon = gtk::Image::from_gicon(&row.icon);
    icon.add_css_class("row-icon");
    content.append(&icon);
    content.append(
      &gtk::Label::builder()
        .label(&row.name)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .tooltip_text(&row.name)
        .build(),
    );
    list.append(&content);
  }
  let marked = found
    .iter()
    .position(|row| Some(&row.place) == selected.as_ref())
    .and_then(|index| i32::try_from(index).ok())
    .and_then(|index| list.row_at_index(index));
  rows.replace(found);
  list.select_row(marked.as_ref());
}

fn collect(names: &Names, monitor: &gio::VolumeMonitor) -> Vec<Row> {
  use glib::UserDirectory::{Desktop, Documents, Downloads, Music, Pictures, Videos};
  let themed = |name: &str| gio::ThemedIcon::new(name).upcast::<gio::Icon>();
  let mut rows = Vec::new();
  let mut add = |icon: gio::Icon, name: String, place: Place| {
    // A bookmark may repeat a usual folder, and XDG folders may be the home.
    if !rows.iter().any(|row: &Row| row.place == place) {
      rows.push(Row { icon, name, place });
    }
  };
  if let Some(recent) = &names.recent {
    let icon = themed("document-open-recent-symbolic");
    add(icon, recent.clone(), Place::Recent);
  }
  add(
    themed("user-home-symbolic"),
    names.home.clone(),
    Place::Folder(glib::home_dir()),
  );
  for (directory, icon) in [
    (Desktop, "user-desktop-symbolic"),
    (Documents, "folder-documents-symbolic"),
    (Downloads, "folder-download-symbolic"),
    (Pictures, "folder-pictures-symbolic"),
    (Music, "folder-music-symbolic"),
    (Videos, "folder-videos-symbolic"),
  ] {
    if let Some(path) = glib::user_special_dir(directory).filter(|path| path.is_dir()) {
      add(themed(icon), name_of(&path), Place::Folder(path));
    }
  }
  let bookmarks = fs::read_to_string(glib::user_config_dir().join(BOOKMARKS)).unwrap_or_default();
  for (path, name) in parse_bookmarks(&bookmarks) {
    add(themed("folder-symbolic"), name, Place::Folder(path));
  }
  add(
    themed("drive-harddisk-symbolic"),
    names.system.clone(),
    Place::Folder("/".into()),
  );
  for mount in monitor.mounts() {
    if mount.is_shadowed() {
      continue;
    }
    if let Some(path) = mount.default_location().path() {
      add(
        mount.symbolic_icon(),
        mount.name().into(),
        Place::Folder(path),
      );
    }
  }
  rows
}

fn name_of(path: &Path) -> String {
  path
    .file_name()
    .unwrap_or(path.as_os_str())
    .to_string_lossy()
    .into_owned()
}

/// Folders of this computer in a bookmark file. They are not looked at, since
/// one on a network drive that does not answer would stop the window.
fn parse_bookmarks(text: &str) -> Vec<(PathBuf, String)> {
  text
    .lines()
    .filter_map(|line| {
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
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bookmarks_keep_their_names_and_remote_ones_are_left_out() {
    let text = "file:///work/a%20b\nfile:///work/c My project\nsftp://host/x\n\n";
    assert_eq!(
      parse_bookmarks(text),
      [
        (PathBuf::from("/work/a b"), "a b".to_owned()),
        (PathBuf::from("/work/c"), "My project".to_owned()),
      ]
    );
  }
}
