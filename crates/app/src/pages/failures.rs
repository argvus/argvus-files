//! What an operation could not do, file by file.

use argvus_files_core::operation::{Failure, Reason};
use argvus_files_core::texts::Texts;
use argvus_files_widgets::controls::{column, paragraph};
use gtk::prelude::*;

pub fn page(texts: &Texts, failures: &[Failure]) -> gtk::ScrolledWindow {
  let list = column(12);
  for failure in failures {
    let row = column(2);
    row.append(&paragraph(
      &failure.path.display().to_string(),
      &["row-title"],
    ));
    row.append(&paragraph(&reason(texts, &failure.reason), &["detail"]));
    list.append(&row);
  }
  gtk::ScrolledWindow::builder()
    .hscrollbar_policy(gtk::PolicyType::Never)
    .vexpand(true)
    .child(&list)
    .build()
}

pub fn reason(texts: &Texts, reason: &Reason) -> String {
  texts.tr(match reason {
    Reason::IntoItself => "reason.into_itself",
    Reason::SameFile => "reason.same_file",
    Reason::Special => "reason.special",
    Reason::Exists => "notice.exists",
    Reason::NoPermission => "reason.permission",
    Reason::NoSpace => "reason.space",
    Reason::ReadOnly => "reason.read_only",
    Reason::Missing => "reason.missing",
    Reason::NoTrash => "reason.no_trash",
    Reason::Other(text) => return text.clone(),
  })
}
