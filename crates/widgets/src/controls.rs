//! Small widgets shared by the parts of a window.

use crate::icons::{symbolic, symbolic_image};
use gtk::prelude::*;

pub fn column(spacing: i32) -> gtk::Box {
  gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

pub fn line(spacing: i32) -> gtk::Box {
  gtk::Box::new(gtk::Orientation::Horizontal, spacing)
}

pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
  gtk::Label::builder()
    .label(text)
    .xalign(0.0)
    .wrap(true)
    .wrap_mode(gtk::pango::WrapMode::WordChar)
    .css_classes(classes.to_vec())
    .build()
}

/// A text of several words, wide enough not to become a column of letters.
pub fn paragraph(text: &str, classes: &[&str]) -> gtk::Label {
  let paragraph = label(text, classes);
  paragraph.set_width_chars(30);
  paragraph
}

/// The name of the field beside it, always in one line.
pub fn field_name(text: &str, classes: &[&str]) -> gtk::Label {
  let name = label(text, classes);
  name.set_wrap(false);
  name
}

pub fn button(text: &str, on_click: impl Fn() + 'static) -> gtk::Button {
  let button = gtk::Button::builder()
    .label(text)
    .css_classes(["files-button"])
    .build();
  button.connect_clicked(move |_| on_click());
  button
}

/// A button without text; `name` is shown on hover and read aloud.
pub fn icon_button(icon: &str, name: &str, on_click: impl Fn() + 'static) -> gtk::Button {
  let button = gtk::Button::builder()
    .child(&symbolic_image(&symbolic(icon)))
    .tooltip_text(name)
    // A click leaves the keyboard with the files.
    .focus_on_click(false)
    .css_classes(["files-button", "files-icon"])
    .build();
  button.update_property(&[gtk::accessible::Property::Label(name)]);
  button.connect_clicked(move |_| on_click());
  button
}

/// Names a text field and keeps its accents: GTK loses the dead keys on
/// Wayland when no input method runs.
pub fn prepare_entry(entry: &(impl IsA<gtk::Editable> + IsA<gtk::Accessible>), name: &str) {
  if let Some(text) = entry
    .delegate()
    .and_then(|text| text.downcast::<gtk::Text>().ok())
  {
    text.set_im_module(Some("gtk-im-context-simple"));
  }
  entry.update_property(&[gtk::accessible::Property::Label(name)]);
}

pub fn remove_children(container: &gtk::Box) {
  while let Some(child) = container.first_child() {
    container.remove(&child);
  }
}
