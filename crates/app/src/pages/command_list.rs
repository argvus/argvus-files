//! Every command with its shortcut, to look for one and run it.

use crate::actions::{Action, COMMANDS};
use argvus_files_core::search::Query;
use argvus_files_core::texts::Texts;
use argvus_files_widgets::controls::{column, line, prepare_entry};
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::RefCell;
use std::rc::Rc;

/// The page and the widget that takes the keyboard.
pub fn page(
  texts: &Texts,
  can_run: impl Fn(Action) -> bool,
  on_run: impl Fn(Action) + 'static,
) -> (gtk::Box, gtk::SearchEntry) {
  let search = gtk::SearchEntry::builder()
    .placeholder_text(texts.tr("commands.hint"))
    .css_classes(["argvus-search"])
    // Enter runs what is written, not what was found before it.
    .search_delay(0)
    .build();
  prepare_entry(&search, &texts.tr("commands.hint"));
  let list = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Browse)
    .build();
  let names: Vec<String> = COMMANDS
    .iter()
    .map(|command| texts.tr(command.label))
    .collect();
  for (command, name) in COMMANDS.iter().zip(&names) {
    let content = line(12);
    content.append(
      &gtk::Label::builder()
        .label(name)
        .xalign(0.0)
        .hexpand(true)
        .build(),
    );
    if let Some(key) = command.key_label() {
      content.append(
        &gtk::Label::builder()
          .label(&key)
          .css_classes(["keycap"])
          .build(),
      );
    }
    let is_available = can_run(command.action);
    list.append(
      &gtk::ListBoxRow::builder()
        .child(&content)
        .sensitive(is_available)
        .build(),
    );
  }
  let query = Rc::<RefCell<Option<Query>>>::default();
  let shown = Rc::clone(&query);
  list.set_filter_func(move |row| {
    let name = usize::try_from(row.index())
      .ok()
      .and_then(|index| names.get(index));
    shown
      .borrow()
      .as_ref()
      .is_none_or(|query| name.is_some_and(|name| query.matches(name)))
  });
  list.connect_row_activated(move |_, row| {
    if let Some(action) = Action::from_number(row.index()) {
      on_run(action);
    }
  });
  let filtered = list.clone();
  search.connect_search_changed(move |search| {
    query.replace(Query::new(&search.text()));
    filtered.invalidate_filter();
    filtered.select_row(first_row(&filtered).as_ref());
  });
  let chosen = list.clone();
  search.connect_activate(move |_| {
    if let Some(row) = chosen.selected_row().filter(WidgetExt::is_child_visible) {
      row.activate();
    }
  });
  // Down goes from the search to the commands.
  let keys = gtk::EventControllerKey::new();
  let below = list.clone();
  keys.connect_key_pressed(move |_, key, _, _| {
    if key != gdk::Key::Down {
      return glib::Propagation::Proceed;
    }
    if let Some(row) = below.selected_row().or_else(|| first_row(&below)) {
      row.grab_focus();
    }
    glib::Propagation::Stop
  });
  search.add_controller(keys);
  list.select_row(first_row(&list).as_ref());

  let root = column(10);
  root.append(&search);
  root.append(
    &gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .child(&list)
      .build(),
  );
  (root, search)
}

/// The first row the filter lets through and that can be run.
fn first_row(list: &gtk::ListBox) -> Option<gtk::ListBoxRow> {
  (0..)
    .map_while(|index| list.row_at_index(index))
    .find(|row| row.is_child_visible() && row.is_sensitive())
}
