//! The line that asks before a file is replaced, or for the name of a folder.

use argvus_files_core::texts::Texts;
use argvus_files_widgets::controls::{
  button, field_name, label, line, prepare_entry, remove_children,
};
use gtk::prelude::*;
use std::rc::Rc;

pub struct Prompt {
  root: gtk::Box,
}

impl Prompt {
  pub fn new() -> Self {
    let root = line(8);
    root.set_visible(false);
    Self { root }
  }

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

  /// Asks before a step that loses something; Cancel has the keyboard.
  pub fn confirm(
    &self,
    question: &str,
    accept: &str,
    texts: &Texts,
    on_cancel: impl Fn() + 'static,
    on_accept: impl Fn() + 'static,
  ) {
    self.close();
    let question = label(question, &[]);
    question.set_hexpand(true);
    let cancel = button(&texts.tr("action.cancel"), on_cancel);
    let accept = button(accept, on_accept);
    accept.add_css_class("files-danger");
    self.root.append(&question);
    self.root.append(&cancel);
    self.root.append(&accept);
    self.root.set_visible(true);
    cancel.grab_focus();
  }

  pub fn ask_name(
    &self,
    question: &str,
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
  }
}
