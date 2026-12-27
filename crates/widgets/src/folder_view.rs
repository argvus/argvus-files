//! The files of a folder, as a table or as a grid of images.

use crate::controls::{column, line};
use crate::item::Item;
use crate::thumbnails::{Thumbnails, cell_name};
use argvus_files_core::entry::{Sort, SortBy};
use argvus_files_core::settings::View;
use argvus_files_core::texts::Texts;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::Cell;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const LIST: &str = "list";
const GRID: &str = "grid";
const MESSAGE: &str = "message";
const LIST_ICON: i32 = 20;
const GRID_ICON: i32 = 96;

/// What the user does in the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
  /// Enter or a double click on this file.
  Activated(PathBuf),
  SelectionChanged,
  /// A click on the header of a column.
  Sorted(Sort),
}

pub struct FolderView {
  root: gtk::Stack,
  store: gio::ListStore,
  selection: gtk::SelectionModel,
  list: gtk::ColumnView,
  columns: Vec<(SortBy, gtk::ColumnViewColumn)>,
  grid: gtk::GridView,
  message: gtk::Label,
  view: Cell<View>,
  /// Set while the program changes the view, so it reports only the user.
  is_updating: Rc<Cell<bool>>,
}

impl FolderView {
  pub fn new(texts: &Texts, is_multiple: bool, on_event: impl Fn(Event) + 'static) -> Self {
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
    let thumbnails = Rc::<Thumbnails>::default();

    let list = gtk::ColumnView::builder()
      .model(&selection)
      .enable_rubberband(is_multiple)
      .build();
    let columns = add_columns(&list, texts, &thumbnails);
    let grid = gtk::GridView::builder()
      .model(&selection)
      .factory(&grid_factory(&thumbnails))
      .enable_rubberband(is_multiple)
      .max_columns(12)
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
      view: Cell::default(),
      is_updating,
    };
    view.connect_events(&on_event);
    view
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

fn add_columns(
  list: &gtk::ColumnView,
  texts: &Texts,
  thumbnails: &Rc<Thumbnails>,
) -> Vec<(SortBy, gtk::ColumnViewColumn)> {
  let name = column_with(texts, "column.name", name_factory(thumbnails));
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
  let columns = vec![
    (SortBy::Name, name),
    (SortBy::Size, size),
    (SortBy::Modified, modified),
  ];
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

fn name_factory(thumbnails: &Rc<Thumbnails>) -> gtk::SignalListItemFactory {
  cell_factory(thumbnails, LIST_ICON, || {
    let name = gtk::Label::builder()
      .xalign(0.0)
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .build();
    (line(10), name)
  })
}

fn grid_factory(thumbnails: &Rc<Thumbnails>) -> gtk::SignalListItemFactory {
  cell_factory(thumbnails, GRID_ICON, || {
    let name = gtk::Label::builder()
      .justify(gtk::Justification::Center)
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .wrap(true)
      .wrap_mode(gtk::pango::WrapMode::WordChar)
      .lines(2)
      .width_chars(14)
      .max_width_chars(14)
      .build();
    (column(6), name)
  })
}

/// Cells with an image and a name.
fn cell_factory(
  thumbnails: &Rc<Thumbnails>,
  side: i32,
  parts: fn() -> (gtk::Box, gtk::Label),
) -> gtk::SignalListItemFactory {
  let factory = gtk::SignalListItemFactory::new();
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
    }
  });
  let requested = Rc::clone(thumbnails);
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
    image.set_from_gicon(&item.icon());
    requested.request(&item, &image, side);
  });
  let requested = Rc::clone(thumbnails);
  factory.connect_unbind(move |_, cell| {
    if let Some((image, _)) = cell.downcast_ref().and_then(cell_parts) {
      requested.cancel(&image);
    }
  });
  factory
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
