//! A look at a file without opening it. Nothing in the file is run.

use argvus_files_core::operation::{Cancel, measure};
use argvus_files_core::texts::Texts;
use argvus_files_platform::item::Item;
use argvus_files_widgets::icons::Icons;
use argvus_files_widgets::thumbnails;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::rc::Rc;

/// The start of a text that is shown.
const LARGEST_TEXT: u64 = 128 * 1024;
const ICON: i32 = 128;
const LARGEST_IMAGE: i32 = 1600;

enum Look {
  Image(gdk::Texture),
  Text(String),
  Nothing,
}

/// Fills `frame` with what `item` holds, when it is read.
pub fn show(frame: &gtk::ScrolledWindow, texts: &Rc<Texts>, icons: &Rc<Icons>, item: &Item) {
  let (frame, texts, item) = (frame.downgrade(), Rc::clone(texts), item.clone());
  let icons = Rc::clone(icons);
  glib::spawn_future_local(async move {
    let child: gtk::Widget = if item.entry.is_folder {
      let paths = vec![item.entry.path.clone()];
      let content = gio::spawn_blocking(move || measure(&paths, &Cancel::default()))
        .await
        .unwrap_or_default();
      let text = texts.tr_args(
        "preview.folder",
        [
          ("files", content.files.to_string()),
          ("folders", content.folders.saturating_sub(1).to_string()),
          ("size", glib::format_size(content.bytes).to_string()),
        ],
      );
      icon_with(&icons, &item, &text)
    } else {
      let path = item.entry.path.clone();
      let is_text = gio::content_type_is_mime_type(&item.content_type, "text/plain");
      let look = gio::spawn_blocking(move || read(&path, is_text))
        .await
        .unwrap_or(Look::Nothing);
      match look {
        Look::Image(texture) => gtk::Picture::builder()
          .paintable(&texture)
          .content_fit(gtk::ContentFit::ScaleDown)
          .alternative_text(&item.entry.label)
          .build()
          .upcast(),
        Look::Text(text) => gtk::Label::builder()
          .label(&text)
          .xalign(0.0)
          .yalign(0.0)
          .wrap(true)
          .wrap_mode(gtk::pango::WrapMode::WordChar)
          .selectable(false)
          .build()
          .upcast(),
        Look::Nothing => {
          let size = glib::format_size(item.entry.size);
          icon_with(&icons, &item, &format!("{}\n{size}", item.entry.kind))
        }
      }
    };
    // Another file may have been asked for since then.
    if let Some(frame) = frame
      .upgrade()
      .filter(|frame| frame.widget_name() == address(&item.entry.path))
    {
      frame.set_child(Some(&child));
    }
  });
}

/// Marks which file a frame waits for.
pub fn address(path: &Path) -> glib::GString {
  gio::File::for_path(path).uri()
}

fn icon_with(icons: &Icons, item: &Item, text: &str) -> gtk::Widget {
  let content = argvus_files_widgets::controls::column(16);
  content.set_valign(gtk::Align::Center);
  let icon = gtk::Image::builder()
    .pixel_size(ICON)
    .css_classes(["row-icon"])
    .build();
  icons.show(item, &icon, ICON);
  content.append(&icon);
  content.append(
    &gtk::Label::builder()
      .label(text)
      .wrap(true)
      .justify(gtk::Justification::Center)
      .build(),
  );
  content.upcast()
}

fn read(path: &Path, is_text: bool) -> Look {
  if is_text && let Some(text) = read_text(path) {
    return Look::Text(text);
  }
  thumbnails::read(path, LARGEST_IMAGE).map_or(Look::Nothing, Look::Image)
}

fn read_text(path: &Path) -> Option<String> {
  // A pipe would wait forever for something to read.
  if !path.metadata().ok()?.is_file() {
    return None;
  }
  let mut bytes = Vec::new();
  File::open(path)
    .ok()?
    .take(LARGEST_TEXT)
    .read_to_end(&mut bytes)
    .ok()?;
  if bytes.contains(&0) {
    return None;
  }
  Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn texts_are_cut_and_binary_files_are_not_texts() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a");
    std::fs::write(&path, "é".repeat(100_000)).unwrap();
    assert_eq!(read_text(&path).unwrap().chars().count(), 65_536);
    std::fs::write(&path, b"a\0b").unwrap();
    assert!(read_text(&path).is_none());
    assert!(read_text(folder.path()).is_none());
  }
}
