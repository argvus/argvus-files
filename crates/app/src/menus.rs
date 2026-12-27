//! The menus, built from the table of commands.

use crate::actions::Action;
use argvus_files_core::texts::Texts;
use gtk::gio;
use gtk::prelude::*;

/// Name of the window action that runs the command whose number it gets.
pub const RUN: &str = "run";
/// Window actions with a state, shown with a check mark.
pub const SWITCHES: &[(Action, &str)] = &[
  (Action::Hidden, "hidden"),
  (Action::FoldersFirst, "folders-first"),
  (Action::Places, "places"),
  (Action::Split, "split"),
  (Action::KeepTabs, "keep-tabs"),
];

/// What the menu of the files depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
  pub selected: usize,
  pub is_folder: bool,
  /// Some of the chosen files are folders.
  pub has_folders: bool,
  pub is_archive: bool,
  pub is_trash: bool,
  /// The open place is a folder where files can be created.
  pub has_folder: bool,
  pub can_paste: bool,
  pub is_split: bool,
  pub can_undo: bool,
}

/// The groups of commands for the files, or for the empty space.
pub fn files_groups(context: Context) -> Vec<Vec<Action>> {
  use Action::{
    Compress, Copy, CopyPath, CopyToOther, Cut, Delete, Duplicate, EmptyTrash, Extract, Favorite,
    FolderColor, MoveToOther, NewFile, NewFolder, Open, OpenTab, OpenWindow, OpenWith, Paste,
    PasteLink, Preview, Properties, Rename, Restore, SelectAll, Terminal, Trash, Undo,
  };
  if context.is_trash {
    return if context.selected > 0 {
      vec![vec![Restore], vec![Delete], vec![Properties]]
    } else {
      vec![vec![EmptyTrash], vec![SelectAll]]
    };
  }
  if context.selected == 0 {
    let mut edit = Vec::new();
    if context.can_paste && context.has_folder {
      edit.extend([Paste, PasteLink]);
    }
    if context.can_undo {
      edit.push(Undo);
    }
    let mut groups = vec![edit, vec![SelectAll]];
    if context.has_folder {
      groups.insert(0, vec![NewFolder, NewFile]);
      groups.push(vec![Terminal, Favorite]);
      groups.push(vec![Properties]);
    }
    return groups;
  }
  let is_one = context.selected == 1;
  let mut open = vec![Open];
  if is_one && context.is_folder {
    open.extend([OpenTab, OpenWindow, Terminal, Favorite]);
  } else {
    open.push(OpenWith);
  }
  open.push(Preview);
  let mut groups = vec![open, vec![Cut, Copy, CopyPath]];
  if context.is_split {
    groups.push(vec![CopyToOther, MoveToOther]);
  }
  let mut change = vec![Rename, Duplicate, Compress];
  if context.is_archive {
    change.push(Extract);
  }
  let mut about = vec![Properties];
  if context.has_folders {
    about.insert(0, FolderColor);
  }
  groups.extend([change, vec![Trash, Delete], about]);
  groups
}

pub fn menu(texts: &Texts, groups: &[Vec<Action>]) -> gio::Menu {
  let menu = gio::Menu::new();
  for group in groups.iter().filter(|group| !group.is_empty()) {
    let section = gio::Menu::new();
    for action in group {
      section.append_item(&item(texts, *action));
    }
    menu.append_section(None, &section);
  }
  menu
}

fn item(texts: &Texts, action: Action) -> gio::MenuItem {
  let command = action.command();
  let item = gio::MenuItem::new(Some(&texts.tr(command.label)), None);
  match SWITCHES.iter().find(|(switch, _)| *switch == action) {
    Some((_, name)) => item.set_action_and_target_value(Some(&format!("win.{name}")), None),
    None => item.set_action_and_target_value(
      Some(&format!("win.{RUN}")),
      Some(&action.number().to_variant()),
    ),
  }
  if let Some(key) = command.keys.first() {
    item.set_attribute_value("accel", Some(&key.to_variant()));
  }
  item
}

/// The menu of the window.
pub fn window_groups() -> Vec<Vec<Action>> {
  use Action::{
    About, Commands, FolderColors, FoldersFirst, Hidden, KeepTabs, NewFile, NewFolder, NewTab,
    NewWindow, Places, Redo, Split, Terminal, Undo, View, ZoomIn, ZoomOut, ZoomReset,
  };
  vec![
    vec![NewTab, NewWindow, NewFolder, NewFile],
    vec![Undo, Redo],
    vec![View, Hidden, FoldersFirst, Places, Split, KeepTabs],
    vec![ZoomIn, ZoomOut, ZoomReset],
    vec![FolderColors],
    vec![Terminal],
    vec![Commands, About],
  ]
}

#[cfg(test)]
mod tests {
  use super::*;

  const FILES: Context = Context {
    selected: 1,
    is_folder: false,
    has_folders: false,
    is_archive: false,
    is_trash: false,
    has_folder: true,
    can_paste: false,
    is_split: false,
    can_undo: false,
  };

  #[test]
  fn menus_fit_what_is_chosen() {
    let has = |context, action| files_groups(context).concat().contains(&action);
    assert!(has(FILES, Action::OpenWith));
    assert!(!has(FILES, Action::Extract));
    let folder = Context {
      is_folder: true,
      has_folders: true,
      ..FILES
    };
    assert!(has(folder, Action::FolderColor) && !has(FILES, Action::FolderColor));
    assert!(has(folder, Action::OpenTab) && !has(folder, Action::OpenWith));
    let trash = Context {
      is_trash: true,
      ..FILES
    };
    assert!(has(trash, Action::Restore) && !has(trash, Action::Trash));
    let recent = Context {
      selected: 0,
      has_folder: false,
      can_paste: true,
      ..FILES
    };
    assert!(!has(recent, Action::Paste) && !has(recent, Action::NewFolder));
  }
}
