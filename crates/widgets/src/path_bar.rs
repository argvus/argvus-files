//! The folders above the open one, each one click away.

use crate::controls::{line, remove_children};
use gtk::glib;
use gtk::prelude::*;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub struct PathBar {
  root: gtk::ScrolledWindow,
  steps: gtk::Box,
  on_open: Rc<dyn Fn(PathBuf)>,
}

impl PathBar {
  pub fn new(on_open: impl Fn(PathBuf) + 'static) -> Self {
    let steps = line(2);
    let root = gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::External)
      .vscrollbar_policy(gtk::PolicyType::Never)
      .hexpand(true)
      .child(&steps)
      .build();
    // The end of a long path is the part that matters.
    let is_reversed = root.direction() == gtk::TextDirection::Rtl;
    let show_end = move |adjustment: &gtk::Adjustment| {
      let adjustment = adjustment.clone();
      // The bar still decides its size here, and would undo the move.
      glib::idle_add_local_once(move || {
        adjustment.set_value(if is_reversed {
          adjustment.lower()
        } else {
          adjustment.upper() - adjustment.page_size()
        });
      });
    };
    root.hadjustment().connect_changed(show_end);
    // Hiding the bar moves it back to the start.
    root.connect_map(move |root| show_end(&root.hadjustment()));
    Self {
      root,
      steps,
      on_open: Rc::new(on_open),
    }
  }

  pub fn widget(&self) -> &gtk::ScrolledWindow {
    &self.root
  }

  /// Shows the way to `folder`; the home folder starts it when it is inside.
  pub fn show(&self, folder: &Path, home: &Path) {
    remove_children(&self.steps);
    let steps = steps_to(folder, home);
    let last = steps.len().saturating_sub(1);
    for (index, (name, path)) in steps.into_iter().enumerate() {
      let button = gtk::Button::builder()
        .label(&name)
        .focus_on_click(false)
        .css_classes(["files-button", "files-step"])
        .build();
      if index == last {
        button.add_css_class("files-current");
      }
      let on_open = Rc::clone(&self.on_open);
      button.connect_clicked(move |_| on_open(path.clone()));
      if index > 0 {
        self.steps.append(&gtk::Label::new(Some("›")));
      }
      self.steps.append(&button);
    }
  }

  /// Shows a place that is not a folder.
  pub fn show_name(&self, name: &str) {
    remove_children(&self.steps);
    self.steps.append(
      &gtk::Label::builder()
        .label(name)
        .css_classes(["files-current"])
        .build(),
    );
  }
}

fn steps_to(folder: &Path, home: &Path) -> Vec<(String, PathBuf)> {
  let mut steps: Vec<_> = folder
    .ancestors()
    .take_while(|path| *path != home)
    .map(|path| {
      let name = path.file_name().map_or_else(
        || "/".to_owned(),
        |name| name.to_string_lossy().into_owned(),
      );
      (name, path.to_path_buf())
    })
    .collect();
  if folder.starts_with(home) {
    steps.push(("~".to_owned(), home.to_path_buf()));
  }
  steps.reverse();
  steps
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_home_folder_shortens_the_path() {
    let names = |folder: &str| -> Vec<String> {
      steps_to(Path::new(folder), Path::new("/home/user"))
        .into_iter()
        .map(|(name, _)| name)
        .collect()
    };
    assert_eq!(names("/home/user/a/b"), ["~", "a", "b"]);
    assert_eq!(names("/home/user"), ["~"]);
    assert_eq!(names("/home/username"), ["/", "home", "username"]);
    assert_eq!(names("/"), ["/"]);
  }
}
