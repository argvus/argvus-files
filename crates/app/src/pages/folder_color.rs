//! The colors folders can have, each shown on a folder.

use argvus_files_core::folder_colors::FolderColor;
use argvus_files_core::texts::Texts;
use argvus_files_widgets::controls::{column, paragraph};
use argvus_files_widgets::icons::Icons;
use gtk::prelude::*;

const SAMPLE: i32 = 64;

/// What the page starts from.
pub struct Colors {
  /// The color in use now; `None` when it is the default.
  pub current: Option<FolderColor>,
  /// What a folder looks like when no color is chosen here.
  pub default: Option<FolderColor>,
}

/// The page and the list that takes the keyboard. `on_choose` gets `None` for
/// the default.
pub fn page(
  texts: &Texts,
  icons: &Icons,
  hint: &str,
  colors: &Colors,
  on_choose: impl Fn(Option<FolderColor>) + 'static,
) -> (gtk::Box, gtk::FlowBox) {
  let choices: Vec<Option<FolderColor>> = std::iter::once(None)
    .chain(FolderColor::ALL.into_iter().map(Some))
    .collect();
  let list = gtk::FlowBox::builder()
    .selection_mode(gtk::SelectionMode::Browse)
    .homogeneous(true)
    .max_children_per_line(6)
    .column_spacing(6)
    .row_spacing(6)
    .valign(gtk::Align::Start)
    .css_classes(["files-colors"])
    .build();
  for choice in &choices {
    let name = texts.tr(choice.map_or("color.default", FolderColor::label));
    let sample = gtk::Image::builder().pixel_size(SAMPLE).build();
    icons.show_sample(choice.or(colors.default), &sample, SAMPLE);
    let content = column(6);
    content.append(&sample);
    content.append(&gtk::Label::new(Some(&name)));
    let child = gtk::FlowBoxChild::builder().child(&content).build();
    child.update_property(&[gtk::accessible::Property::Label(&name)]);
    list.append(&child);
  }
  let current = choices
    .iter()
    .position(|choice| *choice == colors.current)
    .and_then(|index| i32::try_from(index).ok())
    .and_then(|index| list.child_at_index(index));
  if let Some(child) = current {
    list.select_child(&child);
  }
  list.connect_child_activated(move |_, child| {
    let choice = usize::try_from(child.index())
      .ok()
      .and_then(|index| choices.get(index));
    if let Some(choice) = choice {
      on_choose(*choice);
    }
  });
  let root = column(12);
  root.append(&paragraph(&texts.tr(hint), &["detail"]));
  root.append(
    &gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .vexpand(true)
      .child(&list)
      .build(),
  );
  (root, list)
}
