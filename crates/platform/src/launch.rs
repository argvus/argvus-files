//! Starting other applications.
//!
//! A file is always given to an application that handles its type. It is never
//! run, whatever its permissions are.

use crate::item::Item;
use gio::prelude::*;
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Terminals tried in order. The first ones follow the choice of the user.
const TERMINALS: &[&[&str]] = &[
  &["argvus", "terminal"],
  &["xdg-terminal-exec"],
  &["kitty"],
  &["foot"],
  &["alacritty"],
  &["ghostty"],
  &["wezterm", "start", "--cwd", "."],
  &["gnome-terminal"],
  &["konsole"],
  &["xterm"],
];

/// Opens files with their default applications. Returns the names of the ones
/// that no application opens.
pub fn open(items: &[Item], context: Option<&gio::AppLaunchContext>) -> Vec<String> {
  let mut groups: Vec<(gio::AppInfo, Vec<gio::File>)> = Vec::new();
  let mut unopened = Vec::new();
  for item in items {
    let Some(application) = gio::AppInfo::default_for_type(&item.content_type, false) else {
      unopened.push(item.entry.label.clone());
      continue;
    };
    let file = gio::File::for_path(&item.entry.path);
    match groups
      .iter_mut()
      .find(|(other, _)| other.equal(&application))
    {
      Some((_, files)) => files.push(file),
      None => groups.push((application, vec![file])),
    }
  }
  for (application, files) in groups {
    if let Err(error) = open_with(&application, &files, context) {
      log::warn!("{} did not start: {error}", application.name());
      unopened.push(application.name().into());
    }
  }
  unopened
}

pub fn open_with(
  application: &gio::AppInfo,
  files: &[gio::File],
  context: Option<&gio::AppLaunchContext>,
) -> Result<(), gio::glib::Error> {
  let addresses: Vec<_> = files.iter().map(gio::prelude::FileExt::uri).collect();
  let addresses: Vec<&str> = addresses.iter().map(|address| address.as_str()).collect();
  application.launch_uris(&addresses, context)
}

/// Applications that can open a type, the most suitable ones first.
pub fn applications_for(content_type: &str) -> Vec<gio::AppInfo> {
  let mut applications = Vec::new();
  let first = gio::AppInfo::default_for_type(content_type, false);
  let others = gio::AppInfo::recommended_for_type(content_type);
  let mut rest = gio::AppInfo::all();
  rest.retain(|application| application.should_show() && application.supports_files());
  rest.sort_by_key(|application| application.name().to_lowercase());
  for application in first.into_iter().chain(others).chain(rest) {
    if !applications
      .iter()
      .any(|other: &gio::AppInfo| other.equal(&application))
    {
      applications.push(application);
    }
  }
  applications
}

/// Opens a terminal in `folder`.
pub fn terminal(folder: &Path) -> io::Result<()> {
  let mut last = io::Error::from(io::ErrorKind::NotFound);
  for command in TERMINALS {
    match detached(command, folder) {
      Err(error) if error.kind() == io::ErrorKind::NotFound => last = error,
      result => return result,
    }
  }
  Err(last)
}

fn detached(command: &[&str], folder: &Path) -> io::Result<()> {
  let mut child = Command::new(command[0])
    .args(&command[1..])
    .current_dir(folder)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  // Waited for aside, so that it does not stay as a dead process.
  std::thread::spawn(move || child.wait());
  Ok(())
}
