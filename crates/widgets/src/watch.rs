//! Follows the changes of a folder.

use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

/// Changes are told together after this time.
const CHANGE_TIME: Duration = Duration::from_millis(400);

/// Tells when the content of a folder changes, until it is dropped.
pub struct FolderWatch {
  monitor: gio::FileMonitor,
  waiting: Rc<RefCell<Option<glib::SourceId>>>,
}

impl FolderWatch {
  /// `None` for a folder that cannot be followed.
  pub fn new(folder: &Path, on_change: impl Fn() + 'static) -> Option<Self> {
    Self::for_file(&gio::File::for_path(folder), on_change)
  }

  /// Follows a place that has no path, such as the trash.
  pub fn for_file(folder: &gio::File, on_change: impl Fn() + 'static) -> Option<Self> {
    let monitor = folder
      .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
      .inspect_err(|error| log::info!("the folder is not followed: {error}"))
      .ok()?;
    let waiting = Rc::<RefCell<Option<glib::SourceId>>>::default();
    let on_change = Rc::new(on_change);
    let pending = Rc::clone(&waiting);
    monitor.connect_changed(move |_, _, _, _| {
      // A reading already waits; a folder that changes all the time is still
      // read at this pace.
      if pending.borrow().is_some() {
        return;
      }
      let (done, on_change) = (Rc::clone(&pending), Rc::clone(&on_change));
      let source = glib::timeout_add_local_once(CHANGE_TIME, move || {
        done.replace(None);
        on_change();
      });
      pending.replace(Some(source));
    });
    Some(Self { monitor, waiting })
  }
}

impl Drop for FolderWatch {
  fn drop(&mut self) {
    self.monitor.cancel();
    if let Some(source) = self.waiting.take() {
      source.remove();
    }
  }
}
