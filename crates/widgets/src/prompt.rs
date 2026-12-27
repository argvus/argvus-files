//! The line that asks before a step that loses something, or for a name.

use crate::controls::{button, field_name, label, line, prepare_entry, remove_children};
use argvus_files_core::texts::Texts;
use gtk::prelude::*;
use std::rc::Rc;

pub struct Prompt {
  root: gtk::Box,
}

impl Default for Prompt {
  fn default() -> Self {
    let root = line(8);
    root.set_visible(false);
    Self { root }
  }
}

impl Prompt {
  pub fn widget(&self) -> &gtk::Box {
    &self.root
  }

  pub fn is_open(&self) -> bool {
    self.root.is_visible()
  }

  pub fn close(&self) {
    self.root.set_visible(false);
    remove_children(&self.root);
  }

  /// Asks which way to go, with `extra` before the buttons. The first button
  /// has the keyboard, so it is the one that changes nothing.
  pub fn choose(&self, question: &str, extra: Option<&gtk::Widget>, buttons: &[gtk::Button]) {
    self.close();
    let question = label(question, &[]);
    question.set_hexpand(true);
    self.root.append(&question);
    if let Some(extra) = extra {
      self.root.append(extra);
    }
    for button in buttons {
      button.set_valign(gtk::Align::Center);
      self.root.append(button);
    }
    self.root.set_visible(true);
    if let Some(first) = buttons.first() {
      first.grab_focus();
    }
  }

  /// Asks before a step that loses something; Cancel has the keyboard.
  pub fn confirm(
    &self,
    question: &str,
    accept: &str,
    texts: &Texts,
    on_cancel: impl Fn() + 'static,
    on_accept: impl Fn() + 'static,
  ) {
    let accept = button(accept, on_accept);
    accept.add_css_class("files-danger");
    let cancel = button(&texts.tr("action.cancel"), on_cancel);
    self.choose(question, None, &[cancel, accept]);
  }

  /// Asks for a name, with the part before the extension of `initial` chosen.
  pub fn ask_name(
    &self,
    question: &str,
    initial: &str,
    accept: &str,
    texts: &Texts,
    on_cancel: impl Fn() + 'static,
    on_name: impl Fn(String) + 'static,
  ) {
    self.close();
    let entry = gtk::Entry::builder()
      .hexpand(true)
      .css_classes(["files-entry"])
      .build();
    prepare_entry(&entry, question);
    entry.set_text(initial);
    let on_name = Rc::new(on_name);
    let send = Rc::clone(&on_name);
    entry.connect_activate(move |entry| send(entry.text().into()));
    let written = entry.downgrade();
    let accept = button(accept, move || {
      if let Some(entry) = written.upgrade() {
        on_name(entry.text().into());
      }
    });
    self.root.append(&field_name(question, &[]));
    self.root.append(&entry);
    self
      .root
      .append(&button(&texts.tr("action.cancel"), on_cancel));
    self.root.append(&accept);
    self.root.set_visible(true);
    entry.grab_focus();
    select_stem(&entry);
  }
}

/// Chooses the name without its extension, which is rarely what changes.
pub fn select_stem(entry: &gtk::Entry) {
  let text = entry.text();
  let stem = std::path::Path::new(text.as_str())
    .file_stem()
    .map_or(0, |stem| stem.to_string_lossy().chars().count());
  entry.select_region(0, i32::try_from(stem).unwrap_or(-1));
}
