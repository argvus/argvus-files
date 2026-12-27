//! `xdg-desktop-portal-argvus`: the file chooser that `xdg-desktop-portal`
//! shows for applications in the ARGVUS desktop.
//!
//! D-Bus starts it for the first request, and it ends after a while without
//! windows. The next request starts it again, with the theme and the language
//! of that moment.

mod chooser;
mod extras;
mod inspect;
mod prompt;
mod service;
mod wire;

use gtk::glib;
use std::process::ExitCode;

/// Class of the windows, which window rules can match.
const APPLICATION_ID: &str = "org.argvus.FileChooser";

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  if let Some(argument) = std::env::args().nth(1) {
    return answer_argument(&argument);
  }
  // The portal waits for this process to start; GTK asking the portal for its
  // settings here would make each one wait for the other.
  gtk::disable_portals();
  glib::set_prgname(Some(APPLICATION_ID));
  if let Err(error) = gtk::init() {
    log::error!("the display cannot be opened: {error}");
    return ExitCode::FAILURE;
  }
  service::run()
}

fn answer_argument(argument: &str) -> ExitCode {
  match argument {
    "-V" | "--version" => {
      println!("xdg-desktop-portal-argvus {}", env!("CARGO_PKG_VERSION"));
      ExitCode::SUCCESS
    }
    "-h" | "--help" => {
      println!(
        "xdg-desktop-portal-argvus: file chooser of the ARGVUS desktop\n\n\
         xdg-desktop-portal starts it through D-Bus; there is nothing to run by hand.\n\n\
         Options:\n  -h, --help     Show this help\n  -V, --version  Show the version"
      );
      ExitCode::SUCCESS
    }
    _ => {
      eprintln!("xdg-desktop-portal-argvus: unknown argument: {argument}");
      ExitCode::from(2)
    }
  }
}
