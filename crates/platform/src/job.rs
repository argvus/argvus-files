//! Work on files in a thread of its own.
//!
//! [`start`] returns the events of one [`Task`]. The window reads them in its
//! own thread, and answers a [`Event::Conflict`] through the sender it brings.

use crate::item::Trashed;
use crate::{archive, trash};
use argvus_files_core::batch_rename::{self, Change};
use argvus_files_core::operation::{
  self, Answer, Cancel, Conflict, Decision, Done, Progress, Reason, Report, Transfer, Watcher,
};
use async_channel::{Receiver, Sender};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

/// Progress is told at this pace, not for every small file.
const PROGRESS_TIME: Duration = Duration::from_millis(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Task {
  Transfer {
    kind: Transfer,
    sources: Vec<PathBuf>,
    folder: PathBuf,
  },
  /// Each file to an exact path; nothing is replaced.
  MoveExactly(Vec<(PathBuf, PathBuf)>),
  Rename(Vec<Change>),
  Trash(Vec<PathBuf>),
  /// Back from the trash.
  Restore(Vec<Trashed>),
  /// The files last sent to the trash from these paths.
  RestoreLast(Vec<PathBuf>),
  /// Out of the trash, for good.
  Discard(Vec<Trashed>),
  Delete(Vec<PathBuf>),
  Compress {
    sources: Vec<PathBuf>,
    target: PathBuf,
  },
  Extract {
    archives: Vec<PathBuf>,
    folder: PathBuf,
  },
}

impl Task {
  /// The task that takes back what this one did. Files that replaced others
  /// are left out, since what they replaced is gone.
  pub fn inverse(&self, report: &Report) -> Option<Self> {
    let done: Vec<&Done> = report
      .done
      .iter()
      .filter(|done| !done.has_replaced)
      .collect();
    if done.is_empty() {
      return None;
    }
    let targets = || done.iter().map(|done| done.target.clone()).collect();
    match self {
      Self::Transfer {
        kind: Transfer::Move,
        ..
      }
      | Self::MoveExactly(_)
      | Self::Rename(_) => Some(Self::MoveExactly(
        done
          .iter()
          .rev()
          .map(|done| (done.target.clone(), done.source.clone()))
          .collect(),
      )),
      Self::Trash(_) => Some(Self::RestoreLast(targets())),
      Self::Transfer { .. }
      | Self::Restore(_)
      | Self::RestoreLast(_)
      | Self::Compress { .. }
      | Self::Extract { .. } => Some(Self::Trash(targets())),
      Self::Discard(_) | Self::Delete(_) => None,
    }
  }

  fn run(&self, cancel: &Cancel, watcher: &mut dyn Watcher) -> Report {
    match self {
      Self::Transfer {
        kind,
        sources,
        folder,
      } => operation::transfer(*kind, sources, folder, cancel, watcher),
      Self::MoveExactly(steps) => operation::move_exactly(steps, cancel),
      Self::Rename(changes) => batch_rename::run(changes),
      Self::Trash(paths) => trash::send(paths, cancel, watcher),
      Self::Restore(items) => trash::restore(items, cancel, watcher),
      Self::RestoreLast(paths) => {
        let found = trash::find(paths);
        let mut report = trash::restore(&found, cancel, watcher);
        for path in paths {
          if !found.iter().any(|item| item.original == *path) {
            report.fail(path, Reason::Missing);
          }
        }
        report
      }
      Self::Discard(items) => trash::discard(items, cancel, watcher),
      Self::Delete(paths) => operation::delete(paths, cancel, watcher),
      Self::Compress { sources, target } => archive::compress(sources, target, cancel, watcher),
      Self::Extract { archives, folder } => {
        let mut whole = Report::default();
        for path in archives {
          let mut report = archive::extract(path, folder, cancel, watcher);
          whole.done.append(&mut report.done);
          whole.failures.append(&mut report.failures);
        }
        whole.is_cancelled = cancel.is_requested();
        whole
      }
    }
  }
}

#[derive(Debug)]
pub enum Event {
  Progress(Progress),
  /// The work waits for the answer; dropping the sender cancels it.
  Conflict(Conflict, Sender<Decision>),
  End(Report),
}

/// Runs `task` until it ends or `cancel` is requested.
pub fn start(task: Task, cancel: Cancel) -> Receiver<Event> {
  let (events, received) = async_channel::unbounded();
  thread::spawn(move || {
    let mut watcher = Reporter {
      events: events.clone(),
      last: None,
    };
    let report = task.run(&cancel, &mut watcher);
    // Nobody is left to hear it when the window closed.
    let _ = events.send_blocking(Event::End(report));
  });
  received
}

struct Reporter {
  events: Sender<Event>,
  last: Option<Instant>,
}

impl Watcher for Reporter {
  fn progress(&mut self, progress: &Progress) {
    if self.last.is_some_and(|last| last.elapsed() < PROGRESS_TIME) {
      return;
    }
    self.last = Some(Instant::now());
    let _ = self.events.send_blocking(Event::Progress(progress.clone()));
  }

  fn conflict(&mut self, conflict: &Conflict) -> Decision {
    let (answer, answered) = async_channel::bounded(1);
    let _ = self
      .events
      .send_blocking(Event::Conflict(conflict.clone(), answer));
    answered.recv_blocking().unwrap_or(Decision {
      answer: Answer::Cancel,
      for_all: true,
    })
  }
}

/// Follows nothing and replaces nothing.
#[cfg(test)]
pub(crate) struct Silent;

#[cfg(test)]
impl Watcher for Silent {
  fn progress(&mut self, _: &Progress) {}
  fn conflict(&mut self, _: &Conflict) -> Decision {
    Decision {
      answer: Answer::Skip,
      for_all: true,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::fs;

  fn finish(task: Task, answer: Option<Answer>) -> Report {
    let events = start(task, Cancel::default());
    loop {
      match events.recv_blocking().unwrap() {
        Event::End(report) => return report,
        Event::Conflict(_, sender) => {
          if let Some(answer) = answer {
            let decision = Decision {
              answer,
              for_all: false,
            };
            sender.send_blocking(decision).unwrap();
          }
        }
        Event::Progress(_) => {}
      }
    }
  }

  #[test]
  fn a_move_can_be_taken_back_and_done_again() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("a");
    let folder = root.path().join("to");
    fs::write(&source, "a").unwrap();
    fs::create_dir(&folder).unwrap();
    let task = Task::Transfer {
      kind: Transfer::Move,
      sources: vec![source.clone()],
      folder: folder.clone(),
    };
    let back = task.inverse(&finish(task.clone(), None)).unwrap();
    assert!(!source.exists());
    let again = back.inverse(&finish(back.clone(), None)).unwrap();
    assert!(source.exists());
    finish(again, None);
    assert!(folder.join("a").exists());
  }

  #[test]
  fn what_replaced_a_file_is_not_taken_back() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("a");
    let folder = root.path().join("to");
    fs::create_dir(&folder).unwrap();
    fs::write(&source, "new").unwrap();
    fs::write(folder.join("a"), "old").unwrap();
    let task = Task::Transfer {
      kind: Transfer::Copy,
      sources: vec![source],
      folder: folder.clone(),
    };
    let unanswered = finish(task.clone(), None);
    assert!(unanswered.is_cancelled);
    assert_eq!(fs::read_to_string(folder.join("a")).unwrap(), "old");
    let report = finish(task.clone(), Some(Answer::Replace));
    assert_eq!(fs::read_to_string(folder.join("a")).unwrap(), "new");
    assert_eq!(task.inverse(&report), None);
  }

  #[test]
  fn deleted_files_cannot_come_back() {
    let report = Report {
      done: vec![Done {
        source: "/a".into(),
        target: "/a".into(),
        has_replaced: false,
      }],
      ..Report::default()
    };
    assert_eq!(Task::Delete(vec!["/a".into()]).inverse(&report), None);
    assert_eq!(
      Task::Trash(vec!["/a".into()]).inverse(&report),
      Some(Task::RestoreLast(vec!["/a".into()]))
    );
  }
}
