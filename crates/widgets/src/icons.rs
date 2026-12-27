//! The drawings of ARGVUS Files.
//!
//! Files and folders have drawings in color, made for dark and for light
//! themes. The side list and the buttons have symbolic ones, which GTK paints
//! in the color of the text. When a drawing is missing, the icon theme of the
//! system takes its place.

use crate::style::rgb;
use crate::thumbnails::texture_of;
use argvus_files_core::folder_colors::{FolderColor, FolderColors, Rgb, recolor};
use argvus_files_core::operation::Done;
use argvus_files_platform::icon;
use argvus_files_platform::item::Item;
use argvus_theme::Theme;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FOLDER_VARIABLE: &str = "ARGVUS_FILES_ICONS_DIR";
const SYSTEM_FOLDER: &str = "/usr/share/argvus/files/icons";
const SYMBOLIC_SIDE: i32 = 20;
const DEFAULT_ACCENT: Rgb = [0x35, 0x84, 0xe4];

/// A drawing is known by its name, its color and its size in pixels.
type Key = (String, Option<FolderColor>, i32);

pub struct Icons {
  folder: PathBuf,
  accent: Rgb,
  colors: RefCell<FolderColors>,
  /// `None` for a drawing that does not exist, so it is not looked for again.
  known: RefCell<HashMap<Key, Option<gdk::Texture>>>,
}

impl Icons {
  /// Reads the theme and the colors of the folders.
  pub fn load() -> Self {
    let theme = Theme::load();
    Self {
      folder: root().join(if is_light(&theme) { "light" } else { "dark" }),
      accent: rgb(theme.accent).unwrap_or(DEFAULT_ACCENT),
      colors: RefCell::new(FolderColors::load()),
      known: RefCell::default(),
    }
  }

  /// Shows the drawing of `item` in `image`, whose size is `side`.
  pub fn show(&self, item: &Item, image: &gtk::Image, side: i32) {
    let color = item
      .entry
      .is_folder
      .then(|| self.colors.borrow().of(&item.entry.path))
      .flatten();
    let pixels = side * image.scale_factor();
    let drawing = icon::names(item)
      .into_iter()
      .find_map(|name| self.drawing(name, color, pixels));
    match drawing {
      Some(drawing) => image.set_paintable(Some(&drawing)),
      None if item.entry.is_folder => image.set_icon_name(Some("folder-symbolic")),
      None => image.set_from_gicon(&gio::content_type_get_symbolic_icon(&item.content_type)),
    }
  }

  /// Shows a folder without a name in this color.
  pub fn show_sample(&self, color: Option<FolderColor>, image: &gtk::Image, side: i32) {
    let pixels = side * image.scale_factor();
    match self.drawing(icon::FOLDER.to_owned(), color, pixels) {
      Some(drawing) => image.set_paintable(Some(&drawing)),
      None => image.set_icon_name(Some("folder-symbolic")),
    }
  }

  fn drawing(&self, name: String, color: Option<FolderColor>, pixels: i32) -> Option<gdk::Texture> {
    let key = (name, color, pixels);
    if let Some(known) = self.known.borrow().get(&key) {
      return known.clone();
    }
    let drawing = self.draw(&key);
    self.known.borrow_mut().insert(key, drawing.clone());
    drawing
  }

  fn draw(&self, (name, color, pixels): &Key) -> Option<gdk::Texture> {
    let path = self.folder.join(format!("{name}.svg"));
    let mut svg = fs::read_to_string(&path).ok()?;
    if let Some(color) = color {
      svg = recolor(&svg, *color, self.accent);
    }
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(svg));
    let image =
      Pixbuf::from_stream_at_scale(&stream, *pixels, *pixels, true, gio::Cancellable::NONE)
        .inspect_err(|error| log::warn!("{} is not drawn: {error}", path.display()))
        .ok()?;
    texture_of(&image)
  }

  // The colors.

  pub fn general_color(&self) -> Option<FolderColor> {
    self.colors.borrow().general
  }

  /// The color given to this folder alone.
  pub fn own_color(&self, folder: &Path) -> Option<FolderColor> {
    self.colors.borrow().own(folder)
  }

  pub fn set_general_color(&self, color: Option<FolderColor>) -> io::Result<()> {
    self.change(|colors| colors.general = color)
  }

  pub fn give_color(&self, folders: &[PathBuf], color: Option<FolderColor>) -> io::Result<()> {
    self.change(|colors| colors.give(folders, color))
  }

  /// Takes the colors along with folders that went somewhere else.
  pub fn follow(&self, moved: &[Done]) {
    warn_unsaved(self.change(|colors| colors.follow(moved)));
  }

  pub fn forget(&self, gone: &[Done]) {
    warn_unsaved(self.change(|colors| colors.forget(gone)));
  }

  fn change(&self, edit: impl FnOnce(&mut FolderColors)) -> io::Result<()> {
    self.colors.borrow_mut().change(edit)
  }
}

/// The background decides, since the drawings must be clear on it.
fn is_light(theme: &Theme) -> bool {
  rgb(theme.background).map_or(theme.is_light, |[red, green, blue]| {
    let brightness = 299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue);
    brightness > 127_500
  })
}

fn warn_unsaved(result: io::Result<()>) {
  if let Err(error) = result {
    log::warn!("the colors of the folders were not saved: {error}");
  }
}

fn root() -> PathBuf {
  env::var_os(FOLDER_VARIABLE)
    .filter(|value| !value.is_empty())
    .map_or_else(|| PathBuf::from(SYSTEM_FOLDER), PathBuf::from)
}

/// The symbolic drawing with this name, such as `go-up-symbolic`.
pub fn symbolic(name: &str) -> gio::Icon {
  known_symbolic(name).unwrap_or_else(|| gio::ThemedIcon::new(name).upcast())
}

/// The drawing for an icon of the system, such as the one of a device.
pub fn like(icon: gio::Icon) -> gio::Icon {
  icon
    .downcast_ref::<gio::ThemedIcon>()
    .and_then(|themed| themed.names().iter().find_map(|name| known_symbolic(name)))
    .unwrap_or(icon)
}

fn known_symbolic(name: &str) -> Option<gio::Icon> {
  // An icon of a file does not turn around by itself.
  let is_right_to_left = gtk::Widget::default_direction() == gtk::TextDirection::Rtl;
  let name = match name {
    "go-next-symbolic" if is_right_to_left => "go-previous-symbolic",
    "go-previous-symbolic" if is_right_to_left => "go-next-symbolic",
    _ => name,
  };
  let path = root().join("symbolic").join(format!("{name}.svg"));
  path
    .is_file()
    .then(|| gio::FileIcon::new(&gio::File::for_path(path)).upcast())
}

/// An image of a symbolic drawing, at the size its lines are clear.
pub fn symbolic_image(icon: &gio::Icon) -> gtk::Image {
  gtk::Image::builder()
    .gicon(icon)
    .pixel_size(SYMBOLIC_SIDE)
    .build()
}

/// Changes the drawing of a button.
pub fn set_button_icon(button: &gtk::Button, name: &str) {
  button.set_child(Some(&symbolic_image(&symbolic(name))));
}
