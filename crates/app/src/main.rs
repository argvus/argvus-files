//! `argvus-files`: the file manager of the ARGVUS desktop.

mod actions;
mod clipboard;
mod commands;
mod jobs;
mod menus;
mod pages;
mod pane;
mod window;

use clap::{CommandFactory, Parser};
use gtk::prelude::*;
use gtk::{gio, glib};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Class of the windows, name of the icon and of the desktop entry.
const APPLICATION_ID: &str = "org.argvus.Files";

#[derive(Debug, Parser)]
#[command(
  name = "argvus-files",
  version,
  about = "Shows folders and manages their files",
  after_help = "Each folder opens in a tab. Without one, the last tabs open when that is on, or the home folder."
)]
struct Cli {
  /// Folders, files or addresses such as `trash:///` and `sftp://host/`.
  #[arg(value_name = "PATH")]
  paths: Vec<OsString>,
  /// Open the folder of each path with the file chosen.
  #[arg(short, long)]
  select: bool,
  /// Open the first two folders side by side.
  #[arg(long)]
  split: bool,
  /// Print the completion script of a shell.
  #[arg(long, value_name = "SHELL", exclusive = true)]
  completions: Option<clap_complete::Shell>,
}

/// What a tab opens first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
  Folder(PathBuf),
  /// The folder of a file, with the file chosen.
  File(PathBuf),
  /// A place that is not a path of this computer.
  Address(String),
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  let cli = Cli::parse();
  if let Some(shell) = cli.completions {
    clap_complete::generate(
      shell,
      &mut Cli::command(),
      "argvus-files",
      &mut std::io::stdout(),
    );
    return ExitCode::SUCCESS;
  }
  let starts: Vec<_> = cli
    .paths
    .iter()
    .map(|argument| start_of(argument, cli.select))
    .collect();
  // Each call opens its own window: one that fails takes no other with it.
  let application = gtk::Application::builder()
    .application_id(APPLICATION_ID)
    .flags(gio::ApplicationFlags::NON_UNIQUE)
    .build();
  application.connect_activate(move |application| {
    gtk::Window::set_default_icon_name(APPLICATION_ID);
    window::Window::open(application, &starts, cli.split);
  });
  // The command line was read already; GTK must not read it again.
  if application.run_with_args::<&str>(&[]) == glib::ExitCode::SUCCESS {
    ExitCode::SUCCESS
  } else {
    ExitCode::FAILURE
  }
}

fn start_of(argument: &OsString, is_selecting: bool) -> Start {
  let address = argument.to_str().filter(|text| text.contains("://"));
  let path = match address {
    Some(address) => match gio::File::for_uri(address).path() {
      Some(path) => path,
      None => return Start::Address(address.to_owned()),
    },
    None => std::path::absolute(Path::new(argument)).unwrap_or_else(|_| argument.into()),
  };
  if is_selecting || path.is_file() {
    Start::File(path)
  } else {
    Start::Folder(path)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_command_line_is_consistent() {
    Cli::command().debug_assert();
  }

  #[test]
  fn arguments_are_paths_or_addresses() {
    let start = |text: &str, is_selecting| start_of(&text.into(), is_selecting);
    assert_eq!(start("/", false), Start::Folder("/".into()));
    assert_eq!(start("/tmp", true), Start::File("/tmp".into()));
    assert_eq!(
      start("file:///tmp/a%20b", false),
      Start::Folder("/tmp/a b".into())
    );
    assert_eq!(
      start("trash:///", false),
      Start::Address("trash:///".into())
    );
    assert_eq!(
      start("/etc/passwd", false),
      Start::File("/etc/passwd".into())
    );
  }
}
