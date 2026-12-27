//! The files of a folder, as a table or as a grid of images.

use crate::controls::{column, line};
use crate::icons::Icons;
use crate::thumbnails::{Thumbnails, cell_name};
use argvus_files_core::entry::{Link, Sort, SortBy};
use argvus_files_core::preferences::ZOOM_LEVELS;
use argvus_files_core::settings::View;
use argvus_files_core::texts::Texts;
use argvus_files_platform::item::Item;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const LIST: &str = "list";
const GRID: &str = "grid";
const MESSAGE: &str = "message";
/// Sizes of the images, by zoom level.
const LIST_ICONS: [i32; ZOOM_LEVELS] = [16, 20, 24, 32, 48];
const GRID_ICONS: [i32; ZOOM_LEVELS] = [48, 64, 96, 128, 192];
const FIRST_ZOOM: usize = 2;
/// Classes that the program puts on cells and rows.
const CUT: &str = "files-cut";
const DROP: &str = "files-drop";

/// What the user does in the view.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
  /// Enter or a double click on this file.
  Activated(PathBuf),
  SelectionChanged,
  /// A click on the header of a column.
  Sorted(Sort),
  /// A right click at this point, on a file or on the empty space.
  Menu {
    path: Option<PathBuf>,
    at: (f64, f64),
  },
  /// Files dropped on a folder, or on the empty space.
  Dropped {
    files: Vec<PathBuf>,
    folder: Option<PathBuf>,
    actions: gdk::DragAction,
  },
}

/// Widths from which a list shows the kind and the date.
const KIND_WIDTH: f64 = 640.0;
const MODIFIED_WIDTH: f64 = 440.0;

pub struct FolderView {
  root: gtk::Stack,
  store: gio::ListStore,
  selection: gtk::SelectionModel,
  list: gtk::ColumnView,
  columns: Vec<(SortBy, gtk::ColumnViewColumn)>,
  grid: gtk::GridView,
  message: gtk::Label,
  /// Shown when the files come from several folders.
  location: Option<gtk::ColumnViewColumn>,
  cells: Cells,
  view: Cell<View>,
  /// Set while the program changes the view, so it reports only the user.
  is_updating: Rc<Cell<bool>>,
}

/// What the cells need to show a file.
#[derive(Clone)]
struct Cells {
  icons: Rc<Icons>,
  thumbnails: Rc<Thumbnails>,
  selection: gtk::SelectionModel,
  is_draggable: bool,
  cut: Rc<RefCell<Vec<PathBuf>>>,
}

impl FolderView {
  /// A manager also shows the kind of the files, moves them by dragging and
  /// asks for menus.
  pub fn new(
    texts: &Texts,
    icons: &Rc<Icons>,
    is_multiple: bool,
    is_manager: bool,
    on_event: impl Fn(Event) + 'static,
  ) -> Self {
    let on_event: Rc<dyn Fn(Event)> = Rc::new(on_event);
    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    let selection: gtk::SelectionModel = if is_multiple {
      gtk::MultiSelection::new(Some(store.clone())).upcast()
    } else {
      gtk::SingleSelection::builder()
        .model(&store)
        .autoselect(false)
        .can_unselect(true)
        .build()
        .upcast()
    };
    let is_updating = Rc::new(Cell::new(false));
    let cells = Cells {
      icons: Rc::clone(icons),
      thumbnails: Rc::default(),
      selection: selection.clone(),
      is_draggable: is_manager,
      cut: Rc::default(),
    };

    let list = gtk::ColumnView::builder()
      .enable_rubberband(is_multiple)
      .build();
    let columns = add_columns(&list, texts, &cells, is_manager);
    let location = is_manager.then(|| {
      let column = column_with(texts, "column.location", text_factory(0.0, location_of));
      column.set_expand(true);
      column.set_visible(false);
      list.insert_column(1, &column);
      column
    });
    let grid = gtk::GridView::builder()
      .factory(&grid_factory(&cells, FIRST_ZOOM))
      .enable_rubberband(is_multiple)
      .max_columns(24)
      .build();
    for view in [
      list.upcast_ref::<gtk::Widget>(),
      grid.upcast_ref::<gtk::Widget>(),
    ] {
      view.update_property(&[gtk::accessible::Property::Label(&texts.tr("view.files"))]);
    }

    let message = gtk::Label::builder()
      .wrap(true)
      .justify(gtk::Justification::Center)
      .css_classes(["detail"])
      .build();
    let root = gtk::Stack::builder().hexpand(true).vexpand(true).build();
    for (name, child) in [
      (LIST, list.upcast_ref::<gtk::Widget>()),
      (GRID, grid.upcast_ref::<gtk::Widget>()),
    ] {
      let scroll = gtk::ScrolledWindow::builder().child(child).build();
      root.add_named(&scroll, Some(name));
    }
    root.add_named(&message, Some(MESSAGE));

    let view = Self {
      root,
      store,
      selection,
      list,
      columns,
      grid,
      message,
      location,
      cells,
      view: Cell::default(),
      is_updating,
    };
    view.set_view(View::default());
    view.connect_events(&on_event);
    if is_manager {
      view.fit_columns();
      view.connect_menu(&on_event);
      view.connect_drop(&on_event);
    }
    view
  }

  /// Leaves the room of a narrow list to the names.
  fn fit_columns(&self) {
    let columns: Vec<_> = [
      (SortBy::Kind, KIND_WIDTH),
      (SortBy::Modified, MODIFIED_WIDTH),
    ]
    .into_iter()
    .filter_map(|(by, width)| {
      let (_, column) = self.columns.iter().find(|(sort, _)| *sort == by)?;
      Some((column.clone(), width))
    })
    .collect();
    let Some(adjustment) = self.list.hadjustment() else {
      return;
    };
    adjustment.connect_page_size_notify(move |adjustment| {
      let width = adjustment.page_size();
      let columns = columns.clone();
      // Columns do not change while the list gives them their size.
      glib::idle_add_local_once(move || {
        for (column, least) in &columns {
          if width > 0.0 {
            column.set_visible(width >= *least);
          }
        }
      });
    });
  }

  fn connect_events(&self, on_event: &Rc<dyn Fn(Event)>) {
    let activate = |store: &gio::ListStore, on_event: &Rc<dyn Fn(Event)>, position: u32| {
      if let Some(path) = item_at(store, position).map(|item| item.entry.path) {
        on_event(Event::Activated(path));
      }
    };
    let (store, report) = (self.store.clone(), Rc::clone(on_event));
    self
      .list
      .connect_activate(move |_, position| activate(&store, &report, position));
    let (store, report) = (self.store.clone(), Rc::clone(on_event));
    self
      .grid
      .connect_activate(move |_, position| activate(&store, &report, position));

    let (is_updating, report) = (Rc::clone(&self.is_updating), Rc::clone(on_event));
    self.selection.connect_selection_changed(move |_, _, _| {
      if !is_updating.get() {
        report(Event::SelectionChanged);
      }
    });

    let Some(sorter) = self.list.sorter().and_downcast::<gtk::ColumnViewSorter>() else {
      return;
    };
    let (is_updating, report) = (Rc::clone(&self.is_updating), Rc::clone(on_event));
    let columns = self.columns.clone();
    sorter.connect_changed(move |sorter, _| {
      let Some(sorter) = sorter
        .downcast_ref::<gtk::ColumnViewSorter>()
        .filter(|_| !is_updating.get())
      else {
        return;
      };
      let sorted = sorter.primary_sort_column();
      let by = columns
        .iter()
        .find(|(_, column)| Some(column) == sorted.as_ref())
        .map(|(by, _)| *by);
      // A third click on a header asks for no order: names, as at first.
      report(Event::Sorted(by.map_or_else(Sort::default, |by| Sort {
        by,
        is_descending: sorter.primary_sort_order() == gtk::SortType::Descending,
      })));
    });
  }

  fn connect_menu(&self, on_event: &Rc<dyn Fn(Event)>) {
    let click = gtk::GestureClick::builder()
      .button(gdk::BUTTON_SECONDARY)
      .build();
    let (report, cells, store) = (Rc::clone(on_event), self.cells.clone(), self.store.clone());
    let root = self.root.downgrade();
    click.connect_pressed(move |_, _, x, y| {
      let Some(root) = root.upgrade() else { return };
      let path = row_at(root.upcast_ref(), x, y).and_then(|row| path_of(&row));
      match &path {
        // The menu is about the chosen files, so the one under it is chosen.
        Some(path) => {
          if let Some(position) = position_of(&store, path)
            && !cells.selection.is_selected(position)
          {
            cells.selection.select_item(position, true);
          }
        }
        None => {
          cells.selection.unselect_all();
        }
      }
      report(Event::Menu { path, at: (x, y) });
    });
    self.root.add_controller(click);
  }

  fn connect_drop(&self, on_event: &Rc<dyn Fn(Event)>) {
    let target = gtk::DropTarget::new(
      gdk::FileList::static_type(),
      gdk::DragAction::COPY | gdk::DragAction::MOVE,
    );
    // The folder under the pointer is marked.
    let marked = Rc::<RefCell<Option<gtk::Widget>>>::default();
    let unmark = {
      let marked = Rc::clone(&marked);
      move || {
        if let Some(row) = marked.take() {
          row.remove_css_class(DROP);
        }
      }
    };
    let folder_at = {
      let (root, store) = (self.root.downgrade(), self.store.clone());
      move |x, y| {
        let row = row_at(root.upgrade()?.upcast_ref(), x, y)?;
        let path = path_of(&row)?;
        let item = item_at(&store, position_of(&store, &path)?)?;
        item.entry.is_folder.then_some((row, path))
      }
    };
    let (clear, find) = (unmark.clone(), folder_at.clone());
    target.connect_motion(move |_, x, y| {
      clear();
      if let Some((row, _)) = find(x, y) {
        row.add_css_class(DROP);
        marked.replace(Some(row));
      }
      gdk::DragAction::MOVE
    });
    let clear = unmark.clone();
    target.connect_leave(move |_| clear());
    let report = Rc::clone(on_event);
    target.connect_drop(move |target, value, x, y| {
      unmark();
      let Ok(files) = value.get::<gdk::FileList>() else {
        return false;
      };
      report(Event::Dropped {
        files: files.files().iter().filter_map(FileExt::path).collect(),
        folder: folder_at(x, y).map(|(_, path)| path),
        actions: target
          .current_drop()
          .map_or(gdk::DragAction::COPY, |drop| drop.actions()),
      });
      true
    });
    self.root.add_controller(target);
  }

  /// Shows the folder of each file, for files that come from several ones.
  pub fn show_locations(&self, is_shown: bool) {
    if let Some(column) = &self.location {
      column.set_visible(is_shown);
    }
  }

  pub fn set_zoom(&self, level: usize) {
    let level = level.min(ZOOM_LEVELS - 1);
    // New factories build the cells again.
    self
      .grid
      .set_factory(Some(&grid_factory(&self.cells, level)));
    if let Some((_, name)) = self.columns.first() {
      name.set_factory(Some(&name_factory(&self.cells, level)));
    }
  }

  /// Dims the files that wait to be moved.
  pub fn mark_cut(&self, paths: &[PathBuf]) {
    self.cells.cut.replace(paths.to_vec());
    each_image(self.root.upcast_ref(), &mut |image| {
      if let Some(content) = image.parent() {
        mark(&content, CUT, is_named(image, paths));
      }
    });
  }

  /// Chooses the file after the chosen one, or before it.
  pub fn step(&self, is_forward: bool) {
    let last = self.store.n_items().saturating_sub(1);
    let position = self.selection.selection().minimum().min(last);
    let next = if is_forward {
      (position + 1).min(last)
    } else {
      position.saturating_sub(1)
    };
    self.selection.select_item(next, true);
    self.reveal();
  }

  /// Goes to the files with one chosen, so that a key can act on it.
  pub fn enter(&self) {
    if self.selection.selection().is_empty() {
      self.selection.select_item(0, true);
    }
    self.grab_focus();
  }

  pub fn select_all(&self) {
    self.selection.select_all();
  }

  pub fn select_none(&self) {
    self.selection.unselect_all();
  }

  pub fn invert_selection(&self) {
    let chosen = self.selection.selection();
    let inverted = gtk::Bitset::new_range(0, self.store.n_items());
    inverted.subtract(&chosen);
    self
      .selection
      .set_selection(&inverted, &gtk::Bitset::new_range(0, self.store.n_items()));
  }

  /// Where the keyboard is, to open a menu there.
  pub fn focus_point(&self) -> (f64, f64) {
    let root: &gtk::Widget = self.root.upcast_ref();
    root
      .root()
      .and_then(|window| window.focus())
      .and_then(|widget| widget.compute_bounds(root))
      .map_or((0.0, 0.0), |bounds| {
        let inset = 24.0_f32.min(bounds.width());
        let start = if root.direction() == gtk::TextDirection::Rtl {
          bounds.x() + bounds.width() - inset
        } else {
          bounds.x() + inset
        };
        (f64::from(start), f64::from(bounds.y() + bounds.height()))
      })
  }

  pub fn count(&self) -> u32 {
    self.store.n_items()
  }

  pub fn widget(&self) -> &gtk::Stack {
    &self.root
  }

  /// Shows these files, already in order, with `selected` chosen.
  ///
  /// Only the rows that changed are replaced, so a folder that changes keeps
  /// its scroll position and the keyboard where they are.
  pub fn show(&self, items: Vec<Item>, selected: &[PathBuf]) {
    self.is_updating.set(true);
    let shown = self.items();
    let (start, removed, added) = changed_rows(&shown, &items);
    let is_selected: Vec<bool> = items
      .iter()
      .map(|item| selected.contains(&item.entry.path))
      .collect();
    if removed > 0 || !added.is_empty() {
      let objects: Vec<_> = items[added]
        .iter()
        .cloned()
        .map(glib::BoxedAnyObject::new)
        .collect();
      self.store.splice(start, removed, &objects);
    }
    for (is_selected, position) in is_selected.into_iter().zip(0..) {
      if is_selected && !self.selection.is_selected(position) {
        self.selection.select_item(position, false);
      } else if !is_selected && self.selection.is_selected(position) {
        self.selection.unselect_item(position);
      }
    }
    self.is_updating.set(false);
    self.root.set_visible_child_name(self.view_name());
  }

  /// Scrolls to the first chosen file, or to the top.
  pub fn reveal(&self) {
    self.scroll_to(gtk::ListScrollFlags::NONE);
  }

  /// Shows a sentence in place of the files.
  pub fn show_message(&self, text: &str) {
    self.is_updating.set(true);
    self.store.remove_all();
    self.is_updating.set(false);
    self.message.set_label(text);
    self.root.set_visible_child_name(MESSAGE);
  }

  pub fn set_view(&self, view: View) {
    self.view.set(view);
    // The hidden one would follow every change too.
    let model = |shown| (view == shown).then_some(&self.selection);
    self.list.set_model(model(View::List));
    self.grid.set_model(model(View::Grid));
    if self.store.n_items() > 0 {
      self.root.set_visible_child_name(self.view_name());
    }
  }

  /// Marks the header of the column that gives the order.
  pub fn mark_sort(&self, sort: Sort) {
    self.is_updating.set(true);
    let column = self.columns.iter().find(|(by, _)| *by == sort.by);
    let direction = if sort.is_descending {
      gtk::SortType::Descending
    } else {
      gtk::SortType::Ascending
    };
    self
      .list
      .sort_by_column(column.map(|(_, column)| column), direction);
    self.is_updating.set(false);
  }

  pub fn selected(&self) -> Vec<Item> {
    let positions = self.selection.selection();
    (0..positions.size())
      .filter_map(|index| u32::try_from(index).ok())
      .filter_map(|index| item_at(&self.store, positions.nth(index)))
      .collect()
  }

  pub fn is_selected(&self, path: &Path) -> bool {
    self.selected().iter().any(|item| item.entry.path == path)
  }

  /// Gives the keyboard to the first chosen file, or to the first one, without
  /// choosing it. Without files, returns `false`.
  pub fn grab_focus(&self) -> bool {
    if self.store.n_items() == 0 {
      return false;
    }
    self.scroll_to(gtk::ListScrollFlags::FOCUS);
    match self.view.get() {
      View::List => self.list.grab_focus(),
      View::Grid => self.grid.grab_focus(),
    }
  }

  pub fn has_focus(&self) -> bool {
    self.root.focus_child().is_some()
  }

  fn view_name(&self) -> &'static str {
    match self.view.get() {
      View::List => LIST,
      View::Grid => GRID,
    }
  }

  fn items(&self) -> Vec<Item> {
    (0..self.store.n_items())
      .filter_map(|position| item_at(&self.store, position))
      .collect()
  }

  fn scroll_to(&self, flags: gtk::ListScrollFlags) {
    if self.store.n_items() == 0 {
      return;
    }
    let chosen = self.selection.selection();
    let position = if chosen.is_empty() {
      0
    } else {
      chosen.minimum()
    };
    match self.view.get() {
      View::List => self.list.scroll_to(position, None, flags, None),
      View::Grid => self.grid.scroll_to(position, flags, None),
    }
  }
}

/// The rows between the equal start and the equal end of two lists: where they
/// begin, how many old ones go away, and which new ones take their place.
fn changed_rows(old: &[Item], new: &[Item]) -> (u32, u32, Range<usize>) {
  let start = old
    .iter()
    .zip(new)
    .take_while(|(old, new)| old == new)
    .count();
  let end = old[start..]
    .iter()
    .rev()
    .zip(new[start..].iter().rev())
    .take_while(|(old, new)| old == new)
    .count();
  let position = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
  (
    position(start),
    position(old.len() - end - start),
    start..new.len() - end,
  )
}

fn item_at(store: &gio::ListStore, position: u32) -> Option<Item> {
  let object = store
    .item(position)
    .and_downcast::<glib::BoxedAnyObject>()?;
  Some(object.borrow::<Item>().clone())
}

fn item_of(cell: &gtk::ListItem) -> Option<Item> {
  let object = cell.item().and_downcast::<glib::BoxedAnyObject>()?;
  Some(object.borrow::<Item>().clone())
}

/// The row or the grid cell at a point.
fn row_at(root: &gtk::Widget, x: f64, y: f64) -> Option<gtk::Widget> {
  let mut widget = root.pick(x, y, gtk::PickFlags::DEFAULT)?;
  loop {
    if matches!(widget.css_name().as_str(), "row" | "child") {
      return Some(widget);
    }
    if widget == *root {
      return None;
    }
    widget = widget.parent()?;
  }
}

/// The file a row shows: its image carries the address.
fn path_of(row: &gtk::Widget) -> Option<PathBuf> {
  let mut path = None;
  each_image(row, &mut |image| {
    if path.is_none() {
      path = gio::File::for_uri(&image.widget_name()).path();
    }
  });
  path
}

fn each_image(widget: &gtk::Widget, visit: &mut dyn FnMut(&gtk::Image)) {
  let mut child = widget.first_child();
  while let Some(widget) = child {
    match widget.downcast_ref::<gtk::Image>() {
      Some(image) if image.widget_name().starts_with("file:") => visit(image),
      _ => each_image(&widget, visit),
    }
    child = widget.next_sibling();
  }
}

fn is_named(image: &gtk::Image, paths: &[PathBuf]) -> bool {
  let name = image.widget_name();
  paths.iter().any(|path| cell_name(path) == name)
}

fn mark(widget: &impl IsA<gtk::Widget>, class: &str, is_marked: bool) {
  if is_marked {
    widget.add_css_class(class);
  } else {
    widget.remove_css_class(class);
  }
}

fn position_of(store: &gio::ListStore, path: &Path) -> Option<u32> {
  (0..store.n_items())
    .find(|position| item_at(store, *position).is_some_and(|item| item.entry.path == path))
}

/// The folder a file is in, or was in before the trash.
fn location_of(item: &Item) -> String {
  let path = item
    .trashed
    .as_ref()
    .map_or(&item.entry.path, |trashed| &trashed.original);
  path
    .parent()
    .map(|folder| folder.display().to_string())
    .unwrap_or_default()
}

fn add_columns(
  list: &gtk::ColumnView,
  texts: &Texts,
  cells: &Cells,
  has_kind: bool,
) -> Vec<(SortBy, gtk::ColumnViewColumn)> {
  let name = column_with(texts, "column.name", name_factory(cells, FIRST_ZOOM));
  name.set_expand(true);
  let size = column_with(
    texts,
    "column.size",
    text_factory(1.0, |item| {
      if item.entry.is_folder {
        String::new()
      } else {
        glib::format_size(item.entry.size).into()
      }
    }),
  );
  let modified = column_with(
    texts,
    "column.modified",
    text_factory(0.0, |item| {
      item
        .entry
        .modified
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|time| i64::try_from(time.as_secs()).ok())
        .and_then(|seconds| glib::DateTime::from_unix_local(seconds).ok())
        .and_then(|time| time.format("%x %H:%M").ok())
        .map(String::from)
        .unwrap_or_default()
    }),
  );
  let mut columns = vec![(SortBy::Name, name), (SortBy::Size, size)];
  if has_kind {
    let kind = column_with(
      texts,
      "column.kind",
      text_factory(0.0, |item| item.entry.kind.clone()),
    );
    kind.set_fixed_width(170);
    columns.push((SortBy::Kind, kind));
  }
  columns.push((SortBy::Modified, modified));
  for (_, column) in &columns {
    // The files arrive in order; a sorter only makes the header clickable.
    column.set_sorter(Some(&gtk::CustomSorter::new(|_, _| gtk::Ordering::Equal)));
    list.append_column(column);
  }
  columns
}

fn column_with(
  texts: &Texts,
  title: &str,
  factory: gtk::SignalListItemFactory,
) -> gtk::ColumnViewColumn {
  gtk::ColumnViewColumn::new(Some(&texts.tr(title)), Some(factory))
}

fn text_factory(align: f32, text: fn(&Item) -> String) -> gtk::SignalListItemFactory {
  let factory = gtk::SignalListItemFactory::new();
  factory.connect_setup(move |_, cell| {
    let label = gtk::Label::builder()
      .xalign(align)
      .ellipsize(gtk::pango::EllipsizeMode::End)
      .css_classes(["detail"])
      .build();
    if let Some(cell) = cell.downcast_ref::<gtk::ListItem>() {
      cell.set_child(Some(&label));
    }
  });
  factory.connect_bind(move |_, cell| {
    let Some(cell) = cell.downcast_ref::<gtk::ListItem>() else {
      return;
    };
    if let (Some(item), Some(label)) = (item_of(cell), cell.child().and_downcast::<gtk::Label>()) {
      label.set_label(&text(&item));
    }
  });
  factory
}

fn name_factory(cells: &Cells, zoom: usize) -> gtk::SignalListItemFactory {
  cell_factory(cells, LIST_ICONS[zoom], || {
    let name = gtk::Label::builder()
      .xalign(0.0)
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .build();
    (line(10), name)
  })
}

fn grid_factory(cells: &Cells, zoom: usize) -> gtk::SignalListItemFactory {
  let side = GRID_ICONS[zoom];
  // About seven pixels for each letter, and never too narrow for a name.
  let letters = (side / 7).max(11);
  cell_factory(cells, side, move || {
    let name = gtk::Label::builder()
      .justify(gtk::Justification::Center)
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .wrap(true)
      .wrap_mode(gtk::pango::WrapMode::WordChar)
      .lines(2)
      .width_chars(letters)
      .max_width_chars(letters)
      .build();
    (column(6), name)
  })
}

/// Cells with an image and a name.
fn cell_factory(
  cells: &Cells,
  side: i32,
  parts: impl Fn() -> (gtk::Box, gtk::Label) + 'static,
) -> gtk::SignalListItemFactory {
  let factory = gtk::SignalListItemFactory::new();
  let dragged = cells.clone();
  factory.connect_setup(move |_, cell| {
    let (content, name) = parts();
    let image = gtk::Image::builder()
      .pixel_size(side)
      .css_classes(["row-icon"])
      .build();
    content.append(&image);
    content.append(&name);
    if let Some(cell) = cell.downcast_ref::<gtk::ListItem>() {
      cell.set_child(Some(&content));
      if dragged.is_draggable {
        content.add_controller(drag_source(cell, &dragged.selection));
      }
    }
  });
  let shown = cells.clone();
  factory.connect_bind(move |_, cell| {
    let Some(cell) = cell.downcast_ref::<gtk::ListItem>() else {
      return;
    };
    let (Some(item), Some((image, name))) = (item_of(cell), cell_parts(cell)) else {
      return;
    };
    name.set_label(&item.entry.label);
    name.set_tooltip_text(Some(&item.entry.label));
    cell.set_accessible_label(&item.entry.label);
    image.set_widget_name(&cell_name(&item.entry.path));
    shown.icons.show(&item, &image, side);
    if let Some(content) = cell.child() {
      mark(&content, CUT, shown.cut.borrow().contains(&item.entry.path));
      mark(&content, "files-link", item.entry.link != Link::None);
      mark(&content, "files-broken", item.entry.link == Link::Broken);
    }
    shown.thumbnails.request(&item, &image, side);
  });
  let requested = Rc::clone(&cells.thumbnails);
  factory.connect_unbind(move |_, cell| {
    if let Some((image, _)) = cell.downcast_ref().and_then(cell_parts) {
      requested.cancel(&image);
    }
  });
  factory
}

/// Dragging a file takes every chosen one with it.
fn drag_source(cell: &gtk::ListItem, selection: &gtk::SelectionModel) -> gtk::DragSource {
  let drag = gtk::DragSource::builder()
    .actions(gdk::DragAction::COPY | gdk::DragAction::MOVE)
    .build();
  let (cell, selection) = (cell.downgrade(), selection.clone());
  drag.connect_prepare(move |drag, _, _| {
    let cell = cell.upgrade()?;
    let position = cell.position();
    if !selection.is_selected(position) {
      selection.select_item(position, true);
    }
    let chosen = selection.selection();
    let files: Vec<gio::File> = (0..chosen.size())
      .filter_map(|index| u32::try_from(index).ok())
      .filter_map(|index| {
        let object = selection
          .item(chosen.nth(index))
          .and_downcast::<glib::BoxedAnyObject>()?;
        let path = object.borrow::<Item>().entry.path.clone();
        Some(gio::File::for_path(path))
      })
      .collect();
    // The same movement must not also draw a rectangle that chooses files.
    drag.set_state(gtk::EventSequenceState::Claimed);
    if let Some((image, _)) = cell_parts(&cell) {
      drag.set_icon(Some(&gtk::WidgetPaintable::new(Some(&image))), 0, 0);
    }
    Some(gdk::ContentProvider::for_value(
      &gdk::FileList::from_array(&files).to_value(),
    ))
  });
  drag
}

fn cell_parts(cell: &gtk::ListItem) -> Option<(gtk::Image, gtk::Label)> {
  let image = cell.child()?.first_child()?;
  let name = image.next_sibling()?;
  Some((image.downcast().ok()?, name.downcast().ok()?))
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_files_core::entry::Entry;

  #[test]
  fn only_the_rows_that_changed_are_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let items: Vec<Item> = ["a", "b", "c", "d"]
      .iter()
      .map(|name| {
        let path = folder.path().join(name);
        std::fs::write(&path, "").unwrap();
        Item {
          entry: Entry::read(path).unwrap(),
          content_type: "text/plain".into(),
          trashed: None,
        }
      })
      .collect();
    let pick =
      |names: &[usize]| -> Vec<Item> { names.iter().map(|index| items[*index].clone()).collect() };
    let all = pick(&[0, 1, 2, 3]);
    assert_eq!(changed_rows(&all, &all), (4, 0, 4..4));
    assert_eq!(changed_rows(&all, &pick(&[0, 2, 3])), (1, 1, 1..1));
    assert_eq!(changed_rows(&pick(&[0, 3]), &all), (1, 0, 1..3));
    assert_eq!(changed_rows(&[], &all), (0, 0, 0..4));
    assert_eq!(changed_rows(&all, &[]), (0, 4, 0..0));
    // An equal row counts once, at the start or at the end.
    assert_eq!(changed_rows(&pick(&[0, 0]), &pick(&[0])), (1, 1, 1..1));
  }
}
