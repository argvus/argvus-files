//! The side list: recent files, usual folders, favorites and devices.

use crate::controls::{icon_button, line};
use argvus_files_core::texts::Texts;
use argvus_files_platform::bookmarks::{self, name_of};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
  Recent,
  Trash,
  Folder(PathBuf),
}

/// What the user does in the list.
pub enum PlaceEvent {
  Open(Place),
  /// A device that is not in use yet.
  Mount(gio::Volume),
  /// The button that lets a device go.
  Eject(gio::Mount),
  /// A right click on a place, at a point of the list.
  Menu {
    place: Place,
    is_favorite: bool,
    at: (f64, f64),
  },
  /// Files dropped on a place.
  Dropped {
    place: Place,
    files: Vec<PathBuf>,
    actions: gdk::DragAction,
  },
}

#[derive(Clone)]
enum Target {
  Place(Place),
  Volume(gio::Volume),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
  Usual,
  Favorites,
  Devices,
}

struct Row {
  section: Section,
  icon: gio::Icon,
  name: String,
  target: Target,
  /// Set for a device that can be let go.
  mount: Option<gio::Mount>,
}

impl Row {
  fn place(&self) -> Option<&Place> {
    match &self.target {
      Target::Place(place) => Some(place),
      Target::Volume(_) => None,
    }
  }
}

/// Translated names, kept to fill the list again.
struct Names {
  recent: Option<String>,
  /// Only the file manager shows the trash.
  trash: Option<String>,
  home: String,
  system: String,
  favorites: String,
  devices: String,
  eject: String,
}

struct Inner {
  list: gtk::ListBox,
  rows: RefCell<Vec<Row>>,
  names: Names,
  /// The file manager also mounts devices, lets them go and takes files.
  is_manager: bool,
  monitor: gio::VolumeMonitor,
  on_event: Box<dyn Fn(PlaceEvent)>,
}

pub struct Places {
  root: gtk::ScrolledWindow,
  inner: Rc<Inner>,
  handlers: Vec<glib::SignalHandlerId>,
  /// Kept so that favorites added by other applications appear.
  _favorites: Option<gio::FileMonitor>,
}

impl Places {
  pub fn new(
    texts: &Texts,
    has_recent: bool,
    is_manager: bool,
    on_event: impl Fn(PlaceEvent) + 'static,
  ) -> Self {
    let list = gtk::ListBox::builder()
      .selection_mode(gtk::SelectionMode::Single)
      .css_classes(["files-places"])
      .build();
    list.update_property(&[gtk::accessible::Property::Label(&texts.tr("view.places"))]);
    let root = gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .child(&list)
      .build();
    if !is_manager {
      root.set_width_request(210);
    }
    let inner = Rc::new(Inner {
      list,
      rows: RefCell::default(),
      names: Names {
        recent: has_recent.then(|| texts.tr("place.recent")),
        trash: is_manager.then(|| texts.tr("place.trash")),
        home: texts.tr("place.home"),
        system: texts.tr("place.system"),
        favorites: texts.tr("place.favorites"),
        devices: texts.tr("place.devices"),
        eject: texts.tr("place.eject"),
      },
      is_manager,
      monitor: gio::VolumeMonitor::get(),
      on_event: Box::new(on_event),
    });
    inner.connect();
    inner.fill();
    let handlers = follow_devices(&inner);
    let favorites = follow_favorites(&inner);
    Self {
      root,
      inner,
      handlers,
      _favorites: favorites,
    }
  }

  pub fn widget(&self) -> &gtk::ScrolledWindow {
    &self.root
  }

  /// The list itself, which the points of [`PlaceEvent::Menu`] refer to.
  pub fn list(&self) -> &gtk::ListBox {
    &self.inner.list
  }

  /// Reads the favorites and the devices again.
  pub fn refresh(&self) {
    self.inner.fill();
  }

  /// Marks the open place, when it is one of the list.
  pub fn mark(&self, place: &Place) {
    self.inner.mark(Some(place));
  }

  pub fn grab_focus(&self) {
    let row = self
      .inner
      .list
      .selected_row()
      .or_else(|| self.inner.list.row_at_index(0));
    if let Some(row) = row {
      row.grab_focus();
    }
  }
}

impl Drop for Places {
  fn drop(&mut self) {
    // The monitor lives as long as the process; the list does not.
    for handler in self.handlers.drain(..) {
      self.inner.monitor.disconnect(handler);
    }
  }
}

/// Devices come and go while the window is open.
fn follow_devices(inner: &Rc<Inner>) -> Vec<glib::SignalHandlerId> {
  let monitor = &inner.monitor;
  let refresh = |this: &Weak<Inner>| {
    if let Some(inner) = this.upgrade() {
      inner.fill();
    }
  };
  let weak = || Rc::downgrade(inner);
  let mut handlers = Vec::new();
  let this = weak();
  handlers.push(monitor.connect_mount_added(move |_, _| refresh(&this)));
  let this = weak();
  handlers.push(monitor.connect_mount_removed(move |_, _| refresh(&this)));
  if inner.is_manager {
    let this = weak();
    handlers.push(monitor.connect_volume_added(move |_, _| refresh(&this)));
    let this = weak();
    handlers.push(monitor.connect_volume_removed(move |_, _| refresh(&this)));
  }
  handlers
}

fn follow_favorites(inner: &Rc<Inner>) -> Option<gio::FileMonitor> {
  let monitor = gio::File::for_path(bookmarks::file_path())
    .monitor_file(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
    .inspect_err(|error| log::info!("the favorites are not followed: {error}"))
    .ok()?;
  let this = Rc::downgrade(inner);
  monitor.connect_changed(move |_, _, _, _| {
    if let Some(inner) = this.upgrade() {
      inner.fill();
    }
  });
  Some(monitor)
}

impl Inner {
  fn report(&self, event: PlaceEvent) {
    (self.on_event)(event);
  }

  fn target_at(&self, row: &gtk::ListBoxRow) -> Option<(Target, Section)> {
    let index = usize::try_from(row.index()).ok()?;
    let rows = self.rows.borrow();
    let row = rows.get(index)?;
    Some((row.target.clone(), row.section))
  }

  fn connect(self: &Rc<Self>) {
    let this = Rc::downgrade(self);
    self.list.connect_row_activated(move |_, row| {
      let Some(inner) = this.upgrade() else { return };
      match inner.target_at(row) {
        Some((Target::Place(place), _)) => inner.report(PlaceEvent::Open(place)),
        Some((Target::Volume(volume), _)) => inner.report(PlaceEvent::Mount(volume)),
        None => {}
      }
    });
    let this = Rc::downgrade(self);
    self.list.set_header_func(move |row, before| {
      let Some(inner) = this.upgrade() else { return };
      let rows = inner.rows.borrow();
      let section = |row: &gtk::ListBoxRow| {
        usize::try_from(row.index())
          .ok()
          .and_then(|index| rows.get(index))
          .map(|row| row.section)
      };
      let own = section(row);
      let name = match own {
        _ if own == before.and_then(section) => None,
        Some(Section::Favorites) => Some(&inner.names.favorites),
        Some(Section::Devices) => Some(&inner.names.devices),
        _ => None,
      };
      let header = name.map(|name| {
        gtk::Label::builder()
          .label(name)
          .xalign(0.0)
          .css_classes(["detail", "files-section"])
          .build()
      });
      row.set_header(header.as_ref());
    });
    if self.is_manager {
      self.connect_menu();
      self.connect_drop();
    }
  }

  fn connect_menu(self: &Rc<Self>) {
    let click = gtk::GestureClick::builder()
      .button(gdk::BUTTON_SECONDARY)
      .build();
    let this = Rc::downgrade(self);
    click.connect_pressed(move |_, _, x, y| {
      let Some(inner) = this.upgrade() else { return };
      // Whole pixels are enough to find a row.
      #[expect(clippy::cast_possible_truncation)]
      let row = inner.list.row_at_y(y as i32);
      if let Some((Target::Place(place), section)) = row.and_then(|row| inner.target_at(&row)) {
        inner.report(PlaceEvent::Menu {
          place,
          is_favorite: section == Section::Favorites,
          at: (x, y),
        });
      }
    });
    self.list.add_controller(click);
  }

  fn connect_drop(self: &Rc<Self>) {
    let drop = gtk::DropTarget::new(
      gdk::FileList::static_type(),
      gdk::DragAction::COPY | gdk::DragAction::MOVE,
    );
    let this = Rc::downgrade(self);
    drop.connect_drop(move |drop, value, _, y| {
      let Some(inner) = this.upgrade() else {
        return false;
      };
      #[expect(clippy::cast_possible_truncation)]
      let row = inner.list.row_at_y(y as i32);
      let (Some((Target::Place(place), _)), Ok(files)) = (
        row.and_then(|row| inner.target_at(&row)),
        value.get::<gdk::FileList>(),
      ) else {
        return false;
      };
      let files = files.files().iter().filter_map(FileExt::path).collect();
      let actions = drop
        .current_drop()
        .map_or(gdk::DragAction::COPY, |drop| drop.actions());
      inner.report(PlaceEvent::Dropped {
        place,
        files,
        actions,
      });
      true
    });
    self.list.add_controller(drop);
  }

  fn mark(&self, place: Option<&Place>) {
    let index = place.and_then(|place| {
      self
        .rows
        .borrow()
        .iter()
        .position(|row| row.place() == Some(place))
        .and_then(|index| i32::try_from(index).ok())
    });
    let row = index.and_then(|index| self.list.row_at_index(index));
    self.list.select_row(row.as_ref());
  }

  fn fill(self: &Rc<Self>) {
    let marked = self.list.selected_row().and_then(|row| {
      let (target, _) = self.target_at(&row)?;
      match target {
        Target::Place(place) => Some(place),
        Target::Volume(_) => None,
      }
    });
    let found = collect(&self.names, &self.monitor, self.is_manager);
    self.rows.borrow_mut().clear();
    self.list.remove_all();
    for row in &found {
      self.list.append(&self.row_widget(row));
    }
    self.rows.replace(found);
    self.list.invalidate_headers();
    self.mark(marked.as_ref());
  }

  fn row_widget(self: &Rc<Self>, row: &Row) -> gtk::Box {
    let content = line(10);
    let icon = gtk::Image::from_gicon(&row.icon);
    icon.add_css_class("row-icon");
    content.append(&icon);
    content.append(
      &gtk::Label::builder()
        .label(&row.name)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .tooltip_text(&row.name)
        .build(),
    );
    if let (true, Some(mount)) = (self.is_manager, row.mount.clone()) {
      let this = Rc::downgrade(self);
      let eject = icon_button("media-eject-symbolic", &self.names.eject, move || {
        if let Some(inner) = this.upgrade() {
          inner.report(PlaceEvent::Eject(mount.clone()));
        }
      });
      eject.add_css_class("files-eject");
      content.append(&eject);
    }
    content
  }
}

fn collect(names: &Names, monitor: &gio::VolumeMonitor, is_manager: bool) -> Vec<Row> {
  use glib::UserDirectory::{Desktop, Documents, Downloads, Music, Pictures, Videos};
  let themed = |name: &str| gio::ThemedIcon::new(name).upcast::<gio::Icon>();
  let mut rows: Vec<Row> = Vec::new();
  let mut add = |section, icon: gio::Icon, name: String, place: Place, mount| {
    // A favorite may repeat a usual folder, and XDG folders may be the home.
    if !rows.iter().any(|row| row.place() == Some(&place)) {
      rows.push(Row {
        section,
        icon,
        name,
        target: Target::Place(place),
        mount,
      });
    }
  };
  if let Some(recent) = &names.recent {
    let icon = themed("document-open-recent-symbolic");
    add(Section::Usual, icon, recent.clone(), Place::Recent, None);
  }
  add(
    Section::Usual,
    themed("user-home-symbolic"),
    names.home.clone(),
    Place::Folder(glib::home_dir()),
    None,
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
      let name = name_of(&path);
      add(
        Section::Usual,
        themed(icon),
        name,
        Place::Folder(path),
        None,
      );
    }
  }
  if let Some(trash) = &names.trash {
    let icon = themed("user-trash-symbolic");
    add(Section::Usual, icon, trash.clone(), Place::Trash, None);
  }
  for (path, name) in bookmarks::load() {
    let icon = themed("folder-symbolic");
    add(Section::Favorites, icon, name, Place::Folder(path), None);
  }
  add(
    Section::Devices,
    themed("drive-harddisk-symbolic"),
    names.system.clone(),
    Place::Folder("/".into()),
    None,
  );
  for mount in monitor.mounts() {
    if mount.is_shadowed() {
      continue;
    }
    if let Some(path) = mount.default_location().path() {
      let can_go = mount.can_eject() || mount.can_unmount();
      add(
        Section::Devices,
        mount.symbolic_icon(),
        mount.name().into(),
        Place::Folder(path),
        can_go.then(|| mount.clone()),
      );
    }
  }
  if is_manager {
    for volume in monitor.volumes() {
      if volume.get_mount().is_none() && volume.can_mount() {
        rows.push(Row {
          section: Section::Devices,
          icon: volume.symbolic_icon(),
          name: volume.name().into(),
          target: Target::Volume(volume),
          mount: None,
        });
      }
    }
  }
  rows
}
