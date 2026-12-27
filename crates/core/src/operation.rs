//! Copying, moving and deleting files.
//!
//! Everything here blocks, so it runs outside the thread of a window. The
//! caller follows the work, and answers conflicts, through [`Watcher`].
//!
//! Rules the rest of the program relies on:
//!
//! - a file is never replaced without [`Answer::Replace`];
//! - a copy is written under a temporary name and appears only when complete;
//! - a move to another disk removes a file only after its copy was stored;
//! - links are copied, moved and deleted as links, never followed.

use crate::name;
use rustix::fs::{CWD, RenameFlags, XattrFlags};
use rustix::io::Errno;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, FileTimes, Metadata, OpenOptions, Permissions};
use std::io::{self, Read};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Bytes copied between two looks at the cancel request.
const CHUNK: u64 = 4 * 1024 * 1024;
/// The permission bits that are copied; special ones, such as setuid, are not.
const COPIED_MODE: u32 = 0o777;

/// Asks a running operation to stop.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
  pub fn request(&self) {
    self.0.store(true, Ordering::Relaxed);
  }

  pub fn is_requested(&self) -> bool {
    self.0.load(Ordering::Relaxed)
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
  Copy,
  Move,
  /// Makes links that point at the files.
  Link,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progress {
  pub files: u64,
  pub total_files: u64,
  pub bytes: u64,
  pub total_bytes: u64,
  /// The file being worked on.
  pub name: String,
}

impl Progress {
  /// From 0 to 1; `None` before the total is known.
  pub fn fraction(&self) -> Option<f64> {
    let (done, total) = if self.total_bytes > 0 {
      (self.bytes, self.total_bytes)
    } else {
      (self.files, self.total_files)
    };
    // The precision lost in huge sizes does not show in a progress bar.
    #[expect(clippy::cast_precision_loss)]
    (total > 0).then(|| (done as f64 / total as f64).clamp(0.0, 1.0))
  }
}

/// A name that is already taken in the destination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
  pub source: PathBuf,
  pub target: PathBuf,
  /// Both are folders: replacing puts the content of one inside the other.
  pub is_merge: bool,
  /// A folder never takes the place of a file, nor a file that of a folder.
  pub can_replace: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
  Replace,
  Skip,
  /// Keeps both, with a number in the new name.
  Rename,
  Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
  pub answer: Answer,
  pub for_all: bool,
}

/// Follows an operation.
pub trait Watcher {
  fn progress(&mut self, progress: &Progress);
  /// Called with the operation stopped until it returns.
  fn conflict(&mut self, conflict: &Conflict) -> Decision;
}

/// Why a file was left as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
  /// A folder cannot go inside itself.
  IntoItself,
  SameFile,
  /// A device, a socket or a pipe.
  Special,
  Exists,
  NoPermission,
  NoSpace,
  ReadOnly,
  Missing,
  NoTrash,
  Other(String),
}

impl From<io::Error> for Reason {
  fn from(error: io::Error) -> Self {
    match error.kind() {
      io::ErrorKind::AlreadyExists => Self::Exists,
      io::ErrorKind::PermissionDenied => Self::NoPermission,
      io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::NoSpace,
      io::ErrorKind::ReadOnlyFilesystem => Self::ReadOnly,
      io::ErrorKind::NotFound => Self::Missing,
      _ => Self::Other(error.to_string()),
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
  pub path: PathBuf,
  pub reason: Reason,
}

/// One complete step, which can be undone when it replaced nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
  pub source: PathBuf,
  pub target: PathBuf,
  pub has_replaced: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
  pub done: Vec<Done>,
  pub skipped: usize,
  pub failures: Vec<Failure>,
  pub is_cancelled: bool,
}

impl Report {
  pub fn fail(&mut self, path: &Path, reason: Reason) {
    self.failures.push(Failure {
      path: path.to_path_buf(),
      reason,
    });
  }
}

/// How much some files hold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Content {
  pub files: u64,
  pub folders: u64,
  pub bytes: u64,
}

/// Counts everything in `paths`, folders included. Unreadable ones are left out.
pub fn measure(paths: &[PathBuf], cancel: &Cancel) -> Content {
  let mut content = Content::default();
  let mut waiting = paths.to_vec();
  while let Some(path) = waiting.pop() {
    if cancel.is_requested() {
      break;
    }
    let Ok(metadata) = fs::symlink_metadata(&path) else {
      continue;
    };
    if metadata.is_dir() {
      content.folders += 1;
      if let Ok(items) = fs::read_dir(&path) {
        waiting.extend(items.filter_map(Result::ok).map(|item| item.path()));
      }
    } else {
      content.files += 1;
      if metadata.is_file() {
        content.bytes += metadata.len();
      }
    }
  }
  content
}

/// Copies, moves or links `sources` into `folder`.
///
/// A copy in the folder of its source gets a new name, and a move there does
/// nothing.
pub fn transfer(
  kind: Transfer,
  sources: &[PathBuf],
  folder: &Path,
  cancel: &Cancel,
  watcher: &mut dyn Watcher,
) -> Report {
  let mut work = Work::new(kind, cancel, watcher);
  if let Err(error) = work.prepare(sources, folder) {
    work.report.fail(folder, error);
    return work.report;
  }
  for source in sources {
    if work.is_cancelled() {
      break;
    }
    work.add(source, folder);
  }
  work.report.is_cancelled = cancel.is_requested();
  work.report
}

/// Moves each file to an exact path, without replacing anything: the way back
/// of a move, or a change of name.
pub fn move_exactly(steps: &[(PathBuf, PathBuf)], cancel: &Cancel) -> Report {
  struct Refuse;
  impl Watcher for Refuse {
    fn progress(&mut self, _: &Progress) {}
    fn conflict(&mut self, _: &Conflict) -> Decision {
      Decision {
        answer: Answer::Skip,
        for_all: true,
      }
    }
  }
  let mut refuse = Refuse;
  let mut work = Work::new(Transfer::Move, cancel, &mut refuse);
  for (source, target) in steps {
    if work.is_cancelled() {
      break;
    }
    if fs::symlink_metadata(target).is_ok() {
      work.report.fail(source, Reason::Exists);
    } else {
      work.place(source, target.clone());
    }
  }
  work.report.is_cancelled = cancel.is_requested();
  work.report
}

/// Deletes files for good, folders with everything in them.
pub fn delete(paths: &[PathBuf], cancel: &Cancel, watcher: &mut dyn Watcher) -> Report {
  let mut report = Report::default();
  let content = measure(paths, cancel);
  let mut progress = Progress {
    total_files: content.files + content.folders,
    ..Progress::default()
  };
  for path in paths {
    if cancel.is_requested() {
      break;
    }
    progress.name = label(path);
    watcher.progress(&progress);
    if remove(path, cancel, &mut progress, watcher, &mut report) {
      report.done.push(Done {
        source: path.clone(),
        target: path.clone(),
        has_replaced: false,
      });
    }
  }
  report.is_cancelled = cancel.is_requested();
  report
}

/// Returns whether nothing of `path` is left.
fn remove(
  path: &Path,
  cancel: &Cancel,
  progress: &mut Progress,
  watcher: &mut dyn Watcher,
  report: &mut Report,
) -> bool {
  if cancel.is_requested() {
    return false;
  }
  let removed = fs::symlink_metadata(path).and_then(|metadata| {
    if !metadata.is_dir() {
      return fs::remove_file(path).map(|()| true);
    }
    let mut is_empty = true;
    for item in fs::read_dir(path)? {
      is_empty &= remove(&item?.path(), cancel, progress, watcher, report);
    }
    // What was left inside already says why.
    if is_empty {
      fs::remove_dir(path)?;
    }
    Ok(is_empty)
  });
  match removed {
    Ok(is_removed) => {
      progress.files += u64::from(is_removed);
      watcher.progress(progress);
      is_removed
    }
    Err(error) => {
      report.fail(path, error.into());
      false
    }
  }
}

pub fn create_folder(path: &Path) -> Result<(), Reason> {
  fs::create_dir(path).map_err(Reason::from)
}

pub fn create_file(path: &Path) -> Result<(), Reason> {
  File::create_new(path).map(drop).map_err(Reason::from)
}

/// Gives a file another name in its folder and returns the new path.
pub fn rename(path: &Path, name: &OsStr) -> Result<PathBuf, Reason> {
  let target = path.with_file_name(name);
  if target != path {
    publish(path, &target, false)?;
  }
  Ok(target)
}

/// Bytes free for the user in the disk of `path`; `None` when it does not say.
pub fn free_space(path: &Path) -> Option<u64> {
  let space = rustix::fs::statvfs(path).ok()?;
  (space.f_blocks > 0).then(|| space.f_bavail.saturating_mul(space.f_frsize))
}

struct Work<'a> {
  kind: Transfer,
  cancel: &'a Cancel,
  watcher: &'a mut dyn Watcher,
  progress: Progress,
  /// The answer the user gave for every other conflict.
  always: Option<Answer>,
  report: Report,
}

impl<'a> Work<'a> {
  fn new(kind: Transfer, cancel: &'a Cancel, watcher: &'a mut dyn Watcher) -> Self {
    Self {
      kind,
      cancel,
      watcher,
      progress: Progress::default(),
      always: None,
      report: Report::default(),
    }
  }

  fn is_cancelled(&self) -> bool {
    self.cancel.is_requested()
  }

  /// Finds the size of the work, and refuses one that does not fit.
  fn prepare(&mut self, sources: &[PathBuf], folder: &Path) -> Result<(), Reason> {
    let destination = fs::metadata(folder)?;
    let on_other_disk: Vec<PathBuf> = sources
      .iter()
      .filter(|source| {
        fs::symlink_metadata(source).is_ok_and(|metadata| metadata.dev() != destination.dev())
      })
      .cloned()
      .collect();
    let copied = match self.kind {
      Transfer::Copy => sources,
      Transfer::Move if !on_other_disk.is_empty() => sources,
      _ => {
        self.progress.total_files = sources.len() as u64;
        return Ok(());
      }
    };
    let content = measure(copied, self.cancel);
    self.progress.total_files = content.files;
    self.progress.total_bytes = content.bytes;
    // A copy in the same disk may share its blocks, so only others are refused.
    if on_other_disk.len() == sources.len()
      && free_space(folder).is_some_and(|free| free < content.bytes)
    {
      return Err(Reason::NoSpace);
    }
    Ok(())
  }

  fn add(&mut self, source: &Path, folder: &Path) {
    let Some(name) = source.file_name() else {
      self.report.fail(source, Reason::IntoItself);
      return;
    };
    let is_folder = fs::symlink_metadata(source).is_ok_and(|metadata| metadata.is_dir());
    if is_folder && self.kind != Transfer::Link && is_inside(folder, source) {
      self.report.fail(source, Reason::IntoItself);
      return;
    }
    let mut target = folder.join(name);
    let is_same_folder = source
      .parent()
      .is_some_and(|parent| is_same_place(parent, folder));
    if is_same_folder {
      if self.kind == Transfer::Move {
        return;
      }
      target = free_path(&target);
    }
    self.place(source, target);
  }

  /// Puts `source` at `target`. Returns whether all of it went there.
  fn place(&mut self, source: &Path, mut target: PathBuf) -> bool {
    if self.is_cancelled() {
      return false;
    }
    self.progress.name = label(source);
    self.watcher.progress(&self.progress);
    let metadata = match fs::symlink_metadata(source) {
      Ok(metadata) => metadata,
      Err(error) => {
        self.report.fail(source, error.into());
        return false;
      }
    };
    let mut has_replaced = false;
    loop {
      if let Ok(other) = fs::symlink_metadata(&target) {
        if (other.dev(), other.ino()) == (metadata.dev(), metadata.ino()) {
          self.report.fail(source, Reason::SameFile);
          return false;
        }
        let is_merge = metadata.is_dir() && other.is_dir() && self.kind != Transfer::Link;
        let can_replace = is_merge || !(metadata.is_dir() || other.is_dir());
        let conflict = Conflict {
          source: source.to_path_buf(),
          target: target.clone(),
          is_merge,
          can_replace,
        };
        match self.decide(&conflict) {
          Answer::Replace if is_merge => return self.merge(source, &target),
          Answer::Replace => has_replaced = true,
          Answer::Skip => {
            self.report.skipped += 1;
            return false;
          }
          Answer::Rename => {
            target = free_path(&target);
            continue;
          }
          Answer::Cancel => {
            self.cancel.request();
            return false;
          }
        }
      }
      return match self.write(source, &metadata, &target, has_replaced) {
        // Another program took the name in the meantime.
        Err(Reason::Exists) if !has_replaced => continue,
        Err(reason) => {
          if !self.is_cancelled() {
            self.report.fail(source, reason);
          }
          false
        }
        Ok(is_whole) => {
          if is_whole {
            self.report.done.push(Done {
              source: source.to_path_buf(),
              target,
              has_replaced,
            });
          }
          is_whole
        }
      };
    }
  }

  fn decide(&mut self, conflict: &Conflict) -> Answer {
    if let Some(answer) = self.always
      && (answer != Answer::Replace || conflict.can_replace)
    {
      return answer;
    }
    let decision = self.watcher.conflict(conflict);
    if decision.for_all {
      self.always = Some(decision.answer);
    }
    if decision.answer == Answer::Replace && !conflict.can_replace {
      return Answer::Skip;
    }
    decision.answer
  }

  /// Puts what a folder holds inside one that exists.
  fn merge(&mut self, source: &Path, target: &Path) -> bool {
    let is_whole = self.each_child(source, target);
    // Only an empty folder can be removed, so nothing that stayed is lost.
    if self.kind == Transfer::Move && is_whole {
      let _ = fs::remove_dir(source);
    }
    is_whole
  }

  fn each_child(&mut self, source: &Path, target: &Path) -> bool {
    let items = match fs::read_dir(source).and_then(Iterator::collect::<io::Result<Vec<_>>>) {
      Ok(items) => items,
      Err(error) => {
        self.report.fail(source, error.into());
        return false;
      }
    };
    let mut is_whole = true;
    for item in items {
      is_whole &= self.place(&item.path(), target.join(item.file_name()));
    }
    is_whole
  }

  /// Returns whether everything inside `source` was written too.
  fn write(
    &mut self,
    source: &Path,
    metadata: &Metadata,
    target: &Path,
    replace: bool,
  ) -> Result<bool, Reason> {
    match self.kind {
      Transfer::Link => {
        let original = std::path::absolute(source)?;
        self.write_new(target, replace, |temporary| symlink(&original, temporary))?;
        self.progress.files += 1;
        return Ok(true);
      }
      Transfer::Move => match publish(source, target, replace) {
        Ok(()) => {
          self.progress.files += 1;
          return Ok(true);
        }
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {}
        Err(error) => return Err(error.into()),
      },
      Transfer::Copy => {}
    }
    let kind = metadata.file_type();
    if kind.is_dir() {
      return self.write_folder(source, metadata, target);
    }
    if kind.is_symlink() {
      let original = fs::read_link(source)?;
      self.write_new(target, replace, |temporary| symlink(&original, temporary))?;
    } else if kind.is_file() {
      self.write_file(source, target, replace)?;
    } else {
      return Err(Reason::Special);
    }
    if self.kind == Transfer::Move {
      // The copy is stored. A source that changed since then is kept.
      let now = fs::symlink_metadata(source)?;
      if (now.len(), now.mtime(), now.mtime_nsec())
        != (metadata.len(), metadata.mtime(), metadata.mtime_nsec())
      {
        return Err(Reason::Other("the file changed during the copy".into()));
      }
      fs::remove_file(source)?;
    }
    self.progress.files += 1;
    self.watcher.progress(&self.progress);
    Ok(true)
  }

  fn write_folder(
    &mut self,
    source: &Path,
    metadata: &Metadata,
    target: &Path,
  ) -> Result<bool, Reason> {
    fs::create_dir(target)?;
    // The children are steps of this one: only the folder is reported.
    let before = self.report.done.len();
    let is_whole = self.each_child(source, target);
    if is_whole {
      self.report.done.truncate(before);
    }
    // After the content, which a read-only folder would refuse.
    keep_metadata(&File::open(target)?, metadata);
    if self.kind == Transfer::Move && is_whole {
      fs::remove_dir(source)?;
    }
    Ok(is_whole)
  }

  fn write_file(&mut self, source: &Path, target: &Path, replace: bool) -> Result<(), Reason> {
    let input = File::open(source)?;
    let metadata = input.metadata()?;
    let cancel = self.cancel;
    let is_move = self.kind == Transfer::Move;
    let (progress, watcher) = (&mut self.progress, &mut *self.watcher);
    write_new(target, replace, |temporary| {
      let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(temporary)?;
      loop {
        if cancel.is_requested() {
          return Err(io::ErrorKind::Interrupted.into());
        }
        // The kernel copies or shares the blocks when it can.
        let copied = io::copy(&mut (&input).take(CHUNK), &mut output)?;
        if copied == 0 {
          break;
        }
        progress.bytes += copied;
        watcher.progress(progress);
      }
      copy_attributes(&input, &output);
      keep_metadata(&output, &metadata);
      if is_move {
        output.sync_all()?;
      }
      Ok(())
    })
  }

  fn write_new(
    &self,
    target: &Path,
    replace: bool,
    make: impl FnOnce(&Path) -> io::Result<()>,
  ) -> Result<(), Reason> {
    write_new(target, replace, make)
  }
}

/// Makes a file under a temporary name and gives it the final one when ready.
fn write_new(
  target: &Path,
  replace: bool,
  make: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), Reason> {
  let temporary = temporary_path(target);
  let result = make(&temporary).and_then(|()| publish(&temporary, target, replace));
  if result.is_err() {
    let _ = fs::remove_file(&temporary);
  }
  result.map_err(Reason::from)
}

fn temporary_path(target: &Path) -> PathBuf {
  static COUNT: AtomicU64 = AtomicU64::new(0);
  let number = COUNT.fetch_add(1, Ordering::Relaxed);
  target.with_file_name(format!(".argvus-{}-{number}.part", std::process::id()))
}

/// Renames a file; without `replace`, the kernel refuses a name that is taken.
pub(crate) fn publish(source: &Path, target: &Path, replace: bool) -> io::Result<()> {
  if replace {
    return fs::rename(source, target);
  }
  match rustix::fs::renameat_with(CWD, source, CWD, target, RenameFlags::NOREPLACE) {
    // Some file systems cannot refuse by themselves.
    Err(Errno::INVAL | Errno::NOSYS | Errno::OPNOTSUPP) => {
      if fs::symlink_metadata(target).is_ok() {
        return Err(io::ErrorKind::AlreadyExists.into());
      }
      fs::rename(source, target)
    }
    result => result.map_err(io::Error::from),
  }
}

/// Dates and permissions, as far as the destination accepts them.
fn keep_metadata(output: &File, metadata: &Metadata) {
  let mode = Permissions::from_mode(metadata.mode() & COPIED_MODE);
  if let Err(error) = output.set_permissions(mode) {
    log::info!("the permissions were not kept: {error}");
  }
  let mut times = FileTimes::new();
  if let Ok(time) = metadata.modified() {
    times = times.set_modified(time);
  }
  if let Ok(time) = metadata.accessed() {
    times = times.set_accessed(time);
  }
  if let Err(error) = output.set_times(times) {
    log::info!("the dates were not kept: {error}");
  }
}

/// Copies the attributes applications add to files (`user.*`).
fn copy_attributes(input: &File, output: &File) {
  const LARGEST: usize = 64 * 1024;
  let mut names = vec![0_u8; LARGEST];
  let Ok(length) = rustix::fs::flistxattr(input, &mut names[..]) else {
    return;
  };
  let mut value = vec![0_u8; LARGEST];
  for name in names[..length].split(|byte| *byte == 0) {
    if name.starts_with(b"user.")
      && let Ok(length) = rustix::fs::fgetxattr(input, name, &mut value[..])
    {
      let _ = rustix::fs::fsetxattr(output, name, &value[..length], XattrFlags::empty());
    }
  }
}

/// The path itself, or one with a number that nobody uses.
fn free_path(path: &Path) -> PathBuf {
  let name = path.file_name().unwrap_or_default();
  path.with_file_name(name::unique(name, |name: &OsStr| {
    fs::symlink_metadata(path.with_file_name(name)).is_ok()
  }))
}

fn is_same_place(left: &Path, right: &Path) -> bool {
  match (left.canonicalize(), right.canonicalize()) {
    (Ok(left), Ok(right)) => left == right,
    _ => left == right,
  }
}

/// Whether `folder` is `other` or something below it.
fn is_inside(folder: &Path, other: &Path) -> bool {
  match (folder.canonicalize(), other.canonicalize()) {
    (Ok(folder), Ok(other)) => folder.starts_with(other),
    _ => folder.starts_with(other),
  }
}

fn label(path: &Path) -> String {
  path
    .file_name()
    .map_or_else(|| path.as_os_str().to_owned(), OsString::from)
    .to_string_lossy()
    .into_owned()
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::ffi::OsStrExt;
  use std::os::unix::net::UnixListener;

  /// Gives the same answers in order, and counts the questions.
  #[derive(Default)]
  struct Script {
    answers: Vec<Decision>,
    asked: Vec<Conflict>,
    last: Progress,
    cancel_at: Option<(u64, Cancel)>,
  }

  impl Script {
    fn answering(answer: Answer, for_all: bool) -> Self {
      Self {
        answers: vec![Decision { answer, for_all }],
        ..Self::default()
      }
    }
  }

  impl Watcher for Script {
    fn progress(&mut self, progress: &Progress) {
      self.last = progress.clone();
      if let Some((bytes, cancel)) = &self.cancel_at
        && progress.bytes >= *bytes
      {
        cancel.request();
      }
    }

    fn conflict(&mut self, conflict: &Conflict) -> Decision {
      self.asked.push(conflict.clone());
      if self.answers.len() > 1 {
        self.answers.remove(0)
      } else {
        self.answers[0]
      }
    }
  }

  struct Place {
    root: tempfile::TempDir,
  }

  impl Place {
    fn new() -> Self {
      let root = tempfile::tempdir().unwrap();
      fs::create_dir(root.path().join("from")).unwrap();
      fs::create_dir(root.path().join("to")).unwrap();
      Self { root }
    }

    fn at(&self, path: &str) -> PathBuf {
      self.root.path().join(path)
    }

    fn write(&self, path: &str, content: &str) -> PathBuf {
      let path = self.at(path);
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(&path, content).unwrap();
      path
    }

    fn read(&self, path: &str) -> String {
      fs::read_to_string(self.at(path)).unwrap()
    }

    fn run(&self, kind: Transfer, sources: &[PathBuf], script: &mut Script) -> Report {
      let report = transfer(kind, sources, &self.at("to"), &Cancel::default(), script);
      assert!(
        leftovers(&self.at("to")).is_empty(),
        "a partial copy stayed"
      );
      report
    }
  }

  fn leftovers(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
      .unwrap()
      .map(|item| item.unwrap().path())
      .filter(|path| path.extension() == Some(OsStr::new("part")))
      .collect()
  }

  #[test]
  fn a_copy_keeps_content_dates_permissions_and_links() {
    let place = Place::new();
    let file = place.write("from/dir/a b\n.txt", "words");
    fs::set_permissions(&file, Permissions::from_mode(0o4750)).unwrap();
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    File::options()
      .write(true)
      .open(&file)
      .unwrap()
      .set_times(FileTimes::new().set_modified(old))
      .unwrap();
    symlink("a b\n.txt", place.at("from/dir/link")).unwrap();
    symlink("..", place.at("from/dir/cycle")).unwrap();
    symlink("missing", place.at("from/dir/broken")).unwrap();
    let raw = OsStr::from_bytes(b"caf\xe9");
    fs::write(place.at("from/dir").join(raw), "raw").unwrap();

    let mut script = Script::default();
    let report = place.run(Transfer::Copy, &[place.at("from/dir")], &mut script);
    assert_eq!(report.failures, []);
    assert_eq!(report.done.len(), 1, "a folder is one step");
    let copy = place.at("to/dir/a b\n.txt");
    assert_eq!(fs::read_to_string(&copy).unwrap(), "words");
    let metadata = fs::metadata(&copy).unwrap();
    assert_eq!(metadata.mode() & 0o7777, 0o750, "setuid is not copied");
    assert_eq!(metadata.modified().unwrap(), old);
    for link in ["link", "cycle", "broken"] {
      assert!(
        fs::symlink_metadata(place.at("to/dir").join(link))
          .unwrap()
          .is_symlink()
      );
    }
    assert_eq!(fs::read(place.at("to/dir").join(raw)).unwrap(), b"raw");
    assert!(file.exists());
    assert_eq!(script.last.fraction(), Some(1.0));
  }

  #[test]
  fn conflicts_are_asked_and_answers_are_followed() {
    let place = Place::new();
    let sources = [
      place.write("from/a.txt", "new"),
      place.write("from/b.txt", "new"),
    ];
    let old = |place: &Place| {
      place.write("to/a.txt", "old");
      place.write("to/b.txt", "old");
    };
    old(&place);
    let mut script = Script::answering(Answer::Skip, true);
    let report = place.run(Transfer::Copy, &sources, &mut script);
    assert_eq!((report.skipped, script.asked.len()), (2, 1));
    assert_eq!(place.read("to/a.txt"), "old");

    let mut script = Script::answering(Answer::Rename, false);
    place.run(Transfer::Copy, &sources, &mut script);
    assert_eq!(script.asked.len(), 2);
    assert_eq!(place.read("to/a.txt"), "old");
    assert_eq!(place.read("to/a (1).txt"), "new");

    let mut script = Script::answering(Answer::Replace, true);
    let report = place.run(Transfer::Copy, &sources, &mut script);
    assert_eq!(place.read("to/b.txt"), "new");
    assert!(report.done.iter().all(|done| done.has_replaced));

    old(&place);
    let mut script = Script::answering(Answer::Cancel, false);
    let report = place.run(Transfer::Move, &sources, &mut script);
    assert!(report.is_cancelled);
    assert_eq!(place.read("to/a.txt"), "old");
    assert!(sources.iter().all(|source| source.exists()));
  }

  #[test]
  fn folders_merge_and_never_take_the_place_of_files() {
    let place = Place::new();
    place.write("from/dir/new.txt", "new");
    place.write("from/dir/same.txt", "new");
    place.write("to/dir/same.txt", "old");
    place.write("to/dir/kept.txt", "kept");
    let mut script = Script {
      answers: vec![
        Decision {
          answer: Answer::Replace,
          for_all: false,
        },
        Decision {
          answer: Answer::Skip,
          for_all: false,
        },
      ],
      ..Script::default()
    };
    let report = place.run(Transfer::Move, &[place.at("from/dir")], &mut script);
    assert!(script.asked[0].is_merge);
    assert_eq!(report.skipped, 1);
    assert_eq!(place.read("to/dir/new.txt"), "new");
    assert_eq!(place.read("to/dir/same.txt"), "old");
    assert_eq!(place.read("to/dir/kept.txt"), "kept");
    assert_eq!(
      place.read("from/dir/same.txt"),
      "new",
      "a skipped file stays"
    );

    place.write("from/x", "file");
    place.write("to/x/inside", "kept");
    let mut script = Script::answering(Answer::Replace, true);
    place.run(Transfer::Copy, &[place.at("from/x")], &mut script);
    assert!(!script.asked[0].can_replace);
    assert_eq!(place.read("to/x/inside"), "kept");
  }

  #[test]
  fn a_folder_does_not_go_inside_itself_even_through_a_link() {
    let place = Place::new();
    place.write("from/dir/sub/a", "a");
    symlink(place.at("from/dir/sub"), place.at("shortcut")).unwrap();
    for (kind, folder) in [
      (Transfer::Copy, place.at("from/dir/sub")),
      (Transfer::Move, place.at("from/dir")),
      (Transfer::Move, place.at("shortcut")),
    ] {
      let report = transfer(
        kind,
        &[place.at("from/dir")],
        &folder,
        &Cancel::default(),
        &mut Script::default(),
      );
      assert_eq!(report.failures[0].reason, Reason::IntoItself);
    }
    assert_eq!(place.read("from/dir/sub/a"), "a");
  }

  #[test]
  fn the_folder_of_the_source_gets_a_numbered_copy_and_ignores_a_move() {
    let place = Place::new();
    let source = place.write("to/a.txt", "a");
    let report = place.run(
      Transfer::Copy,
      std::slice::from_ref(&source),
      &mut Script::default(),
    );
    assert_eq!(report.done[0].target, place.at("to/a (1).txt"));
    let report = place.run(Transfer::Move, &[source], &mut Script::default());
    assert_eq!(report, Report::default());
    assert_eq!(place.read("to/a.txt"), "a");
  }

  #[test]
  fn a_cancelled_copy_leaves_nothing_half_written() {
    let place = Place::new();
    let source = place.at("from/big");
    File::create(&source).unwrap().set_len(CHUNK * 4).unwrap();
    let cancel = Cancel::default();
    let mut script = Script {
      cancel_at: Some((CHUNK, cancel.clone())),
      ..Script::default()
    };
    let report = transfer(
      Transfer::Copy,
      std::slice::from_ref(&source),
      &place.at("to"),
      &cancel,
      &mut script,
    );
    assert!(report.is_cancelled);
    assert_eq!((report.done.len(), report.failures.len()), (0, 0));
    assert_eq!(fs::read_dir(place.at("to")).unwrap().count(), 0);
    assert!(source.exists());
  }

  #[test]
  fn a_move_to_another_disk_removes_only_what_was_copied() {
    // `/dev/shm` is a disk of its own on Linux; without it there is no test.
    let Ok(other) = tempfile::tempdir_in("/dev/shm") else {
      return;
    };
    let place = Place::new();
    if fs::metadata(other.path()).unwrap().dev() == fs::metadata(place.at("to")).unwrap().dev() {
      return;
    }
    place.write("from/dir/a.txt", "a");
    let _socket = UnixListener::bind(place.at("from/dir/socket")).unwrap();
    place.write("from/whole/b.txt", "b");
    let report = transfer(
      Transfer::Move,
      &[place.at("from/dir"), place.at("from/whole")],
      other.path(),
      &Cancel::default(),
      &mut Script::default(),
    );
    assert_eq!(report.failures[0].reason, Reason::Special);
    assert!(place.at("from/dir/socket").exists());
    assert!(!place.at("from/dir/a.txt").exists());
    assert!(!place.at("from/whole").exists());
    let copied = fs::read_to_string(other.path().join("dir/a.txt")).unwrap();
    assert_eq!(copied, "a");
  }

  #[test]
  fn failures_are_told_one_by_one_and_the_rest_goes_on() {
    let place = Place::new();
    let locked = place.write("from/locked", "x");
    fs::set_permissions(&locked, Permissions::from_mode(0o000)).unwrap();
    let good = place.write("from/good", "x");
    let sources = [place.at("from/gone"), locked.clone(), good];
    let report = place.run(Transfer::Copy, &sources, &mut Script::default());
    assert_eq!(report.failures[0].reason, Reason::Missing);
    // The super user reads every file.
    if File::open(&locked).is_err() {
      assert_eq!(report.failures[1].reason, Reason::NoPermission);
    }
    assert_eq!(place.read("to/good"), "x");
  }

  #[test]
  fn deleting_removes_links_and_not_what_they_point_at() {
    let place = Place::new();
    let kept = place.write("kept/file", "kept");
    place.write("from/dir/sub/a", "a");
    symlink(place.at("kept"), place.at("from/dir/link")).unwrap();
    let report = delete(
      &[place.at("from/dir")],
      &Cancel::default(),
      &mut Script::default(),
    );
    assert_eq!(report.done.len(), 1);
    assert!(!place.at("from/dir").exists());
    assert!(kept.exists());
  }

  #[test]
  fn names_change_and_moves_go_back_without_replacing() {
    let place = Place::new();
    let source = place.write("from/a", "a");
    place.write("from/b", "b");
    assert_eq!(rename(&source, OsStr::new("b")), Err(Reason::Exists));
    let target = rename(&source, OsStr::new("c")).unwrap();
    let step = [(target.clone(), source.clone())];
    assert_eq!(move_exactly(&step, &Cancel::default()).done.len(), 1);
    assert!(source.exists());
    let taken = [(source, place.at("from/b"))];
    let report = move_exactly(&taken, &Cancel::default());
    assert_eq!(report.failures[0].reason, Reason::Exists);
    assert_eq!(place.read("from/b"), "b");
    assert_eq!(create_file(&place.at("from/b")), Err(Reason::Exists));
  }

  #[test]
  fn links_point_at_the_whole_path() {
    let place = Place::new();
    let source = place.write("from/a", "a");
    place.run(
      Transfer::Link,
      std::slice::from_ref(&source),
      &mut Script::default(),
    );
    assert_eq!(fs::read_link(place.at("to/a")).unwrap(), source);
  }
}
