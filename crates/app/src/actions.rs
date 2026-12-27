//! Everything the file manager can do, with its keys and texts.
//!
//! The keyboard, the menus and the list of commands all read this table, so a
//! shortcut and what is shown about it cannot differ.

use gtk::gdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
  Open,
  OpenTab,
  OpenWindow,
  OpenWith,
  Preview,
  Properties,
  FolderColor,
  Terminal,
  NewFolder,
  NewFile,
  Rename,
  Cut,
  Copy,
  Paste,
  PasteLink,
  Duplicate,
  CopyPath,
  Trash,
  Delete,
  Restore,
  EmptyTrash,
  Compress,
  Extract,
  Undo,
  Redo,
  SelectAll,
  SelectNone,
  InvertSelection,
  Back,
  Forward,
  Up,
  Home,
  Reload,
  WritePath,
  Search,
  SearchBelow,
  Favorite,
  NewTab,
  CloseTab,
  ReopenTab,
  NextTab,
  PreviousTab,
  NewWindow,
  Split,
  OtherPane,
  CopyToOther,
  MoveToOther,
  View,
  ZoomIn,
  ZoomOut,
  ZoomReset,
  Hidden,
  FoldersFirst,
  FolderColors,
  Places,
  KeepTabs,
  Commands,
  About,
  Quit,
}

/// Where the keys of an action work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
  Window,
  /// Not while a text is written.
  Files,
}

pub struct Command {
  pub action: Action,
  /// i18n key of its name.
  pub label: &'static str,
  pub scope: Scope,
  /// In the syntax of `gtk::accelerator_parse`; the first one is shown.
  pub keys: &'static [&'static str],
}

const fn window(action: Action, label: &'static str, keys: &'static [&'static str]) -> Command {
  Command {
    action,
    label,
    scope: Scope::Window,
    keys,
  }
}

const fn files(action: Action, label: &'static str, keys: &'static [&'static str]) -> Command {
  Command {
    action,
    label,
    scope: Scope::Files,
    keys,
  }
}

/// In the order of the list of commands.
pub const COMMANDS: &[Command] = &[
  // Enter itself belongs to the list of files.
  files(Action::Open, "action.open", &[]),
  files(
    Action::OpenTab,
    "action.open_tab",
    &["<Control>Return", "<Control>KP_Enter"],
  ),
  files(
    Action::OpenWindow,
    "action.open_window",
    &["<Shift>Return", "<Shift>KP_Enter"],
  ),
  files(Action::OpenWith, "action.open_with", &["<Control>o"]),
  files(Action::Preview, "action.preview", &["space"]),
  files(
    Action::Properties,
    "action.properties",
    &["<Alt>Return", "<Alt>KP_Enter"],
  ),
  files(Action::FolderColor, "action.folder_color", &[]),
  window(Action::Terminal, "action.terminal", &["F4"]),
  window(
    Action::NewFolder,
    "action.new_folder",
    &["<Control><Shift>n"],
  ),
  window(Action::NewFile, "action.new_file", &["<Control><Alt>n"]),
  files(Action::Rename, "action.rename", &["F2"]),
  files(Action::Cut, "action.cut", &["<Control>x"]),
  files(Action::Copy, "action.copy", &["<Control>c"]),
  files(Action::Paste, "action.paste", &["<Control>v"]),
  files(
    Action::PasteLink,
    "action.paste_link",
    &["<Control><Shift>v"],
  ),
  files(
    Action::Duplicate,
    "action.duplicate",
    &["<Control><Shift>d"],
  ),
  files(Action::CopyPath, "action.copy_path", &["<Control><Shift>c"]),
  files(Action::Trash, "action.trash", &["Delete", "KP_Delete"]),
  files(
    Action::Delete,
    "action.delete",
    &["<Shift>Delete", "<Shift>KP_Delete"],
  ),
  files(Action::Restore, "action.restore", &[]),
  files(Action::EmptyTrash, "action.empty_trash", &[]),
  files(Action::Compress, "action.compress", &["<Control><Alt>c"]),
  files(Action::Extract, "action.extract", &["<Control><Alt>e"]),
  files(Action::Undo, "action.undo", &["<Control>z"]),
  files(
    Action::Redo,
    "action.redo",
    &["<Control><Shift>z", "<Control>y"],
  ),
  files(Action::SelectAll, "action.select_all", &["<Control>a"]),
  files(
    Action::SelectNone,
    "action.select_none",
    &["<Control><Shift>a"],
  ),
  files(
    Action::InvertSelection,
    "action.invert_selection",
    &["<Control>i"],
  ),
  window(Action::Back, "action.back", &["<Alt>Left", "<Alt>KP_Left"]),
  window(
    Action::Forward,
    "action.forward",
    &["<Alt>Right", "<Alt>KP_Right"],
  ),
  window(Action::Up, "action.up", &["<Alt>Up", "<Alt>KP_Up"]),
  window(Action::Home, "place.home", &["<Alt>Home", "<Alt>KP_Home"]),
  window(Action::Reload, "action.reload", &["F5", "<Control>r"]),
  window(Action::WritePath, "path.write", &["<Control>l"]),
  window(Action::Search, "hint.search", &["<Control>f"]),
  window(
    Action::SearchBelow,
    "action.search_below",
    &["<Control><Shift>f"],
  ),
  files(Action::Favorite, "action.favorite", &["<Control>d"]),
  window(Action::NewTab, "action.new_tab", &["<Control>t"]),
  window(Action::CloseTab, "action.close_tab", &["<Control>w"]),
  window(
    Action::ReopenTab,
    "action.reopen_tab",
    &["<Control><Shift>t"],
  ),
  window(
    Action::NextTab,
    "action.next_tab",
    &["<Control>Tab", "<Control>Page_Down"],
  ),
  window(
    Action::PreviousTab,
    "action.previous_tab",
    &["<Control><Shift>ISO_Left_Tab", "<Control>Page_Up"],
  ),
  window(Action::NewWindow, "action.new_window", &["<Control>n"]),
  window(Action::Split, "action.split", &["F3"]),
  window(Action::OtherPane, "action.other_pane", &["F6"]),
  files(Action::CopyToOther, "action.copy_to_other", &["<Shift>F5"]),
  files(Action::MoveToOther, "action.move_to_other", &["<Shift>F6"]),
  window(Action::View, "action.view", &["<Control>g"]),
  window(
    Action::ZoomIn,
    "action.zoom_in",
    &["<Control>plus", "<Control>equal", "<Control>KP_Add"],
  ),
  window(
    Action::ZoomOut,
    "action.zoom_out",
    &["<Control>minus", "<Control>KP_Subtract"],
  ),
  window(
    Action::ZoomReset,
    "action.zoom_reset",
    &["<Control>0", "<Control>KP_0"],
  ),
  window(Action::Hidden, "action.hidden", &["<Control>h"]),
  window(Action::FoldersFirst, "action.folders_first", &[]),
  window(Action::FolderColors, "action.folder_colors", &[]),
  window(Action::Places, "action.places", &["F9"]),
  window(Action::KeepTabs, "action.keep_tabs", &[]),
  window(
    Action::Commands,
    "action.commands",
    &["F1", "<Control><Shift>p"],
  ),
  window(Action::About, "action.about", &[]),
  window(Action::Quit, "action.quit", &["<Control>q"]),
];

impl Action {
  pub fn command(self) -> &'static Command {
    COMMANDS
      .iter()
      .find(|command| command.action == self)
      .unwrap_or(&COMMANDS[0])
  }

  /// Its position in the table, which menus carry.
  pub fn number(self) -> i32 {
    COMMANDS
      .iter()
      .position(|command| command.action == self)
      .and_then(|position| i32::try_from(position).ok())
      .unwrap_or_default()
  }

  pub fn from_number(number: i32) -> Option<Self> {
    usize::try_from(number)
      .ok()
      .and_then(|position| COMMANDS.get(position))
      .map(|command| command.action)
  }

  /// The action of a key press. `is_writing` tells that a text has the
  /// keyboard.
  pub fn of_key(key: gdk::Key, modifiers: gdk::ModifierType, is_writing: bool) -> Option<Self> {
    let held = modifiers
      & (gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK
        | gdk::ModifierType::SHIFT_MASK
        | gdk::ModifierType::SUPER_MASK);
    COMMANDS
      .iter()
      .filter(|command| !is_writing || command.scope == Scope::Window)
      .find(|command| {
        command.keys.iter().any(|accelerator| {
          gtk::accelerator_parse(*accelerator).is_some_and(|(wanted, mask)| {
            // Shift may be what writes the symbol, such as `+`.
            let is_symbol = wanted.to_unicode().is_some_and(|symbol| {
              !symbol.is_alphanumeric() && !symbol.is_control() && !symbol.is_whitespace()
            });
            let held = if is_symbol {
              held - gdk::ModifierType::SHIFT_MASK
            } else {
              held
            };
            wanted == key.to_lower() && mask == held
          })
        })
      })
      .map(|command| command.action)
  }
}

impl Command {
  /// Its first shortcut as the user reads it.
  pub fn key_label(&self) -> Option<String> {
    let (key, modifiers) = gtk::accelerator_parse(*self.keys.first()?)?;
    Some(gtk::accelerator_get_label(key, modifiers).into())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use gdk::{Key, ModifierType as Held};

  // Accelerators can be read only after GTK starts, which needs a display;
  // these checks read the table itself.

  #[test]
  fn a_key_has_one_action_and_an_action_one_line() {
    let mut keys: Vec<_> = COMMANDS.iter().flat_map(|command| command.keys).collect();
    let count = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), count);
    for command in COMMANDS {
      assert_eq!(command.action.command().label, command.label);
      assert_eq!(
        Action::from_number(command.action.number()),
        Some(command.action)
      );
    }
    assert_eq!(Action::from_number(-1), None);
  }

  #[test]
  fn keys_find_their_action_when_a_display_exists() {
    if gtk::init().is_err() {
      return;
    }
    let shift = Held::SHIFT_MASK;
    let control = Held::CONTROL_MASK;
    let of = |key, held| Action::of_key(key, held, false);
    assert_eq!(of(Key::c, control), Some(Action::Copy));
    assert_eq!(of(Key::C, control | shift), Some(Action::CopyPath));
    assert_eq!(of(Key::plus, control | shift), Some(Action::ZoomIn));
    assert_eq!(of(Key::Delete, shift), Some(Action::Delete));
    assert_eq!(of(Key::c, Held::empty()), None);
    assert_eq!(Action::of_key(Key::c, control, true), None);
    assert_eq!(
      Action::of_key(Key::l, control, true),
      Some(Action::WritePath)
    );
  }
}
