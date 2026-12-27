//! The name of the drawing that shows a file.
//!
//! Names are those of the freedesktop types, with `-` in place of `/` and `.`:
//! `application/pdf` is drawn by `application-pdf`.

use crate::item::Item;
use argvus_files_core::entry::Link;
use gio::glib::{self, UserDirectory};
use std::path::Path;

/// The drawing of a file that nothing else fits.
pub const UNKNOWN: &str = "unknown";
pub const FOLDER: &str = "folder";

/// Folders with a usual name, in lower case.
const USUAL_FOLDERS: &[(&str, &[&str])] = &[
  ("folder-archive", &["archive", "archives"]),
  ("folder-backup", &["backup", "backups"]),
  ("folder-books", &["books", "ebooks"]),
  (
    "folder-cloud",
    &["cloud", "dropbox", "google drive", "nextcloud", "onedrive"],
  ),
  ("folder-code", &["code", "source", "sources", "src"]),
  ("folder-config", &[".config", "conf", "config", "configs"]),
  ("folder-desktop", &["desktop"]),
  ("folder-development", &["dev", "development", "workspace"]),
  ("folder-documents", &["doc", "docs", "documents"]),
  ("folder-downloads", &["download", "downloads"]),
  ("folder-favorites", &["favorites"]),
  ("folder-fonts", &[".fonts", "fonts"]),
  ("folder-games", &["games"]),
  ("folder-git", &[".git", ".github", "git"]),
  ("folder-logs", &["log", "logs"]),
  ("folder-music", &["audio", "audios", "music"]),
  ("folder-notes", &["notes"]),
  (
    "folder-pictures",
    &["images", "photos", "pictures", "screenshots"],
  ),
  ("folder-projects", &["projects"]),
  ("folder-publicshare", &["public"]),
  ("folder-scripts", &["bin", "scripts"]),
  ("folder-shared", &["shared"]),
  ("folder-temp", &["temp", "tmp"]),
  ("folder-templates", &["templates"]),
  ("folder-videos", &["movies", "videos"]),
];

/// Types known by another name than their drawing.
const OTHER_NAMES: &[(&str, &str)] = &[
  // Extensions whose first type is a rare one.
  (
    "application-vnd-oasis-opendocument-formula-template",
    "font-otf",
  ),
  ("application-x-coff", "model-obj"),
  ("application-x-tiled-tsx", "application-typescript"),
  ("text-vnd-trolltech-linguist", "application-typescript"),
  ("application-java-archive", "package-x-generic"),
  ("application-pkcs7-mime", "application-x-pem-file"),
  ("application-pkix-cert", "application-x-pem-file"),
  (
    "application-vnd-amazon-mobi8-ebook",
    "application-x-mobipocket-ebook",
  ),
  (
    "application-vnd-android-package-archive",
    "package-x-generic",
  ),
  ("application-vnd-dart", "text-x-script"),
  ("application-vnd-flatpak-ref", "application-x-flatpak"),
  ("application-wasm", "application-x-object"),
  (
    "application-x-apple-diskimage",
    "application-x-raw-disk-image",
  ),
  ("application-x-extension-xhtml", "text-html"),
  ("application-x-java", "application-x-object"),
  ("application-x-krita", "image-x-generic"),
  ("application-x-python-bytecode", "application-x-python"),
  ("application-x-qemu-disk", "application-x-raw-disk-image"),
  ("application-x-vdi-disk", "application-x-raw-disk-image"),
  ("application-x-vmdk-disk", "application-x-raw-disk-image"),
  ("text-julia", "text-x-script"),
  ("text-x-cmake", "text-x-makefile"),
  ("text-x-dbus-service", "text-x-systemd-unit"),
  ("text-x-elixir", "text-x-script"),
  ("text-x-erlang", "text-x-script"),
  ("text-x-haskell", "text-x-script"),
  ("text-x-nix", "text-x-config"),
  ("text-x-scala", "text-x-script"),
  ("application-x-zerosize", "application-x-empty"),
  (
    "application-x-ms-dos-executable",
    "application-x-executable",
  ),
  (
    "application-vnd-microsoft-portable-executable",
    "application-x-executable",
  ),
  ("application-x-pie-executable", "application-x-executable"),
  ("application-x-cd-image", "application-x-iso9660-image"),
  ("application-vnd-efi-iso", "application-x-iso9660-image"),
  ("application-vnd-efi-img", "application-x-raw-disk-image"),
  ("application-vnd-sqlite3", "application-x-sqlite3"),
  ("application-vnd-appimage", "application-x-appimage"),
  ("application-vnd-flatpak", "application-x-flatpak"),
  ("application-x-alpm-package", "application-x-pacman-package"),
  ("application-vnd-comicbook+zip", "application-epub+zip"),
  ("application-x-pkcs12", "application-pkcs12"),
  ("application-pgp-keys", "application-x-pem-file"),
  ("application-x-php", "text-x-php"),
  ("application-x-ruby", "text-x-ruby"),
  ("application-x-zip-compressed", "application-zip"),
  ("image-vnd-microsoft-icon", "image-x-icon"),
  ("image-svg+xml-compressed", "image-svg+xml"),
  ("text-x-dsrc", "text-x-csrc"),
  ("text-x-patch", "text-x-diff"),
];

/// The drawings that fit `item`, the best one first.
pub fn names(item: &Item) -> Vec<String> {
  if item.entry.is_folder {
    return vec![folder_name(item).to_owned(), FOLDER.to_owned()];
  }
  if item.entry.link == Link::Broken {
    return vec!["inode-symlink".to_owned(), UNKNOWN.to_owned()];
  }
  let mut names = Vec::new();
  if !gio::content_type_is_unknown(&item.content_type) {
    let exact = drawing_name(&item.content_type);
    names.extend(
      OTHER_NAMES
        .iter()
        .find(|(other, _)| *other == exact)
        .map(|(_, name)| (*name).to_owned()),
    );
    names.push(exact);
    names.extend(gio::content_type_get_generic_icon_name(&item.content_type).map(String::from));
    if gio::content_type_is_a(&item.content_type, "text/plain") {
      names.push("text-x-generic".to_owned());
    }
  }
  names.push(UNKNOWN.to_owned());
  names
}

fn drawing_name(content_type: &str) -> String {
  content_type.to_lowercase().replace(['/', '.'], "-")
}

fn folder_name(item: &Item) -> &'static str {
  let entry = &item.entry;
  if entry.is_locked {
    return "folder-locked";
  }
  if let Some(name) = user_folder(&entry.path) {
    return name;
  }
  let label = entry.label.to_lowercase();
  let usual = USUAL_FOLDERS
    .iter()
    .find(|(_, labels)| labels.contains(&label.as_str()));
  match usual {
    Some((name, _)) => name,
    None if entry.link != Link::None => "folder-link",
    None if entry.is_hidden => "folder-hidden",
    None => FOLDER,
  }
}

/// The folders of the user, which have names in the language of the system.
fn user_folder(path: &Path) -> Option<&'static str> {
  // A folder that is not set up is the home itself.
  if path == glib::home_dir() {
    return Some("folder-home");
  }
  [
    (UserDirectory::Desktop, "folder-desktop"),
    (UserDirectory::Documents, "folder-documents"),
    (UserDirectory::Downloads, "folder-downloads"),
    (UserDirectory::Pictures, "folder-pictures"),
    (UserDirectory::Music, "folder-music"),
    (UserDirectory::Videos, "folder-videos"),
    (UserDirectory::Templates, "folder-templates"),
    (UserDirectory::PublicShare, "folder-publicshare"),
  ]
  .into_iter()
  .find(|(directory, _)| glib::user_special_dir(*directory).is_some_and(|folder| folder == path))
  .map(|(_, name)| name)
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_files_core::entry::Entry;
  use std::fs;
  use std::path::PathBuf;

  fn drawings(tone: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../packaging/archlinux/src/usr/share/argvus/files/icons")
      .join(tone)
  }

  fn has_drawing(name: &str) -> bool {
    ["dark", "light"]
      .iter()
      .all(|tone| drawings(tone).join(format!("{name}.svg")).is_file())
  }

  #[test]
  fn every_name_has_its_drawings() {
    let folders = USUAL_FOLDERS.iter().map(|(name, _)| *name);
    let types = OTHER_NAMES.iter().map(|(_, name)| *name);
    let others = [
      FOLDER,
      UNKNOWN,
      "folder-hidden",
      "folder-home",
      "folder-link",
      "folder-locked",
      "inode-symlink",
      "text-x-generic",
    ];
    for name in folders.chain(types).chain(others) {
      assert!(has_drawing(name), "{name}");
    }
  }

  #[test]
  fn files_have_the_drawing_of_their_type() {
    let folder = tempfile::tempdir().unwrap();
    for (file, expected) in [
      ("a.md", "text-markdown"),
      ("a.txt", "text-plain"),
      ("a.log", "text-x-log"),
      ("a.pdf", "application-pdf"),
      ("a.ods", "application-vnd-oasis-opendocument-spreadsheet"),
      ("a.png", "image-png"),
      ("a.svg", "image-svg+xml"),
      ("a.flac", "audio-flac"),
      ("a.mp4", "video-mp4"),
      ("a.zip", "application-zip"),
      ("a.tar.gz", "application-x-compressed-tar"),
      ("a.py", "text-x-python"),
      ("a.rs", "text-rust"),
      ("a.sh", "text-x-shellscript"),
      ("a.json", "application-json"),
      ("a.toml", "application-toml"),
      ("a.html", "text-html"),
      ("a.css", "text-css"),
      ("a.scss", "text-x-scss"),
      ("a.iso", "application-x-iso9660-image"),
      ("a.ttf", "font-ttf"),
      ("a.ts", "application-typescript"),
      ("a.otf", "font-otf"),
      ("a.xyz9", "text-plain"),
    ] {
      let path = folder.path().join(file);
      fs::write(&path, "x").unwrap();
      let item = Item::describe(Entry::read(path).unwrap());
      let found = names(&item).into_iter().find(|name| has_drawing(name));
      assert_eq!(found.as_deref(), Some(expected), "{file}");
    }
  }

  #[test]
  fn folders_have_the_drawing_of_their_name() {
    let folder = tempfile::tempdir().unwrap();
    for (name, expected) in [
      ("Projects", "folder-projects"),
      (".git", "folder-git"),
      (".cache", "folder-hidden"),
      ("trip", "folder"),
    ] {
      let path = folder.path().join(name);
      fs::create_dir(&path).unwrap();
      let item = Item::describe(Entry::read(path).unwrap());
      assert_eq!(names(&item)[0], expected);
    }
    let link = folder.path().join("other");
    std::os::unix::fs::symlink(folder.path().join("trip"), &link).unwrap();
    let item = Item::describe(Entry::read(link).unwrap());
    assert_eq!(names(&item)[0], "folder-link");
  }
}
