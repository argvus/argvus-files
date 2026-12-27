//! What each command does to the files.

use crate::actions::Action;
use crate::clipboard::{self, Files};
use crate::menus;
use crate::pages::{command_list, failures, folder_color, open_with, preview, properties, rename};
use crate::pane::is_same_disk;
use crate::window::{Window, is_folder};
use argvus_files_core::folder_colors::FolderColor;
use argvus_files_core::name;
use argvus_files_core::operation::{
  self, Answer, Conflict, Decision, Done, Reason, Report, Transfer,
};
use argvus_files_core::settings::View;
use argvus_files_platform::item::{Item, Trashed};
use argvus_files_platform::job::Task;
use argvus_files_platform::{archive, bookmarks, launch, trash};
use argvus_files_widgets::controls::{button, column, paragraph};
use argvus_files_widgets::icons::Icons;
use argvus_files_widgets::places::Place;
use async_channel::Sender;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

type PlaceCommand = Box<dyn Fn(&Rc<Window>)>;

/// How often a waiting question looks whether the place for it is free.
const QUESTION_TIME: Duration = Duration::from_millis(200);
/// Steps that can be taken back.
const LARGEST_UNDO: usize = 100;

impl Window {
  /// Whether a command makes sense now. Commands that cannot run do nothing.
  pub fn can_run(&self, action: Action) -> bool {
    let pane = self.pane();
    let selected = pane.selected();
    let has_folder = pane.folder().is_some();
    let is_trash = pane.place() == Place::Trash;
    let has_files = !selected.is_empty() && !is_trash;
    match action {
      Action::Open => !selected.is_empty(),
      Action::OpenTab | Action::OpenWindow | Action::FolderColor => {
        !is_trash && selected.iter().any(|item| item.entry.is_folder)
      }
      Action::OpenWith
      | Action::Rename
      | Action::Cut
      | Action::Copy
      | Action::CopyPath
      | Action::Duplicate
      | Action::Trash => has_files,
      // Their files must be in one folder.
      Action::Compress => has_files && has_folder && !pane.is_searching_below(),
      Action::Extract => {
        has_files
          && selected
            .iter()
            .all(|item| archive::is_archive(&item.content_type))
      }
      Action::Preview | Action::Delete => !selected.is_empty(),
      Action::Restore => is_trash && !selected.is_empty(),
      Action::EmptyTrash => is_trash && !pane.items().is_empty(),
      Action::Properties => !selected.is_empty() || has_folder,
      Action::Paste | Action::PasteLink => {
        has_folder && clipboard::has_files(&self.window.clipboard())
      }
      Action::NewFolder | Action::NewFile | Action::Terminal | Action::Favorite => has_folder,
      Action::SearchBelow => has_folder,
      Action::CopyToOther | Action::MoveToOther => {
        has_files
          && self
            .other_pane()
            .is_some_and(|other| other.folder().is_some())
      }
      Action::OtherPane => self.other_pane().is_some(),
      Action::Undo => !self.undo.borrow().is_empty(),
      Action::Redo => !self.redo.borrow().is_empty(),
      Action::Back => pane.can_go_back(),
      Action::Forward => pane.can_go_forward(),
      Action::Up => pane
        .folder()
        .is_some_and(|folder| folder.parent().is_some()),
      Action::ReopenTab => !self.closed.borrow().is_empty(),
      _ => true,
    }
  }

  pub fn run(self: &Rc<Self>, action: Action) {
    // Another question would take the place of the one an operation waits for.
    let is_question = matches!(
      action,
      Action::NewFolder
        | Action::NewFile
        | Action::Rename
        | Action::Delete
        | Action::EmptyTrash
        | Action::Compress
    );
    if !self.can_run(action) || is_question && self.asking.borrow().is_some() {
      return;
    }
    let pane = self.pane();
    match action {
      Action::Open => self.open_items(&pane.selected()),
      Action::OpenTab => {
        for folder in self.selected_folders() {
          self.add_tab(Place::Folder(folder), Vec::new());
        }
      }
      Action::OpenWindow => {
        for folder in self.selected_folders() {
          self.new_window(&folder);
        }
      }
      Action::OpenWith => self.choose_application(),
      Action::Preview => self.preview(),
      Action::Properties => self.show_properties(),
      Action::FolderColor => self.choose_folder_color(),
      Action::FolderColors => self.choose_general_color(),
      Action::Terminal => self.open_terminal(),
      Action::NewFolder => self.ask_new(true),
      Action::NewFile => self.ask_new(false),
      Action::Rename => self.rename(),
      Action::Cut | Action::Copy => self.keep_files(&Files {
        paths: pane.selected_paths(),
        is_cut: action == Action::Cut,
      }),
      Action::Paste => self.paste(false),
      Action::PasteLink => self.paste(true),
      Action::Duplicate => self.duplicate(),
      Action::CopyPath => self.copy_paths(),
      Action::Trash => self.trash(pane.selected_paths()),
      Action::Delete => self.ask_delete(),
      Action::Restore => self.restore(),
      Action::EmptyTrash => self.ask_empty_trash(),
      Action::Compress => self.ask_archive(),
      Action::Extract => self.extract(),
      Action::Undo => self.step_back(true),
      Action::Redo => self.step_back(false),
      Action::SelectAll => pane.files().select_all(),
      Action::SelectNone => pane.files().select_none(),
      Action::InvertSelection => pane.files().invert_selection(),
      Action::Back => pane.go_back(),
      Action::Forward => pane.go_forward(),
      Action::Up => pane.go_up(),
      Action::Home => self.go(Place::Folder(glib::home_dir())),
      Action::Reload => pane.reload(),
      Action::WritePath => self.write_path(None),
      Action::Search => self.start_search(false),
      Action::SearchBelow => self.start_search(true),
      Action::Favorite => self.toggle_favorite(),
      Action::NewTab => self.add_tab(pane.place(), Vec::new()),
      Action::CloseTab => self.close_current_tab(),
      Action::ReopenTab => {
        let place = self.closed.borrow_mut().pop();
        if let Some(place) = place {
          self.add_tab(place, Vec::new());
        }
      }
      Action::NextTab => self.step_tab(true),
      Action::PreviousTab => self.step_tab(false),
      Action::NewWindow => {
        let folder = pane.folder().unwrap_or_else(glib::home_dir);
        self.new_window(&folder);
      }
      Action::Split => self.toggle_split(),
      Action::OtherPane => self.focus_other_pane(),
      Action::CopyToOther => self.transfer_to_other(Transfer::Copy),
      Action::MoveToOther => self.transfer_to_other(Transfer::Move),
      Action::View
      | Action::ZoomIn
      | Action::ZoomOut
      | Action::ZoomReset
      | Action::Hidden
      | Action::FoldersFirst
      | Action::Places
      | Action::KeepTabs => self.change_preference(action),
      Action::Commands => self.show_commands(),
      Action::About => self.show_about(),
      Action::Quit => self.window.close(),
    }
  }

  fn change_preference(&self, action: Action) {
    {
      let preferences = &mut *self.preferences.borrow_mut();
      match action {
        Action::View => {
          preferences.view = match preferences.view {
            View::List => View::Grid,
            View::Grid => View::List,
          };
        }
        Action::ZoomIn => preferences.zoom_in(),
        Action::ZoomOut => preferences.zoom_out(),
        Action::ZoomReset => preferences.reset_zoom(),
        Action::Hidden => preferences.shows_hidden = !preferences.shows_hidden,
        Action::FoldersFirst => preferences.folders_first = !preferences.folders_first,
        Action::Places => preferences.shows_places = !preferences.shows_places,
        Action::KeepTabs => preferences.reopens_tabs = !preferences.reopens_tabs,
        _ => {}
      }
    }
    self.preferences_changed();
    if action == Action::View {
      self.pane().files().grab_focus();
    }
  }

  // Opening.

  /// Enter or a double click on one file.
  pub fn open_path(self: &Rc<Self>, path: &Path) {
    let pane = self.pane();
    if pane.place() == Place::Trash {
      self.show_notice(&self.texts.tr("notice.in_trash"));
    } else if is_folder(&pane, path) {
      self.go(Place::Folder(path.to_path_buf()));
    } else if pane.files().is_selected(path) {
      self.open_items(&pane.selected());
    } else {
      let items: Vec<_> = pane
        .items()
        .into_iter()
        .filter(|item| item.entry.path == path)
        .collect();
      self.open_items(&items);
    }
  }

  fn open_items(self: &Rc<Self>, items: &[Item]) {
    if self.pane().place() == Place::Trash {
      self.show_notice(&self.texts.tr("notice.in_trash"));
      return;
    }
    let (folders, files): (Vec<_>, Vec<_>) =
      items.iter().cloned().partition(|item| item.entry.is_folder);
    if let ([folder], true) = (folders.as_slice(), files.is_empty()) {
      self.go(Place::Folder(folder.entry.path.clone()));
      return;
    }
    for folder in folders {
      self.add_tab(Place::Folder(folder.entry.path), Vec::new());
    }
    if files.is_empty() {
      return;
    }
    let context = self.launch_context();
    let unopened = launch::open(&files, Some(context.upcast_ref()));
    if !unopened.is_empty() {
      let names = unopened.join(", ");
      let text = self
        .texts
        .tr_args("notice.no_application", [("name", names)]);
      self.show_notice(&text);
    }
  }

  /// Lets the application that opens take the keyboard.
  fn launch_context(&self) -> gdk::AppLaunchContext {
    WidgetExt::display(&self.window).app_launch_context()
  }

  fn selected_folders(&self) -> Vec<PathBuf> {
    self
      .pane()
      .selected()
      .into_iter()
      .filter(|item| item.entry.is_folder)
      .map(|item| item.entry.path)
      .collect()
  }

  fn new_window(&self, folder: &Path) {
    let started =
      std::env::current_exe().and_then(|program| Command::new(program).arg(folder).spawn());
    match started {
      Ok(mut child) => {
        // Waited for aside, so that it does not stay as a dead process.
        std::thread::spawn(move || child.wait());
      }
      Err(error) => self.show_notice(&error.to_string()),
    }
  }

  fn choose_application(self: &Rc<Self>) {
    let items = self.pane().selected();
    let files: Vec<_> = items
      .iter()
      .map(|item| gio::File::for_path(&item.entry.path))
      .collect();
    let this = Rc::downgrade(self);
    let (page, list) = open_with::page(&self.texts, &items, move |application| {
      let Some(window) = this.upgrade() else { return };
      let context = window.launch_context();
      window.close_page();
      if let Err(error) = launch::open_with(application, &files, Some(context.upcast_ref())) {
        window.show_notice(error.message());
      }
    });
    self.show_page(&self.texts.tr("action.open_with"), &page);
    list
      .row_at_index(0)
      .map_or_else(|| list.grab_focus(), |row| row.grab_focus());
  }

  fn open_terminal(&self) {
    let selected = self.selected_folders();
    let folder = match selected.as_slice() {
      [folder] => Some(folder.clone()),
      _ => self.pane().folder(),
    };
    if let Some(folder) = folder
      && let Err(error) = launch::terminal(&folder)
    {
      log::warn!("no terminal started: {error}");
      self.show_notice(&self.texts.tr("notice.no_terminal"));
    }
  }

  // Pages.

  fn preview(&self) {
    let Some(item) = self.pane().selected().into_iter().next() else {
      return;
    };
    let frame = gtk::ScrolledWindow::builder()
      .name(preview::address(&item.entry.path))
      .focusable(true)
      .build();
    self.show_page(&item.entry.label, &frame);
    preview::show(&frame, &self.texts, &self.icons, &item);
    frame.grab_focus();
  }

  /// Keys while a page covers the files. The preview goes through the files.
  pub fn press_in_page(
    self: &Rc<Self>,
    key: gdk::Key,
    modifiers: gdk::ModifierType,
    is_writing: bool,
  ) -> bool {
    let is_preview = self
      .page_content()
      .is_some_and(|page| page.widget_name().starts_with("file:"));
    if is_preview && modifiers.is_empty() {
      match key {
        gdk::Key::space => self.close_page(),
        gdk::Key::Left | gdk::Key::Right => {
          self.pane().files().step(key == gdk::Key::Right);
          self.preview();
        }
        gdk::Key::Return | gdk::Key::KP_Enter => {
          let items = self.pane().selected();
          self.close_page();
          self.open_items(&items);
        }
        _ => return false,
      }
      return true;
    }
    let action = Action::of_key(key, modifiers, is_writing);
    match action {
      Some(Action::Quit) => self.window.close(),
      Some(Action::Commands) => self.close_page(),
      _ => return false,
    }
    true
  }

  fn show_properties(self: &Rc<Self>) {
    let pane = self.pane();
    let selected = pane.selected();
    if !selected.is_empty() {
      self.show_properties_of(&selected);
      return;
    }
    let Some(folder) = pane.folder() else { return };
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let items = argvus_files_platform::item::read_paths(vec![folder]).await;
      if let Some(window) = this.upgrade().filter(|_| !items.is_empty()) {
        window.show_properties_of(&items);
      }
    });
  }

  fn show_properties_of(self: &Rc<Self>, items: &[Item]) {
    let this = Rc::downgrade(self);
    let page = properties::page(&self.texts, items, move || {
      if let Some(window) = this.upgrade() {
        window.show_notice(&window.texts.tr("reason.permission"));
      }
    });
    self.show_page(&self.texts.tr("action.properties"), &page.root);
    self.page_cancel.replace(Some(page.cancel));
    page.root.child_focus(gtk::DirectionType::TabForward);
  }

  /// A color for the chosen folders alone.
  fn choose_folder_color(self: &Rc<Self>) {
    let folders = self.selected_folders();
    let mut own = folders.iter().map(|folder| self.icons.own_color(folder));
    let first = own.next().flatten();
    let colors = folder_color::Colors {
      current: first.filter(|_| own.all(|color| color == first)),
      default: self.icons.general_color(),
    };
    self.show_colors(
      "action.folder_color",
      "color.hint_own",
      &colors,
      move |icons, color| icons.give_color(&folders, color),
    );
  }

  /// A color for every folder without its own.
  fn choose_general_color(self: &Rc<Self>) {
    let colors = folder_color::Colors {
      current: self.icons.general_color(),
      default: None,
    };
    self.show_colors(
      "action.folder_colors",
      "color.hint_general",
      &colors,
      Icons::set_general_color,
    );
  }

  fn show_colors(
    self: &Rc<Self>,
    title: &str,
    hint: &str,
    colors: &folder_color::Colors,
    save: impl Fn(&Icons, Option<FolderColor>) -> io::Result<()> + 'static,
  ) {
    let this = Rc::downgrade(self);
    let (page, list) = folder_color::page(&self.texts, &self.icons, hint, colors, move |color| {
      let Some(window) = this.upgrade() else { return };
      window.close_page();
      if let Err(error) = save(&window.icons, color) {
        log::warn!("the colors of the folders were not saved: {error}");
        window.show_notice(&window.texts.tr("notice.color_failed"));
      }
      window.draw_again();
    });
    self.show_page(&self.texts.tr(title), &page);
    // Goes to the chosen color. Focus given to the color itself would leave the
    // list without the place the arrow keys start from.
    list.child_focus(gtk::DirectionType::TabForward);
  }

  fn show_commands(self: &Rc<Self>) {
    let (asked, chosen) = (Rc::downgrade(self), Rc::downgrade(self));
    let (page, search) = command_list::page(
      &self.texts,
      move |action| asked.upgrade().is_some_and(|window| window.can_run(action)),
      move |action| {
        if let Some(window) = chosen.upgrade() {
          window.close_page();
          window.run(action);
        }
      },
    );
    self.show_page(&self.texts.tr("action.commands"), &page);
    search.grab_focus();
  }

  fn show_about(&self) {
    let page = column(12);
    page.set_valign(gtk::Align::Center);
    page.append(
      &gtk::Image::builder()
        .icon_name(crate::APPLICATION_ID)
        .pixel_size(128)
        .build(),
    );
    let version = format!("ARGVUS Files {}", env!("CARGO_PKG_VERSION"));
    for (text, class) in [
      (version.as_str(), "heading"),
      (self.texts.tr("about.text").as_str(), "row-title"),
      (env!("CARGO_PKG_REPOSITORY"), "detail"),
      (env!("CARGO_PKG_LICENSE"), "detail"),
    ] {
      let line = paragraph(text, &[class]);
      line.set_halign(gtk::Align::Center);
      line.set_justify(gtk::Justification::Center);
      page.append(&line);
    }
    self.show_page(&self.texts.tr("action.about"), &page);
  }

  // Work on files.

  /// Runs a task; when it ends, its steps can be taken back.
  fn begin(self: &Rc<Self>, title: &str, task: Task) {
    self.start_from(title, task, None);
  }

  fn start_from(self: &Rc<Self>, title: &str, task: Task, taken_back: Option<bool>) {
    let this = Rc::downgrade(self);
    let done = task.clone();
    self.jobs.add(&self.texts.tr(title), task, move |report| {
      if let Some(window) = this.upgrade() {
        window.finish(&done, &report, taken_back);
      }
    });
  }

  fn finish(self: &Rc<Self>, task: &Task, report: &Report, taken_back: Option<bool>) {
    if let Some(inverse) = task.inverse(report) {
      let stack = if taken_back == Some(true) {
        &self.redo
      } else {
        &self.undo
      };
      let mut stack = stack.borrow_mut();
      stack.push(inverse);
      if stack.len() > LARGEST_UNDO {
        stack.remove(0);
      }
    }
    if taken_back.is_none() {
      self.redo.borrow_mut().clear();
    }
    match task {
      Task::Transfer {
        kind: Transfer::Move,
        ..
      }
      | Task::MoveExactly(_)
      | Task::Rename(_) => self.icons.follow(&report.done),
      Task::Delete(_) => self.icons.forget(&report.done),
      _ => {}
    }
    let targets: Vec<_> = match task {
      Task::Trash(_) | Task::Delete(_) | Task::Discard(_) => Vec::new(),
      _ => report.done.iter().map(|done| done.target.clone()).collect(),
    };
    self.folders_changed(&targets);
    match report.failures.as_slice() {
      [] => {}
      [only] => {
        let name = bookmarks::name_of(&only.path);
        let reason = failures::reason(&self.texts, &only.reason);
        self.show_notice(&format!("{name}: {reason}"));
      }
      several => {
        let page = failures::page(&self.texts, several);
        self.show_page(&self.texts.tr("failures.title"), &page);
      }
    }
  }

  fn step_back(self: &Rc<Self>, is_undo: bool) {
    let stack = if is_undo { &self.undo } else { &self.redo };
    let task = stack.borrow_mut().pop();
    if let Some(task) = task {
      let title = if is_undo {
        "action.undo"
      } else {
        "action.redo"
      };
      self.start_from(title, task, Some(is_undo));
    }
  }

  fn transfer(self: &Rc<Self>, kind: Transfer, sources: Vec<PathBuf>, folder: PathBuf) {
    let title = match kind {
      Transfer::Copy => "job.copy",
      Transfer::Move => "job.move",
      Transfer::Link => "job.link",
    };
    self.begin(
      title,
      Task::Transfer {
        kind,
        sources,
        folder,
      },
    );
  }

  /// Asks about a taken name after the user ends what they are writing.
  pub fn queue_conflict(self: &Rc<Self>, conflict: Conflict, answer: Sender<Decision>) {
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      // Without the window the answer is dropped, which cancels the work.
      while let Some(window) = this.upgrade() {
        if !window.prompt.is_open() {
          window.ask_conflict(&conflict, answer);
          return;
        }
        drop(window);
        glib::timeout_future(QUESTION_TIME).await;
      }
    });
  }

  fn ask_conflict(self: &Rc<Self>, conflict: &Conflict, answer: Sender<Decision>) {
    if self.has_page() {
      self.close_page();
    }
    self
      .asking
      .replace(Some((conflict.clone(), answer.clone())));
    let name = bookmarks::name_of(&conflict.target);
    let question = self.texts.tr_args(
      if conflict.is_merge {
        "conflict.folder"
      } else {
        "conflict.file"
      },
      [("name", name)],
    );
    let details = [
      ("conflict.new", &conflict.source),
      ("conflict.old", &conflict.target),
    ]
    .map(|(key, path)| format!("{} {}", self.texts.tr(key), facts(path)))
    .join("\n");
    let for_all = gtk::CheckButton::with_label(&self.texts.tr("conflict.for_all"));
    let choice = |key: &str, chosen: Answer| {
      let (this, answer, for_all) = (Rc::downgrade(self), answer.clone(), for_all.downgrade());
      button(&self.texts.tr(key), move || {
        let decision = Decision {
          answer: chosen,
          for_all: for_all.upgrade().is_some_and(|check| check.is_active()),
        };
        let _ = answer.try_send(decision);
        if let Some(window) = this.upgrade() {
          window.close_prompt();
        }
      })
    };
    let mut buttons = vec![
      choice("conflict.skip", Answer::Skip),
      choice("conflict.rename", Answer::Rename),
    ];
    if conflict.can_replace {
      let replace = choice(
        if conflict.is_merge {
          "conflict.merge"
        } else {
          "action.replace"
        },
        Answer::Replace,
      );
      replace.add_css_class("files-danger");
      buttons.push(replace);
    }
    buttons.push(choice("action.cancel", Answer::Cancel));
    self.prompt.choose(
      &format!("{question}\n{details}"),
      Some(for_all.upcast_ref()),
      &buttons,
    );
  }

  /// Files dropped from here or from another application.
  pub fn drop_files(
    self: &Rc<Self>,
    files: Vec<PathBuf>,
    folder: PathBuf,
    actions: gdk::DragAction,
  ) {
    let Some(first) = files.first() else { return };
    // Control and Shift leave one action; without them, files move inside a
    // disk and are copied to another one.
    let kind = match (
      actions.contains(gdk::DragAction::COPY),
      actions.contains(gdk::DragAction::MOVE),
    ) {
      (false, true) => Transfer::Move,
      (true, true) if is_same_disk(first, &folder) => Transfer::Move,
      _ => Transfer::Copy,
    };
    if files.contains(&folder) {
      return;
    }
    self.transfer(kind, files, folder);
  }

  fn paste(self: &Rc<Self>, is_link: bool) {
    let Some(folder) = self.pane().folder() else {
      return;
    };
    let clipboard = self.window.clipboard();
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let files = clipboard::read(&clipboard).await;
      let (Some(window), Some(files)) = (this.upgrade(), files) else {
        return;
      };
      let kind = match (is_link, files.is_cut) {
        (true, _) => Transfer::Link,
        (false, true) => Transfer::Move,
        (false, false) => Transfer::Copy,
      };
      if kind == Transfer::Move {
        // Cut files can be pasted once.
        let _ = clipboard.set_content(gdk::ContentProvider::NONE);
        window.mark_cut(Vec::new());
      }
      window.transfer(kind, files.paths, folder);
    });
  }

  fn duplicate(self: &Rc<Self>) {
    let paths = self.pane().selected_paths();
    // Files of a search may be in several folders.
    let mut folders: Vec<&Path> = paths.iter().filter_map(|path| path.parent()).collect();
    folders.sort_unstable();
    folders.dedup();
    for folder in folders {
      let sources = paths
        .iter()
        .filter(|path| path.parent() == Some(folder))
        .cloned()
        .collect();
      self.transfer(Transfer::Copy, sources, folder.to_path_buf());
    }
  }

  fn transfer_to_other(self: &Rc<Self>, kind: Transfer) {
    if let Some(folder) = self.other_pane().and_then(|other| other.folder()) {
      self.transfer(kind, self.pane().selected_paths(), folder);
    }
  }

  fn copy_paths(&self) {
    let text: Vec<_> = self
      .pane()
      .selected_paths()
      .iter()
      .map(|path| path.to_string_lossy().into_owned())
      .collect();
    self.window.clipboard().set_text(&text.join("\n"));
    self.mark_cut(Vec::new());
  }

  pub fn trash(self: &Rc<Self>, paths: Vec<PathBuf>) {
    if !paths.is_empty() {
      self.begin("job.trash", Task::Trash(paths));
    }
  }

  fn selected_trash(&self) -> Vec<Trashed> {
    self
      .pane()
      .selected()
      .into_iter()
      .filter_map(|item| item.trashed)
      .collect()
  }

  fn restore(self: &Rc<Self>) {
    self.begin("job.restore", Task::Restore(self.selected_trash()));
  }

  fn ask_delete(self: &Rc<Self>) {
    let selected = self.pane().selected();
    let task = if self.pane().place() == Place::Trash {
      Task::Discard(self.selected_trash())
    } else {
      Task::Delete(self.pane().selected_paths())
    };
    let question = match selected.as_slice() {
      [item] => self
        .texts
        .tr_args("delete.one", [("name", item.entry.label.clone())]),
      several => self
        .texts
        .tr_args("delete.several", [("count", several.len().to_string())]),
    };
    self.confirm(&question, "action.delete", "job.delete", task);
  }

  fn ask_empty_trash(self: &Rc<Self>) {
    let items: Vec<_> = self
      .pane()
      .items()
      .into_iter()
      .filter_map(|item| item.trashed)
      .collect();
    let question = self
      .texts
      .tr_args("trash.question", [("count", items.len().to_string())]);
    self.confirm(
      &question,
      "action.empty_trash",
      "job.delete",
      Task::Discard(items),
    );
  }

  fn confirm(self: &Rc<Self>, question: &str, accept: &str, title: &'static str, task: Task) {
    let (cancelled, accepted) = (Rc::downgrade(self), Rc::downgrade(self));
    self.prompt.confirm(
      question,
      &self.texts.tr(accept),
      &self.texts,
      move || {
        if let Some(window) = cancelled.upgrade() {
          window.close_prompt();
        }
      },
      move || {
        if let Some(window) = accepted.upgrade() {
          window.close_prompt();
          window.begin(title, task.clone());
        }
      },
    );
  }

  // Names.

  fn ask_name(
    self: &Rc<Self>,
    question: &str,
    initial: &str,
    accept: &str,
    on_name: impl Fn(&Rc<Self>, &str) + 'static,
  ) {
    let (cancelled, named) = (Rc::downgrade(self), Rc::downgrade(self));
    self.prompt.ask_name(
      &self.texts.tr(question),
      initial,
      &self.texts.tr(accept),
      &self.texts,
      move || {
        if let Some(window) = cancelled.upgrade() {
          window.close_prompt();
        }
      },
      move |name| {
        let Some(window) = named.upgrade() else {
          return;
        };
        if name::is_valid(OsStr::new(&name)) {
          on_name(&window, &name);
        } else {
          window.show_notice(&window.texts.tr("notice.bad_name"));
        }
      },
    );
  }

  /// Ends a question about a name: the prompt stays for a name that failed.
  fn named(self: &Rc<Self>, result: Result<(PathBuf, Task), Reason>) {
    match result {
      Ok((path, inverse)) => {
        self.close_prompt();
        self.undo.borrow_mut().push(inverse);
        self.redo.borrow_mut().clear();
        self.folders_changed(&[path]);
      }
      Err(reason) => self.show_notice(&failures::reason(&self.texts, &reason)),
    }
  }

  fn ask_new(self: &Rc<Self>, is_folder: bool) {
    let Some(folder) = self.pane().folder() else {
      return;
    };
    let question = if is_folder {
      "folder.name"
    } else {
      "file.name"
    };
    self.ask_name(question, "", "action.create", move |window, name| {
      let path = folder.join(name);
      let created = if is_folder {
        operation::create_folder(&path)
      } else {
        operation::create_file(&path)
      };
      window.named(created.map(|()| (path.clone(), Task::Trash(vec![path]))));
    });
  }

  fn rename(self: &Rc<Self>) {
    let selected = self.pane().selected();
    let [item] = selected.as_slice() else {
      self.rename_several(&selected);
      return;
    };
    let path = item.entry.path.clone();
    let shown = item.entry.label.clone();
    self.ask_name("rename.name", &item.entry.label, "action.rename", {
      move |window, name| {
        // Kept as it was shown, a name that is not UTF-8 keeps its bytes.
        let name = if name == shown {
          path.file_name().map_or_else(OsString::new, OsStr::to_owned)
        } else {
          name.into()
        };
        let renamed = operation::rename(&path, &name);
        window.named(renamed.map(|new| {
          window.icons.follow(&[Done {
            source: path.clone(),
            target: new.clone(),
            has_replaced: false,
          }]);
          let back = Task::MoveExactly(vec![(new.clone(), path.clone())]);
          (new, back)
        }));
      }
    });
  }

  fn rename_several(self: &Rc<Self>, items: &[Item]) {
    let this = Rc::downgrade(self);
    let (page, first) = rename::page(&self.texts, items, move |changes| {
      if let Some(window) = this.upgrade() {
        window.close_page();
        window.begin("action.rename", Task::Rename(changes));
      }
    });
    self.show_page(&self.texts.tr("action.rename"), &page);
    first.grab_focus();
  }

  fn ask_archive(self: &Rc<Self>) {
    let sources = self.pane().selected_paths();
    let Some(folder) = self.pane().folder() else {
      return;
    };
    let name = match sources.as_slice() {
      [only] => archive::stem(only).to_string_lossy().into_owned(),
      _ => bookmarks::name_of(&folder),
    };
    let initial = format!("{name}.{}", archive::FORMATS[0]);
    self.ask_name("archive.name", &initial, "action.compress", {
      move |window, name| {
        let is_known = archive::FORMATS
          .iter()
          .any(|format| name.len() > format.len() + 1 && name.ends_with(&format!(".{format}")));
        if !is_known {
          let formats = archive::FORMATS.join(", ");
          let text = window
            .texts
            .tr_args("archive.formats", [("formats", formats)]);
          window.show_notice(&text);
          return;
        }
        window.close_prompt();
        window.begin(
          "job.compress",
          Task::Compress {
            sources: sources.clone(),
            target: folder.join(name),
          },
        );
      }
    });
  }

  fn extract(self: &Rc<Self>) {
    let archives = self.pane().selected_paths();
    let folder = self
      .pane()
      .folder()
      .or_else(|| archives.first()?.parent().map(Path::to_path_buf));
    if let Some(folder) = folder {
      self.begin("job.extract", Task::Extract { archives, folder });
    }
  }

  // Places.

  fn toggle_favorite(&self) {
    let selected = self.selected_folders();
    let folder = match selected.as_slice() {
      [folder] => Some(folder.clone()),
      _ => self.pane().folder(),
    };
    if let Some(folder) = folder {
      self.set_favorite(&folder, !is_favorite(&folder));
    }
  }

  fn set_favorite(&self, folder: &Path, is_favorite: bool) {
    let changed = if is_favorite {
      bookmarks::add(folder)
    } else {
      bookmarks::remove(folder)
    };
    match changed {
      Ok(()) => {
        self.refresh_places();
        let key = if is_favorite {
          "notice.favorite_added"
        } else {
          "notice.favorite_removed"
        };
        self.show_news(&self.texts.tr(key));
      }
      Err(error) => {
        log::warn!("the favorites were not changed: {error}");
        self.show_notice(&self.texts.tr("notice.favorite_failed"));
      }
    }
  }

  pub fn mount(self: &Rc<Self>, volume: &gio::Volume) {
    let operation = gtk::MountOperation::new(Some(&self.window));
    let (this, volume) = (Rc::downgrade(self), volume.clone());
    glib::spawn_future_local(async move {
      let mounted = volume
        .mount_future(gio::MountMountFlags::NONE, Some(&operation))
        .await;
      let Some(window) = this.upgrade() else { return };
      match mounted {
        Ok(()) => {
          let path = volume
            .get_mount()
            .and_then(|mount| mount.default_location().path());
          if let Some(path) = path {
            window.go(Place::Folder(path));
          }
        }
        Err(error) => window.show_device_error(&error),
      }
    });
  }

  pub fn eject(self: &Rc<Self>, mount: &gio::Mount) {
    // A pane inside the device would keep it busy.
    if let Some(root) = mount.root().path() {
      let pane = self.pane();
      if pane
        .folder()
        .is_some_and(|folder| folder.starts_with(&root))
      {
        pane.go(Place::Folder(glib::home_dir()));
      }
    }
    let operation = gtk::MountOperation::new(Some(&self.window));
    let (this, mount) = (Rc::downgrade(self), mount.clone());
    glib::spawn_future_local(async move {
      let flags = gio::MountUnmountFlags::NONE;
      let name = mount.name();
      let left = if mount.can_eject() {
        mount
          .eject_with_operation_future(flags, Some(&operation))
          .await
      } else {
        mount
          .unmount_with_operation_future(flags, Some(&operation))
          .await
      };
      let Some(window) = this.upgrade() else { return };
      match left {
        Ok(()) => {
          let text = window
            .texts
            .tr_args("notice.ejected", [("name", name.into())]);
          window.show_news(&text);
        }
        Err(error) => window.show_device_error(&error),
      }
    });
  }

  fn show_device_error(&self, error: &glib::Error) {
    // The user closed the question, or the system already told the problem.
    if !matches!(
      error.kind::<gio::IOErrorEnum>(),
      Some(gio::IOErrorEnum::FailedHandled | gio::IOErrorEnum::Cancelled)
    ) {
      self.show_notice(error.message());
    }
  }

  /// Opens an address, connecting to its server when needed. The files are
  /// reached through the folder GVfs makes for them.
  pub fn open_address(self: &Rc<Self>, address: &str) {
    let file = gio::File::for_uri(address.trim());
    match file.uri_scheme().as_deref() {
      Some("trash") => return self.go(Place::Trash),
      Some("recent") => return self.go(Place::Recent),
      _ => {}
    }
    if let Some(path) = file.path() {
      self.go(Place::Folder(path));
      return;
    }
    let operation = gtk::MountOperation::new(Some(&self.window));
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let mounted = file
        .mount_enclosing_volume_future(gio::MountMountFlags::NONE, Some(&operation))
        .await;
      let Some(window) = this.upgrade() else { return };
      let is_mounted = match &mounted {
        Ok(()) => true,
        Err(error) => error.matches(gio::IOErrorEnum::AlreadyMounted),
      };
      match (file.path(), mounted) {
        (Some(path), _) if is_mounted => window.go(Place::Folder(path)),
        (None, _) if is_mounted => window.show_notice(&window.texts.tr("notice.no_fuse")),
        (_, Err(error)) => window.show_device_error(&error),
        _ => {}
      }
    });
  }

  // Menus.

  pub fn show_files_menu(self: &Rc<Self>, is_on_file: bool, at: (f64, f64)) {
    let pane = self.pane();
    let selected = if is_on_file {
      pane.selected()
    } else {
      Vec::new()
    };
    let context = menus::Context {
      selected: selected.len(),
      is_folder: selected.iter().all(|item| item.entry.is_folder),
      has_folders: selected.iter().any(|item| item.entry.is_folder),
      is_archive: !selected.is_empty() && self.can_run(Action::Extract),
      is_trash: pane.place() == Place::Trash,
      has_folder: pane.folder().is_some(),
      can_paste: self.can_run(Action::Paste),
      is_split: self.other_pane().is_some(),
      can_undo: self.can_run(Action::Undo),
    };
    let menu = menus::menu(&self.texts, &menus::files_groups(context));
    self.pop_up(pane.files().widget(), &menu, at);
  }

  /// The menu key: a menu for what is chosen, next to it.
  pub fn show_menu_at_focus(self: &Rc<Self>) {
    let pane = self.pane();
    let is_on_file = !pane.selected().is_empty();
    self.show_files_menu(is_on_file, pane.files().focus_point());
  }

  /// The menu of one place in the side list.
  pub fn show_place_menu(self: &Rc<Self>, place: Place, is_favorite: bool, at: (f64, f64)) {
    let menu = gio::Menu::new();
    let actions = gio::SimpleActionGroup::new();
    let add = |name: &str, key: &str, run: PlaceCommand| {
      menu.append(Some(&self.texts.tr(key)), Some(&format!("place.{name}")));
      let action = gio::SimpleAction::new(name, None);
      let this = Rc::downgrade(self);
      action.connect_activate(move |_, _| {
        if let Some(window) = this.upgrade() {
          run(&window);
        }
      });
      actions.add_action(&action);
    };
    let opened = place.clone();
    add(
      "tab",
      "action.open_tab",
      Box::new(move |window| window.add_tab(opened.clone(), Vec::new())),
    );
    match place {
      Place::Folder(folder) => {
        let opened = folder.clone();
        add(
          "window",
          "action.open_window",
          Box::new(move |window| window.new_window(&opened)),
        );
        if is_favorite {
          add(
            "remove",
            "action.remove_favorite",
            Box::new(move |window| window.set_favorite(&folder, false)),
          );
        }
      }
      Place::Trash if trash::has_items() => add(
        "empty",
        "action.empty_trash",
        Box::new(|window| {
          window.go(Place::Trash);
          window.empty_trash_when_read();
        }),
      ),
      _ => {}
    }
    let list = self.places_list();
    list.insert_action_group("place", Some(&actions));
    self.pop_up(list, &menu, at);
  }

  /// The question tells how many files there are, so they are read first.
  fn empty_trash_when_read(self: &Rc<Self>) {
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let items = gio::spawn_blocking(trash::list).await;
      let Some(window) = this.upgrade() else { return };
      let items: Vec<_> = items
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| item.trashed)
        .collect();
      let question = window
        .texts
        .tr_args("trash.question", [("count", items.len().to_string())]);
      window.confirm(
        &question,
        "action.empty_trash",
        "job.delete",
        Task::Discard(items),
      );
    });
  }

  fn pop_up(&self, parent: &impl IsA<gtk::Widget>, menu: &gio::Menu, at: (f64, f64)) {
    let popover = gtk::PopoverMenu::from_model(Some(menu));
    popover.set_parent(parent);
    popover.set_has_arrow(false);
    // Beside the point the menu slides up to fit the screen. Below or above it,
    // it would be cut to the space that is left there.
    popover.set_position(if parent.direction() == gtk::TextDirection::Rtl {
      gtk::PositionType::Left
    } else {
      gtk::PositionType::Right
    });
    popover.set_valign(gtk::Align::Start);
    // Whole pixels are enough to place a menu.
    #[expect(clippy::cast_possible_truncation)]
    popover.set_pointing_to(Some(&gdk::Rectangle::new(at.0 as i32, at.1 as i32, 1, 1)));
    popover.connect_closed(|popover| {
      let popover = popover.clone();
      // The chosen command runs after the menu closes.
      glib::idle_add_local_once(move || popover.unparent());
    });
    popover.popup();
    // GTK measures the menu before its style applies, and the last command
    // would be out of sight.
    glib::idle_add_local_once(move || {
      popover.queue_resize();
      popover.present();
    });
  }
}

fn is_favorite(folder: &Path) -> bool {
  bookmarks::load().iter().any(|(path, _)| path == folder)
}

/// Size and date of a file, to compare two of them.
fn facts(path: &Path) -> String {
  let Ok(metadata) = path.symlink_metadata() else {
    return String::new();
  };
  let date = metadata
    .modified()
    .ok()
    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
    .and_then(|time| i64::try_from(time.as_secs()).ok())
    .and_then(|seconds| glib::DateTime::from_unix_local(seconds).ok())
    .and_then(|time| time.format("%x %X").ok())
    .map(String::from)
    .unwrap_or_default();
  if metadata.is_dir() {
    return date;
  }
  format!("{}, {date}", glib::format_size(metadata.len()))
}
