//! The applications that can open the chosen files.

use argvus_files_core::texts::Texts;
use argvus_files_platform::item::Item;
use argvus_files_platform::launch::applications_for;
use argvus_files_widgets::controls::{column, label, line, paragraph};
use gtk::gio;
use gtk::prelude::*;

/// The page and the widget that takes the keyboard.
pub fn page(
  texts: &Texts,
  items: &[Item],
  on_choose: impl Fn(&gio::AppInfo) + 'static,
) -> (gtk::Box, gtk::ListBox) {
  let applications = items
    .first()
    .map(|item| applications_for(&item.content_type))
    .unwrap_or_default();
  let list = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Browse)
    .build();
  for application in &applications {
    let row = line(12);
    let icon = application
      .icon()
      .unwrap_or_else(|| gio::ThemedIcon::new("application-x-executable").upcast());
    row.append(&gtk::Image::builder().gicon(&icon).pixel_size(28).build());
    row.append(&label(&application.name(), &[]));
    list.append(&row);
  }
  list.select_row(list.row_at_index(0).as_ref());
  list.connect_row_activated(move |_, row| {
    let application = usize::try_from(row.index())
      .ok()
      .and_then(|index| applications.get(index));
    if let Some(application) = application {
      on_choose(application);
    }
  });
  let root = column(10);
  root.append(&paragraph(&texts.tr("open_with.hint"), &["detail"]));
  root.append(
    &gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .child(&list)
      .build(),
  );
  (root, list)
}
