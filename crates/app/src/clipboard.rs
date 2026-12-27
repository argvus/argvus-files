//! Copied and cut files, in the forms the other file managers understand.

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::path::PathBuf;

/// The verb and the addresses, used by GNOME, Nemo, Thunar and others.
const GNOME: &str = "x-special/gnome-copied-files";
/// `1` for cut files, next to the addresses, used by KDE.
const KDE: &str = "application/x-kde-cutselection";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Files {
  pub paths: Vec<PathBuf>,
  pub is_cut: bool,
}

pub fn write(clipboard: &gdk::Clipboard, files: &Files) -> Result<(), glib::BoolError> {
  let list: Vec<_> = files.paths.iter().map(gio::File::for_path).collect();
  let kde: &[u8] = if files.is_cut { b"1" } else { b"0" };
  let gnome = to_gnome(files);
  clipboard.set_content(Some(&gdk::ContentProvider::new_union(&[
    gdk::ContentProvider::for_bytes(GNOME, &glib::Bytes::from_owned(gnome.into_bytes())),
    gdk::ContentProvider::for_bytes(KDE, &glib::Bytes::from_static(kde)),
    // Addresses, and the paths as text.
    gdk::ContentProvider::for_value(&gdk::FileList::from_array(&list).to_value()),
  ])))
}

pub fn has_files(clipboard: &gdk::Clipboard) -> bool {
  let formats = clipboard.formats();
  formats.contain_mime_type(GNOME)
    || formats.contain_mime_type("text/uri-list")
    || formats.contains_type(gdk::FileList::static_type())
}

pub async fn read(clipboard: &gdk::Clipboard) -> Option<Files> {
  if clipboard.formats().contain_mime_type(GNOME)
    && let Some(text) = read_text(clipboard, GNOME).await
    && let Some(files) = from_gnome(&text)
  {
    return Some(files);
  }
  let is_cut = clipboard.formats().contain_mime_type(KDE)
    && read_text(clipboard, KDE).await.as_deref() == Some("1");
  let value = clipboard
    .read_value_future(gdk::FileList::static_type(), glib::Priority::DEFAULT)
    .await
    .ok()?;
  let paths: Vec<_> = value
    .get::<gdk::FileList>()
    .ok()?
    .files()
    .iter()
    .filter_map(FileExt::path)
    .collect();
  (!paths.is_empty()).then_some(Files { paths, is_cut })
}

async fn read_text(clipboard: &gdk::Clipboard, format: &str) -> Option<String> {
  let (stream, _) = clipboard
    .read_future(&[format], glib::Priority::DEFAULT)
    .await
    .ok()?;
  let content = gio::MemoryOutputStream::new_resizable();
  content
    .splice_future(
      &stream,
      gio::OutputStreamSpliceFlags::CLOSE_SOURCE | gio::OutputStreamSpliceFlags::CLOSE_TARGET,
      glib::Priority::DEFAULT,
    )
    .await
    .ok()?;
  String::from_utf8(content.steal_as_bytes().to_vec()).ok()
}

fn to_gnome(files: &Files) -> String {
  let mut text = String::from(if files.is_cut { "cut" } else { "copy" });
  for path in &files.paths {
    text.push('\n');
    text.push_str(&gio::File::for_path(path).uri());
  }
  text
}

fn from_gnome(text: &str) -> Option<Files> {
  let mut lines = text.trim_end_matches('\0').lines();
  let is_cut = match lines.next()? {
    "cut" => true,
    "copy" => false,
    _ => return None,
  };
  let paths: Vec<_> = lines
    .filter_map(|address| gio::File::for_uri(address).path())
    .collect();
  (!paths.is_empty()).then_some(Files { paths, is_cut })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_common_form_keeps_names_and_the_verb() {
    let files = Files {
      paths: vec!["/a/b c\n.txt".into(), "/é".into()],
      is_cut: true,
    };
    let text = to_gnome(&files);
    assert_eq!(text, "cut\nfile:///a/b%20c%0A.txt\nfile:///%C3%A9");
    assert_eq!(from_gnome(&text), Some(files));
    assert_eq!(from_gnome("file:///a"), None);
    assert_eq!(from_gnome("copy"), None);
  }
}
