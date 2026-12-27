//! Files the applications of the desktop opened lately.

use gtk::gio;
use gtk::prelude::*;
use std::path::PathBuf;

/// Files listed, newest first.
const LARGEST_RECENT: usize = 200;

/// Files of this computer, newest first.
pub fn recent_files() -> Vec<PathBuf> {
  let mut recent: Vec<_> = gtk::RecentManager::default()
    .items()
    .into_iter()
    .filter(gtk::RecentInfo::is_local)
    .filter_map(|info| {
      let path = gio::File::for_uri(&info.uri()).path()?;
      Some((info.modified().to_unix(), path))
    })
    .collect();
  recent.sort_by_key(|(time, _)| std::cmp::Reverse(*time));
  recent.truncate(LARGEST_RECENT);
  recent.into_iter().map(|(_, path)| path).collect()
}
