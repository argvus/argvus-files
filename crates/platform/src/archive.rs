//! Compressed files, with the `bsdtar` program of libarchive.
//!
//! Names go to the program as separate arguments that start with `./`, so none
//! is read as an option. The program itself refuses to write outside the
//! folder it extracts to.

use argvus_files_core::name;
use argvus_files_core::operation::{Cancel, Done, Progress, Reason, Report, Watcher};
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

const PROGRAM: &str = "bsdtar";
const CANCEL_TIME: Duration = Duration::from_millis(80);

/// The formats offered to compress, by their extension.
pub const FORMATS: &[&str] = &["zip", "tar.zst", "tar.gz", "tar.xz", "7z"];

const ARCHIVE_TYPES: &[&str] = &[
  "application/zip",
  "application/x-tar",
  "application/x-7z-compressed",
  "application/vnd.rar",
  "application/x-rar",
  "application/x-compressed-tar",
  "application/x-bzip-compressed-tar",
  "application/x-bzip2-compressed-tar",
  "application/x-xz-compressed-tar",
  "application/x-zstd-compressed-tar",
  "application/x-lzma-compressed-tar",
  "application/x-lz4-compressed-tar",
  "application/x-cpio",
  "application/vnd.efi.iso",
  "application/x-cd-image",
  "application/x-iso9660-image",
  "application/x-java-archive",
];

pub fn is_archive(content_type: &str) -> bool {
  ARCHIVE_TYPES.contains(&content_type)
}

/// Makes `target` with `sources`, which are all in the same folder.
pub fn compress(
  sources: &[PathBuf],
  target: &Path,
  cancel: &Cancel,
  watcher: &mut dyn Watcher,
) -> Report {
  let mut report = Report::default();
  let (Some(folder), Some(name)) = (
    sources.first().and_then(|path| path.parent()),
    target.file_name(),
  ) else {
    return report;
  };
  show(target, watcher);
  // The program chooses the format by the end of the name.
  let mut temporary = OsString::from(format!(".argvus-{}-", std::process::id()));
  temporary.push(name);
  let temporary = target.with_file_name(temporary);
  let mut command = Command::new(PROGRAM);
  command
    .args(["-a", "-c", "-f"])
    .arg(&temporary)
    .arg("-C")
    .arg(folder)
    .arg("--")
    .args(
      sources
        .iter()
        .filter_map(|path| path.file_name())
        .map(local),
    );
  let result = run(command, cancel).and_then(|()| {
    if target.symlink_metadata().is_ok() {
      return Err(Reason::Exists);
    }
    Ok(fs::rename(&temporary, target)?)
  });
  finish(result, target, target, &mut report, cancel);
  if temporary.symlink_metadata().is_ok() {
    let _ = fs::remove_file(&temporary);
  }
  report
}

/// Takes everything out of `archive`, into `folder`. More than one file goes
/// to a new folder with the name of the archive.
pub fn extract(
  archive: &Path,
  folder: &Path,
  cancel: &Cancel,
  watcher: &mut dyn Watcher,
) -> Report {
  let mut report = Report::default();
  show(archive, watcher);
  let temporary = folder.join(format!(".argvus-{}.extract", std::process::id()));
  let result = fs::create_dir(&temporary)
    .map_err(Reason::from)
    .and_then(|()| {
      let mut command = Command::new(PROGRAM);
      command
        .args(["-x", "-f"])
        .arg(archive)
        .arg("-C")
        .arg(&temporary);
      let result = run(command, cancel).and_then(|()| settle(&temporary, archive, folder));
      if result.is_err() {
        let _ = fs::remove_dir_all(&temporary);
      }
      result
    });
  match result {
    Ok(target) => finish(Ok(()), archive, &target, &mut report, cancel),
    Err(reason) => finish(Err(reason), archive, archive, &mut report, cancel),
  }
  report
}

/// Gives what was extracted its final place.
fn settle(temporary: &Path, archive: &Path, folder: &Path) -> Result<PathBuf, Reason> {
  let is_taken = |name: &std::ffi::OsStr| folder.join(name).symlink_metadata().is_ok();
  let mut items = fs::read_dir(temporary)?.collect::<Result<Vec<_>, _>>()?;
  if let (1, Some(only)) = (items.len(), items.pop()) {
    let target = folder.join(name::unique(&only.file_name(), is_taken));
    fs::rename(only.path(), &target)?;
    fs::remove_dir(temporary)?;
    return Ok(target);
  }
  let target = folder.join(name::unique(&stem(archive), is_taken));
  fs::rename(temporary, &target)?;
  Ok(target)
}

/// The name of an archive without its extension, `.tar` included.
pub fn stem(archive: &Path) -> OsString {
  let stem = archive.file_stem().unwrap_or(archive.as_os_str());
  let path = Path::new(stem);
  match (path.extension(), path.file_stem()) {
    (Some(extension), Some(name)) if extension == "tar" => name.to_owned(),
    _ => stem.to_owned(),
  }
}

fn local(name: &std::ffi::OsStr) -> OsString {
  let mut path = OsString::from("./");
  path.push(name);
  path
}

fn show(path: &Path, watcher: &mut dyn Watcher) {
  watcher.progress(&Progress {
    name: crate::bookmarks::name_of(path),
    ..Progress::default()
  });
}

fn finish(
  result: Result<(), Reason>,
  source: &Path,
  target: &Path,
  report: &mut Report,
  cancel: &Cancel,
) {
  report.is_cancelled = cancel.is_requested();
  match result {
    Ok(()) => report.done.push(Done {
      source: source.to_path_buf(),
      target: target.to_path_buf(),
      has_replaced: false,
    }),
    Err(_) if report.is_cancelled => {}
    Err(reason) => report.fail(source, reason),
  }
}

fn run(mut command: Command, cancel: &Cancel) -> Result<(), Reason> {
  let mut child = command
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::piped())
    .spawn()?;
  // Read aside: a full pipe would stop the program.
  let errors = child.stderr.take().map(|mut errors| {
    thread::spawn(move || {
      let mut text = Vec::new();
      let _ = errors.read_to_end(&mut text);
      String::from_utf8_lossy(&text).into_owned()
    })
  });
  let status = loop {
    if cancel.is_requested() {
      let _ = child.kill();
    }
    if let Some(status) = child.try_wait()? {
      break status;
    }
    thread::sleep(CANCEL_TIME);
  };
  if status.success() {
    return Ok(());
  }
  let text = errors
    .and_then(|reader| reader.join().ok())
    .unwrap_or_default();
  let line = text.lines().next().unwrap_or(PROGRAM);
  Err(Reason::Other(
    line.trim_start_matches("bsdtar: ").trim().to_owned(),
  ))
}

/// Whether the user may run this file as a program.
pub fn is_executable(path: &Path) -> bool {
  fs::metadata(path)
    .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::job::Silent;

  #[test]
  fn an_archive_gives_back_what_went_in() {
    let root = tempfile::tempdir().unwrap();
    let at = |name: &str| root.path().join(name);
    fs::write(at("-rf"), "option").unwrap();
    fs::write(at("@file"), "at").unwrap();
    fs::create_dir(at("dir")).unwrap();
    fs::write(at("dir/a b"), "words").unwrap();
    for format in ["zip", "tar.zst"] {
      let target = at(&format!("pack.{format}"));
      let sources = [at("-rf"), at("@file"), at("dir")];
      let report = compress(&sources, &target, &Cancel::default(), &mut Silent);
      assert_eq!(report.failures, []);
      let report = extract(&target, root.path(), &Cancel::default(), &mut Silent);
      let folder = &report.done[0].target;
      assert_eq!(fs::read_to_string(folder.join("-rf")).unwrap(), "option");
      assert_eq!(fs::read_to_string(folder.join("@file")).unwrap(), "at");
      assert_eq!(fs::read_to_string(folder.join("dir/a b")).unwrap(), "words");
    }
    assert!(at("pack").is_dir() && at("pack (1)").is_dir());
    let left = |path: &Path| crate::bookmarks::name_of(path).starts_with(".argvus");
    assert!(
      !fs::read_dir(root.path())
        .unwrap()
        .any(|item| left(&item.unwrap().path()))
    );
  }

  #[test]
  fn one_file_is_not_put_in_a_new_folder_and_nothing_is_replaced() {
    let root = tempfile::tempdir().unwrap();
    let at = |name: &str| root.path().join(name);
    fs::write(at("a.txt"), "a").unwrap();
    let target = at("a.tar.gz");
    compress(&[at("a.txt")], &target, &Cancel::default(), &mut Silent);
    let again = compress(&[at("a.txt")], &target, &Cancel::default(), &mut Silent);
    assert_eq!(again.failures[0].reason, Reason::Exists);
    let report = extract(&target, root.path(), &Cancel::default(), &mut Silent);
    assert_eq!(report.done[0].target, at("a (1).txt"));
  }

  #[test]
  fn a_broken_archive_leaves_nothing() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("bad.zip");
    fs::write(&path, "not an archive").unwrap();
    let report = extract(&path, root.path(), &Cancel::default(), &mut Silent);
    assert!(matches!(report.failures[0].reason, Reason::Other(_)));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    assert_eq!(stem(Path::new("/x/a.b.tar.zst")), "a.b");
    assert_eq!(stem(Path::new("/x/a.b.zip")), "a.b");
  }
}
