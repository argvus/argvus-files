//! New names for several files, seen before they change.

use argvus_files_core::batch_rename::{Change, Rules, plan};
use argvus_files_core::texts::Texts;
use argvus_files_platform::item::Item;
use argvus_files_widgets::controls::{
  button, column, label, line, paragraph, prepare_entry, remove_children,
};
use gtk::prelude::*;
use std::path::PathBuf;
use std::rc::Rc;

/// Lines of the preview; the others follow the same rules.
const LARGEST_PREVIEW: usize = 200;

struct Form {
  files: Vec<(PathBuf, bool)>,
  find: gtk::Entry,
  replacement: gtk::Entry,
  template: gtk::Entry,
  preview: gtk::Box,
  accept: gtk::Button,
}

impl Form {
  fn plan(&self) -> Vec<Change> {
    plan(
      &self.files,
      &Rules {
        find: self.find.text().into(),
        replacement: self.replacement.text().into(),
        template: self.template.text().into(),
      },
    )
  }

  fn refresh(&self) {
    let changes = self.plan();
    remove_children(&self.preview);
    for change in changes.iter().take(LARGEST_PREVIEW) {
      let old = change.path.file_name().unwrap_or_default();
      let text = format!("{}  →  {}", old.display(), change.name.display());
      let class = if change.is_refused {
        "files-notice"
      } else {
        "detail"
      };
      self.preview.append(&label(&text, &[class]));
    }
    let is_ready = changes.iter().all(|change| !change.is_refused)
      && changes
        .iter()
        .any(|change| Some(change.name.as_os_str()) != change.path.file_name());
    self.accept.set_sensitive(is_ready);
  }
}

/// The page and the widget that takes the keyboard.
pub fn page(
  texts: &Texts,
  items: &[Item],
  on_accept: impl Fn(Vec<Change>) + 'static,
) -> (gtk::Box, gtk::Entry) {
  let entry = |key: &str| {
    let entry = gtk::Entry::builder()
      .hexpand(true)
      .css_classes(["files-entry"])
      .build();
    prepare_entry(&entry, &texts.tr(key));
    entry
  };
  let form = Rc::new_cyclic(|this: &std::rc::Weak<Form>| {
    let this = this.clone();
    let accept = button(&texts.tr("action.rename"), move || {
      if let Some(form) = this.upgrade() {
        on_accept(form.plan());
      }
    });
    accept.add_css_class("files-accept");
    Form {
      files: items
        .iter()
        .map(|item| (item.entry.path.clone(), item.entry.is_folder))
        .collect(),
      find: entry("rename.find"),
      replacement: entry("rename.replacement"),
      template: entry("rename.template"),
      preview: column(4),
      accept,
    }
  });
  let grid = gtk::Grid::builder()
    .column_spacing(12)
    .row_spacing(8)
    .build();
  for (row, (key, entry)) in (0..).zip([
    ("rename.template", &form.template),
    ("rename.find", &form.find),
    ("rename.replacement", &form.replacement),
  ]) {
    grid.attach(&label(&texts.tr(key), &[]), 0, row, 1, 1);
    grid.attach(entry, 1, row, 1, 1);
    let changed = Rc::downgrade(&form);
    entry.connect_changed(move |_| {
      if let Some(form) = changed.upgrade() {
        form.refresh();
      }
    });
    let accept = form.accept.downgrade();
    entry.connect_activate(move |_| {
      if let Some(accept) = accept.upgrade().filter(WidgetExt::is_sensitive) {
        accept.emit_clicked();
      }
    });
  }
  let root = column(12);
  root.append(&grid);
  root.append(&paragraph(&texts.tr("rename.hint"), &["detail"]));
  root.append(
    &gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .child(&form.preview)
      .build(),
  );
  let bottom = line(8);
  bottom.set_halign(gtk::Align::End);
  bottom.append(&form.accept);
  root.append(&bottom);
  form.refresh();
  let first = form.template.clone();
  // The page keeps the form; everything else only points at it.
  let form = std::cell::RefCell::new(Some(form));
  root.connect_destroy(move |_| drop(form.take()));
  (root, first)
}
