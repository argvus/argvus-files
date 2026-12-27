//! Small images of the files in view, read in the background.

use argvus_files_platform::item::Item;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

/// Images decoded at the same time.
const LARGEST_LOAD: usize = 3;
/// Images kept in memory, to scroll back without reading the files again.
const LARGEST_CACHE: usize = 600;
/// Larger files keep their icon: decoding them would take too long.
const LARGEST_FILE: u64 = 64 * 1024 * 1024;
/// Pixels of the largest image that is decoded. A small file can declare a
/// size that does not fit in memory.
const LARGEST_AREA: i64 = 120_000_000;

/// A picture is known by its file, the time of its last change and its size.
type Key = (PathBuf, Option<SystemTime>, i32);

struct Waiting {
  key: Key,
  picture: glib::WeakRef<gtk::Image>,
}

#[derive(Default)]
pub struct Thumbnails {
  /// `None` for a file that has no image, so it is not read again.
  known: RefCell<HashMap<Key, Option<gdk::Texture>>>,
  /// The last cells bound are the ones in view, so they are read first.
  waiting: RefCell<Vec<Waiting>>,
  running: Cell<usize>,
}

impl Thumbnails {
  /// Shows the image of `item` in `picture`, now or when it is ready.
  pub fn request(self: &Rc<Self>, item: &Item, picture: &gtk::Image, side: i32) {
    let entry = &item.entry;
    if entry.is_folder || entry.size > LARGEST_FILE {
      return;
    }
    let key = (entry.path.clone(), entry.modified, side);
    if let Some(known) = self.known.borrow().get(&key) {
      if let Some(texture) = known {
        picture.set_paintable(Some(texture));
      }
      return;
    }
    self.waiting.borrow_mut().push(Waiting {
      key,
      picture: picture.downgrade(),
    });
    if self.running.get() < LARGEST_LOAD {
      self.running.set(self.running.get() + 1);
      let thumbnails = Rc::clone(self);
      glib::spawn_future_local(async move {
        thumbnails.load_waiting().await;
        thumbnails.running.set(thumbnails.running.get() - 1);
      });
    }
  }

  /// Forgets a cell that went out of view or shows another file now.
  pub fn cancel(&self, picture: &gtk::Image) {
    self.waiting.borrow_mut().retain(|waiting| {
      waiting
        .picture
        .upgrade()
        .is_some_and(|other| other != *picture)
    });
  }

  async fn load_waiting(&self) {
    loop {
      let next = self.waiting.borrow_mut().pop();
      let Some(Waiting { key, picture }) = next else {
        return;
      };
      let (path, side) = (key.0.clone(), key.2);
      // Twice the size stays sharp on scaled screens.
      let texture = gio::spawn_blocking(move || read(&path, side * 2))
        .await
        .unwrap_or_default();
      {
        let mut known = self.known.borrow_mut();
        if known.len() >= LARGEST_CACHE {
          known.clear();
        }
        known.insert(key.clone(), texture.clone());
      }
      // The cell may show another file since then: its widget name tells.
      if let (Some(texture), Some(picture)) = (texture, picture.upgrade())
        && picture.widget_name() == cell_name(&key.0)
      {
        picture.set_paintable(Some(&texture));
      }
    }
  }
}

/// Marks which file a cell shows.
pub fn cell_name(path: &Path) -> glib::GString {
  gio::File::for_path(path).uri()
}

/// The image of a file, no larger than `side`. Call it outside the thread of
/// the window.
pub fn read(path: &Path, side: i32) -> Option<gdk::Texture> {
  let file = shared_thumbnail(path).or_else(|| is_image(path).then(|| path.to_path_buf()))?;
  let (_, width, height) = Pixbuf::file_info(&file)?;
  if i64::from(width) * i64::from(height) > LARGEST_AREA {
    return None;
  }
  let largest = width.max(height).min(side);
  let image = Pixbuf::from_file_at_scale(&file, largest, largest, true).ok()?;
  let image = image.apply_embedded_orientation().unwrap_or(image);
  texture_of(&image)
}

pub fn texture_of(image: &Pixbuf) -> Option<gdk::Texture> {
  let format = if image.has_alpha() {
    gdk::MemoryFormat::R8g8b8a8
  } else {
    gdk::MemoryFormat::R8g8b8
  };
  let texture = gdk::MemoryTexture::new(
    image.width(),
    image.height(),
    format,
    &image.read_pixel_bytes(),
    usize::try_from(image.rowstride()).ok()?,
  );
  Some(texture.upcast())
}

/// The image other applications already made for this file, which also covers
/// videos and documents.
fn shared_thumbnail(path: &Path) -> Option<PathBuf> {
  let info = gio::File::for_path(path)
    .query_info(
      "thumbnail::path,thumbnail::is-valid",
      gio::FileQueryInfoFlags::NONE,
      gio::Cancellable::NONE,
    )
    .ok()?;
  info
    .boolean("thumbnail::is-valid")
    .then(|| info.attribute_byte_string("thumbnail::path"))
    .flatten()
    .map(|path| PathBuf::from(path.as_str()))
}

fn is_image(path: &Path) -> bool {
  let (content_type, _) = gio::content_type_guess(Some(path), None::<&[u8]>);
  gio::content_type_is_mime_type(&content_type, "image/*")
}

#[cfg(test)]
mod tests {
  use super::*;
  use gtk::gdk_pixbuf::Colorspace;

  #[test]
  fn images_are_reduced_and_other_files_have_none() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("wide.png");
    let image = Pixbuf::new(Colorspace::Rgb, false, 8, 400, 100).unwrap();
    image.fill(0xff00_00ff);
    image.savev(&path, "png", &[]).unwrap();
    let texture = read(&path, 100).unwrap();
    assert_eq!((texture.width(), texture.height()), (100, 25));

    let text = folder.path().join("a.txt");
    std::fs::write(&text, "words").unwrap();
    assert!(read(&text, 100).is_none());
    let broken = folder.path().join("broken.png");
    std::fs::write(&broken, "words").unwrap();
    assert!(read(&broken, 100).is_none());
  }
}
