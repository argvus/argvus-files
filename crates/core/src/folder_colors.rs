//! The colors the user gives to folders, kept in
//! `$XDG_STATE_HOME/argvus/files/folder-colors.toml`.

use crate::operation::Done;
use crate::state_file;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

const FILE: &str = "folder-colors.toml";
/// Tones of a drawing, from the lightest to the darkest.
pub const TONES: usize = 5;
/// Position of the tone that gives a color its name.
const MIDDLE: usize = 2;

pub type Rgb = [u8; 3];
pub type Tones = [Rgb; TONES];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FolderColor {
  /// The accent of the ARGVUS theme.
  Theme,
  Blue,
  Cyan,
  Green,
  Yellow,
  Orange,
  Red,
  Pink,
  Purple,
  Brown,
  Gray,
}

impl FolderColor {
  /// In the order they are offered.
  pub const ALL: [Self; 11] = [
    Self::Theme,
    Self::Blue,
    Self::Cyan,
    Self::Green,
    Self::Yellow,
    Self::Orange,
    Self::Red,
    Self::Pink,
    Self::Purple,
    Self::Brown,
    Self::Gray,
  ];

  /// i18n key of its name.
  pub fn label(self) -> &'static str {
    match self {
      Self::Theme => "color.theme",
      Self::Blue => "color.blue",
      Self::Cyan => "color.cyan",
      Self::Green => "color.green",
      Self::Yellow => "color.yellow",
      Self::Orange => "color.orange",
      Self::Red => "color.red",
      Self::Pink => "color.pink",
      Self::Purple => "color.purple",
      Self::Brown => "color.brown",
      Self::Gray => "color.gray",
    }
  }

  /// The tones of the color. `accent` is the one of the theme.
  pub fn tones(self, accent: Rgb) -> Tones {
    match self {
      Self::Theme => tones_of(accent),
      Self::Blue => tones([0x99c1f1, 0x62a0ea, 0x3584e4, 0x1a5fb4, 0x143d70]),
      Self::Cyan => tones([0xa5e5e6, 0x67d6d9, 0x23a7b0, 0x137c85, 0x12474e]),
      Self::Green => tones([0x8ff0a4, 0x57e389, 0x33d17a, 0x26a269, 0x155c3b]),
      Self::Yellow => tones([0xf9f06b, 0xf8e45c, 0xf5c211, 0xc88809, 0x745006]),
      Self::Orange => tones([0xffbe6f, 0xffa348, 0xff7800, 0xc64600, 0x81330d]),
      Self::Red => tones([0xf6b0ae, 0xf36d70, 0xe01b24, 0xa51d2d, 0x701825]),
      Self::Pink => tones([0xffc1dc, 0xf591bb, 0xd95493, 0xa5366a, 0x632441]),
      Self::Purple => tones([0xdc8add, 0xc061cb, 0x9141ac, 0x613583, 0x48245e]),
      Self::Brown => tones([0xdcbb9f, 0xc29370, 0x986a44, 0x865e3c, 0x63452c]),
      Self::Gray => tones([0xdeddda, 0xc0bfbc, 0x9a9996, 0x77767b, 0x47424f]),
    }
  }

  /// The color a folder was drawn in.
  fn of_drawing(svg: &str) -> Option<Self> {
    Self::ALL.into_iter().skip(1).find(|color| {
      let tones = color.tones([0; 3]);
      [tones[MIDDLE], tones[MIDDLE + 1]]
        .iter()
        .all(|tone| svg.contains(&hex(*tone)))
    })
  }
}

/// The drawing of a folder in another color.
pub fn recolor(svg: &str, color: FolderColor, accent: Rgb) -> String {
  let Some(drawn) = FolderColor::of_drawing(svg).filter(|drawn| *drawn != color) else {
    return svg.to_owned();
  };
  let from = drawn.tones(accent).map(hex);
  let to = color.tones(accent).map(hex);
  let mut recolored = String::with_capacity(svg.len());
  let mut rest = svg;
  // One pass: a new tone may be equal to an old one that comes later.
  while let Some(start) = rest.find('#') {
    recolored.push_str(&rest[..start]);
    rest = &rest[start..];
    let tone = from.iter().position(|tone| rest.starts_with(tone.as_str()));
    let (written, length) = tone.map_or(("#", 1), |tone| (to[tone].as_str(), to[tone].len()));
    recolored.push_str(written);
    rest = &rest[length..];
  }
  recolored.push_str(rest);
  recolored
}

fn hex([red, green, blue]: Rgb) -> String {
  format!("#{red:02x}{green:02x}{blue:02x}")
}

fn tones(values: [u32; TONES]) -> Tones {
  values.map(|value| {
    let [_, red, green, blue] = value.to_be_bytes();
    [red, green, blue]
  })
}

/// Lighter and darker tones of any color, as far apart as the drawn ones.
fn tones_of(color: Rgb) -> Tones {
  const WHITE: Rgb = [255; 3];
  const BLACK: Rgb = [0; 3];
  [
    mix(color, WHITE, 50),
    mix(color, WHITE, 22),
    color,
    mix(color, BLACK, 28),
    mix(color, BLACK, 55),
  ]
}

fn mix(color: Rgb, other: Rgb, percent: u16) -> Rgb {
  std::array::from_fn(|channel| {
    let mixed = u16::from(color[channel]) * (100 - percent) + u16::from(other[channel]) * percent;
    u8::try_from(mixed / 100).unwrap_or(u8::MAX)
  })
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderColors {
  /// For every folder without its own. `None` keeps the drawn colors.
  pub general: Option<FolderColor>,
  // A table goes after the plain values in TOML, whose keys are texts.
  folders: BTreeMap<String, FolderColor>,
}

impl FolderColors {
  pub fn load() -> Self {
    state_file::load(FILE)
  }

  /// Changes the saved colors and keeps them here. They are read again first:
  /// another window may have changed them.
  pub fn change(&mut self, edit: impl FnOnce(&mut Self)) -> io::Result<()> {
    let saved = Self::load();
    *self = saved.clone();
    edit(self);
    if *self == saved {
      Ok(())
    } else {
      state_file::save(FILE, self)
    }
  }

  /// `None` keeps the color the folder is drawn in.
  pub fn of(&self, folder: &Path) -> Option<FolderColor> {
    self.own(folder).or(self.general)
  }

  /// The color given to this folder alone.
  pub fn own(&self, folder: &Path) -> Option<FolderColor> {
    folder
      .to_str()
      .and_then(|folder| self.folders.get(folder))
      .copied()
  }

  /// `None` takes the color back. A name that is not UTF-8 cannot be kept.
  pub fn give(&mut self, folders: &[PathBuf], color: Option<FolderColor>) {
    for folder in folders.iter().filter_map(|folder| folder.to_str()) {
      match color {
        Some(color) => self.folders.insert(folder.to_owned(), color),
        None => self.folders.remove(folder),
      };
    }
  }

  /// Takes the colors along with folders that went somewhere else.
  pub fn follow(&mut self, moved: &[Done]) {
    let mut taken = Vec::new();
    self.folders.retain(|folder, color| {
      let new = moved
        .iter()
        // The deepest one: a folder and one inside it may both have moved.
        .filter_map(|step| {
          let below = Path::new(folder).strip_prefix(&step.source).ok()?;
          Some((step.source.components().count(), step.target.join(below)))
        })
        .max_by_key(|(depth, _)| *depth);
      let Some((_, target)) = new else {
        return true;
      };
      // `join` with nothing leaves a slash at the end.
      let target: PathBuf = target.components().collect();
      taken.extend(target.to_str().map(|target| (target.to_owned(), *color)));
      false
    });
    self.folders.extend(taken);
  }

  /// Forgets folders that do not exist any more, and what they held.
  pub fn forget(&mut self, gone: &[Done]) {
    self.folders.retain(|folder, _| {
      !gone
        .iter()
        .any(|step| Path::new(folder).starts_with(&step.source))
    });
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn step(source: &str, target: &str) -> Done {
    Done {
      source: source.into(),
      target: target.into(),
      has_replaced: false,
    }
  }

  fn colored(folders: &[(&str, FolderColor)]) -> FolderColors {
    let mut colors = FolderColors::default();
    for (folder, color) in folders {
      colors.give(&[folder.into()], Some(*color));
    }
    colors
  }

  #[test]
  fn a_folder_uses_its_own_color_then_the_general_one() {
    let mut colors = colored(&[("/a", FolderColor::Red)]);
    assert_eq!(colors.of(Path::new("/a")), Some(FolderColor::Red));
    assert_eq!(colors.of(Path::new("/b")), None);
    colors.general = Some(FolderColor::Green);
    assert_eq!(colors.of(Path::new("/a")), Some(FolderColor::Red));
    assert_eq!(colors.of(Path::new("/b")), Some(FolderColor::Green));
    colors.give(&["/a".into()], None);
    assert_eq!(colors.of(Path::new("/a")), Some(FolderColor::Green));
  }

  #[test]
  fn colors_follow_folders_and_what_they_hold() {
    let mut colors = colored(&[
      ("/a", FolderColor::Red),
      ("/a/b", FolderColor::Blue),
      ("/ab", FolderColor::Pink),
    ]);
    colors.follow(&[step("/a", "/new/c")]);
    let expected = [
      ("/new/c", FolderColor::Red),
      ("/new/c/b", FolderColor::Blue),
      ("/ab", FolderColor::Pink),
    ];
    assert_eq!(colors, colored(&expected));
    // Two folders that change their names with each other.
    colors.follow(&[step("/new/c", "/ab"), step("/ab", "/new/c")]);
    assert_eq!(colors.own(Path::new("/ab")), Some(FolderColor::Red));
    assert_eq!(colors.own(Path::new("/new/c")), Some(FolderColor::Pink));
    colors.forget(&[step("/ab", "/ab")]);
    assert_eq!(colors, colored(&[("/new/c", FolderColor::Pink)]));
  }

  #[test]
  fn the_file_keeps_every_color() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("folder-colors.toml");
    let mut colors = colored(&[("/com \"aspas\" e = sinal", FolderColor::Theme)]);
    for color in FolderColor::ALL {
      colors.general = Some(color);
      state_file::write(&path, &colors).unwrap();
      assert_eq!(state_file::read::<FolderColors>(&path), colors);
    }
  }

  #[test]
  fn recoloring_replaces_every_tone_and_nothing_else() {
    let drawing = |color: FolderColor| {
      let tones = color.tones([0; 3]).map(hex).join(" ");
      format!("{tones} #fff url(#front) {tones}")
    };
    let accent = [0x1a, 0x5f, 0xb4];
    let blue = drawing(FolderColor::Blue);
    assert_eq!(
      recolor(&blue, FolderColor::Red, accent),
      drawing(FolderColor::Red)
    );
    assert_eq!(recolor(&blue, FolderColor::Blue, accent), blue);
    // The accent is one of the tones that are replaced.
    let themed = recolor(&blue, FolderColor::Theme, accent);
    let expected = tones_of(accent).map(hex).join(" ");
    assert_eq!(themed, format!("{expected} #fff url(#front) {expected}"));
  }

  #[test]
  fn every_drawn_folder_takes_every_color() {
    let drawings = Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../packaging/archlinux/src/usr/share/argvus/files/icons");
    for tone in ["dark", "light"] {
      let folders = std::fs::read_dir(drawings.join(tone))
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|path| {
          path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("folder")
        });
      for path in folders {
        let svg = std::fs::read_to_string(&path).unwrap();
        let drawn = FolderColor::of_drawing(&svg).unwrap();
        for color in FolderColor::ALL.into_iter().filter(|color| *color != drawn) {
          let recolored = recolor(&svg, color, [0x12, 0x34, 0x56]);
          let is_left = |tone: &Rgb| recolored.contains(&hex(*tone));
          assert!(
            !drawn.tones([0; 3]).iter().any(is_left),
            "{}",
            path.display()
          );
        }
      }
    }
  }
}
