//! The window: where the user is, and what each action does.

use crate::extras::Extras;
use crate::inspect::{Target, create_folder, free_paths, inspect};
use crate::prompt::Prompt;
use crate::wire::display_name;
use argvus_files_core::name;
use argvus_files_core::request::{Outcome, Purpose, Request, Selection};
use argvus_files_core::settings::{Settings, View};
use argvus_files_core::texts::Texts;
use argvus_files_widgets::controls::{
  button, column, field_name, icon_button, label, line, prepare_entry,
};
use argvus_files_widgets::folder_view::{Event, FolderView};
use argvus_files_widgets::item::{Item, read_items, read_paths};
use argvus_files_widgets::path_bar::PathBar;
use argvus_files_widgets::places::{Place, Places};
use argvus_files_widgets::style;
use argvus_theme_selector::picker;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Duration;

/// Largest size of the window; `picker` already limits it to the screen.
const LARGEST_SIZE: (i32, i32) = (1080, 700);
/// Changes in the folder are read together after this time.
const FOLDER_CHANGE_TIME: Duration = Duration::from_millis(400);
/// Time for the compositor to place the window.
const FLOAT_TIME: Duration = Duration::from_millis(200);
/// Recent files listed, newest first.
const LARGEST_RECENT: usize = 200;

/// Children of the stack that shows the path or the field to write one.
const STEPS: &str = "steps";
const WRITTEN: &str = "written";

/// Receives how the request ended.
type OnEnd = Box<dyn FnOnce(Outcome)>;

struct State {
  place: Place,
  back: Vec<Place>,
  forward: Vec<Place>,
  /// Everything read from `place`, before the filters.
  items: Vec<Item>,
  settings: Settings,
}

pub struct Chooser {
  window: gtk::Window,
  request: Request,
  texts: Texts,
  home: PathBuf,
  state: RefCell<State>,
  /// Number of the last folder asked for; older answers are dropped.
  reading: Cell<u64>,
  monitor: RefCell<Option<gio::FileMonitor>>,
  folder_change: RefCell<Option<glib::SourceId>>,
  on_end: RefCell<Option<OnEnd>>,
  files: FolderView,
  places: Places,
  path_bar: PathBar,
  path_stack: gtk::Stack,
  path_entry: gtk::Entry,
  search: gtk::SearchEntry,
  /// Name of the new file, only when one is saved.
  name: Option<gtk::Entry>,
  prompt: Prompt,
  extras: Extras,
  notice: gtk::Label,
  /// The questions and the buttons, hidden while the prompt has its own.
  bottom: gtk::Box,
  accept: gtk::Button,
  back: gtk::Button,
  forward: gtk::Button,
  up: gtk::Button,
  new_folder: gtk::Button,
  hidden: gtk::Button,
  view: gtk::Button,
}

impl Chooser {
  /// Builds the window. `on_end` is called once, when the user decides or the
  /// window closes.
  pub fn open(request: Request, texts: Texts, on_end: impl FnOnce(Outcome) + 'static) -> Rc<Self> {
    gtk::Widget::set_default_direction(if texts.is_right_to_left() {
      gtk::TextDirection::Rtl
    } else {
      gtk::TextDirection::Ltr
    });
    let settings = Settings::load();
    let chooser = Rc::new_cyclic(|this| Self::build(this, request, texts, settings, on_end));
    chooser.layout();
    chooser.connect_keys();
    // The window owns the chooser; everything else only points at it.
    let keep = RefCell::new(Some(Rc::clone(&chooser)));
    chooser.window.connect_close_request(move |_| {
      if let Some(chooser) = keep.take() {
        chooser.end(Outcome::Cancelled);
      }
      glib::Propagation::Proceed
    });
    chooser.start();
    chooser
  }

  fn build(
    this: &Weak<Self>,
    request: Request,
    texts: Texts,
    settings: Settings,
    on_end: impl FnOnce(Outcome) + 'static,
  ) -> Self {
    let act = |action: fn(&Rc<Self>)| {
      let this = this.clone();
      move || {
        if let Some(chooser) = this.upgrade() {
          action(&chooser);
        }
      }
    };
    let tool = |icon: &str, name: &str, action: fn(&Rc<Self>)| {
      icon_button(icon, &texts.tr(name), act(action))
    };
    let reported = this.clone();
    let files = FolderView::new(&texts, request.purpose.is_multiple(), move |event| {
      if let Some(chooser) = reported.upgrade() {
        chooser.files_changed(event);
      }
    });
    let opened = this.clone();
    let has_recent = matches!(request.purpose, Purpose::OpenFiles { .. });
    let places = Places::new(&texts, has_recent, move |place| {
      if let Some(chooser) = opened.upgrade() {
        chooser.go(place);
        chooser.focus_files();
      }
    });
    let opened = this.clone();
    let path_bar = PathBar::new(move |folder| {
      if let Some(chooser) = opened.upgrade() {
        chooser.go(Place::Folder(folder));
        chooser.focus_files();
      }
    });
    let filtered = this.clone();
    let extras = Extras::new(&request, &texts, move |_| {
      if let Some(chooser) = filtered.upgrade() {
        chooser.refresh(&[]);
      }
    });
    let accept = button("", act(|chooser| chooser.accept()));
    accept.add_css_class("files-accept");
    match &request.accept_label {
      // Applications mark the shortcut letter with an underline.
      Some(label) => {
        accept.set_use_underline(true);
        accept.set_label(label);
      }
      None => accept.set_label(&texts.tr(if request.purpose.wants_folder() {
        "action.choose"
      } else if request.purpose.is_save() {
        "action.save"
      } else {
        "action.open"
      })),
    }
    let name = matches!(request.purpose, Purpose::Save { .. }).then(|| {
      let entry = gtk::Entry::builder()
        .hexpand(true)
        .css_classes(["files-entry"])
        .build();
      prepare_entry(&entry, &texts.tr("save.name"));
      entry
    });
    let path_entry = gtk::Entry::builder()
      .hexpand(true)
      .css_classes(["files-entry"])
      .build();
    prepare_entry(&path_entry, &texts.tr("path.write"));
    let search = gtk::SearchEntry::builder()
      .placeholder_text(texts.tr("search.hint"))
      .width_chars(18)
      .css_classes(["argvus-search"])
      .build();
    prepare_entry(&search, &texts.tr("search.hint"));

    Self {
      window: gtk::Window::builder()
        .title(&request.title)
        .modal(request.is_modal)
        .build(),
      home: glib::home_dir(),
      state: RefCell::new(State {
        place: Place::Folder(PathBuf::from("/")),
        back: Vec::new(),
        forward: Vec::new(),
        items: Vec::new(),
        settings,
      }),
      reading: Cell::default(),
      monitor: RefCell::default(),
      folder_change: RefCell::default(),
      on_end: RefCell::new(Some(Box::new(on_end))),
      files,
      places,
      path_bar,
      path_stack: gtk::Stack::builder().hexpand(true).build(),
      path_entry,
      search,
      name,
      prompt: Prompt::new(),
      extras,
      notice: label("", &["files-notice"]),
      bottom: line(8),
      accept,
      back: tool("go-previous-symbolic", "action.back", |chooser| {
        chooser.go_back();
      }),
      forward: tool("go-next-symbolic", "action.forward", |chooser| {
        chooser.go_forward();
      }),
      up: tool("go-up-symbolic", "action.up", |chooser| chooser.go_up()),
      new_folder: tool("folder-new-symbolic", "action.new_folder", |chooser| {
        chooser.ask_new_folder();
      }),
      hidden: tool("view-reveal-symbolic", "action.hidden", |chooser| {
        chooser.toggle_hidden();
      }),
      view: tool("view-grid-symbolic", "action.view", |chooser| {
        chooser.toggle_view();
      }),
      request,
      texts,
    }
  }

  fn layout(self: &Rc<Self>) {
    picker::style_toplevel(&self.window, &self.texts.locale());
    self.window.add_css_class("files-window");
    let (width, height) = self.window.default_size();
    self
      .window
      .set_default_size(width.min(LARGEST_SIZE.0), height.clamp(1, LARGEST_SIZE.1));
    style::install(&self.window);
    let title = if self.request.title.is_empty() {
      self.texts.tr("title.default")
    } else {
      self.request.title.clone()
    };
    let panel = picker::panel(&self.window, &title);

    self
      .path_stack
      .add_named(self.path_bar.widget(), Some(STEPS));
    self.path_stack.add_named(&self.path_entry, Some(WRITTEN));
    let toolbar = line(6);
    for button in [&self.back, &self.forward, &self.up] {
      toolbar.append(button);
    }
    toolbar.append(&self.path_stack);
    for button in [&self.hidden, &self.view, &self.new_folder] {
      toolbar.append(button);
    }

    let content = column(10);
    content.add_css_class("files-content");
    content.append(&toolbar);
    content.append(self.files.widget());

    let body = line(12);
    body.set_vexpand(true);
    let side = column(10);
    side.append(&self.search);
    self.places.widget().set_vexpand(true);
    side.append(self.places.widget());
    body.append(&side);
    body.append(&content);
    panel.append(&body);

    if let Some(name) = &self.name {
      let row = line(8);
      row.append(&field_name(&self.texts.tr("save.name"), &[]));
      row.append(name);
      panel.append(&row);
    }
    self.notice.set_visible(false);
    panel.append(&self.notice);
    panel.append(self.prompt.widget());

    let bottom = &self.bottom;
    bottom.append(self.extras.widget());
    let this = Rc::downgrade(self);
    let cancel = button(&self.texts.tr("action.cancel"), move || {
      if let Some(chooser) = this.upgrade() {
        chooser.close();
      }
    });
    for button in [&cancel, &self.accept] {
      button.set_valign(gtk::Align::Center);
      bottom.append(button);
    }
    panel.append(bottom);
    let hint = |key: &str| self.texts.tr(key);
    picker::footer(
      &panel,
      &[
        ("Enter", &hint("hint.open")),
        ("Ctrl Enter", &hint("hint.accept")),
        ("Backspace", &hint("action.up")),
        ("Ctrl L", &hint("path.write")),
        ("Ctrl F", &hint("hint.search")),
        ("Ctrl H", &hint("action.hidden")),
        ("Ctrl Shift N", &hint("action.new_folder")),
        ("Esc", &hint("action.cancel")),
      ],
    );
  }

  /// Opens the first folder and gives the keyboard to the likely first step.
  fn start(self: &Rc<Self>) {
    {
      let state = self.state.borrow();
      self.files.set_view(state.settings.view);
      self.files.mark_sort(state.settings.sort);
    }
    self.show_toggles();
    let last = self.state.borrow().settings.last_folder.clone();
    let first = [self.request.folder.clone(), last]
      .into_iter()
      .flatten()
      .find(|folder| folder.is_dir())
      .unwrap_or_else(|| self.home.clone());
    self.load(Place::Folder(first), Vec::new());
    if let (Some(entry), Purpose::Save { name }) = (&self.name, &self.request.purpose) {
      entry.set_text(&display_name(name));
      let this = Rc::downgrade(self);
      entry.connect_changed(move |_| {
        if let Some(chooser) = this.upgrade() {
          chooser.hide_notice();
          chooser.update_accept();
        }
      });
      let this = Rc::downgrade(self);
      entry.connect_activate(move |_| {
        if let Some(chooser) = this.upgrade() {
          chooser.accept();
        }
      });
    }
    self.update_accept();
  }

  /// Shows the window over the one of the application, when it is known.
  pub fn present(&self, parent: Option<&str>) {
    self.float();
    WidgetExt::realize(&self.window);
    if let (Some(parent), Some(surface)) = (
      parent,
      self
        .window
        .surface()
        .and_downcast::<gdk_wayland::WaylandToplevel>(),
    ) && !surface.set_transient_for_exported(parent)
    {
      log::warn!("the window of the application was not found");
    }
    self.window.present();
    if let Some(entry) = &self.name {
      entry.grab_focus();
      // The extension is rarely what changes.
      let text = entry.text();
      let stem = Path::new(text.as_str())
        .file_stem()
        .map_or(0, |stem| stem.to_string_lossy().chars().count());
      entry.select_region(0, i32::try_from(stem).unwrap_or(-1));
    }
  }

  /// Asks the compositor for a floating window. Tiling compositors float the
  /// windows that appear with a fixed size, and an application may not tell
  /// which window is its own; the size is free again once it is on screen.
  fn float(&self) {
    let (width, height) = self.window.default_size();
    self.window.set_size_request(width, height);
    self.window.set_resizable(false);
    self.window.connect_map(|window| {
      let window = window.downgrade();
      glib::timeout_add_local_once(FLOAT_TIME, move || {
        if let Some(window) = window.upgrade() {
          window.set_size_request(-1, -1);
          window.set_resizable(true);
        }
      });
    });
  }

  /// Closes without a choice; the request ends as cancelled.
  pub fn close(&self) {
    self.window.close();
  }

  fn end(&self, outcome: Outcome) {
    let Some(on_end) = self.on_end.take() else {
      return;
    };
    if let Some(source) = self.folder_change.take() {
      source.remove();
    }
    if let Some(monitor) = self.monitor.take() {
      monitor.cancel();
    }
    if matches!(outcome, Outcome::Selected(_))
      && let Place::Folder(folder) = &self.state.borrow().place
    {
      self.save_settings(Some(folder.clone()));
    }
    on_end(outcome);
  }

  fn finish(&self, paths: Vec<PathBuf>) {
    self.end(Outcome::Selected(Selection {
      paths,
      filter: self.extras.filter(),
      choices: self.extras.choices(),
      is_writable: self.extras.is_writable(),
    }));
    self.window.close();
  }

  /// Keeps the preferences. Another window may have changed the file, but each
  /// one writes the whole of what the user sees.
  fn save_settings(&self, last_folder: Option<PathBuf>) {
    let mut settings = self.state.borrow().settings.clone();
    if last_folder.is_some() {
      settings.last_folder = last_folder;
    }
    if let Err(error) = settings.save() {
      log::warn!("the preferences were not saved: {error}");
    }
  }

  // Where the user is.

  fn go(self: &Rc<Self>, place: Place) {
    self.go_selecting(place, Vec::new());
  }

  fn go_selecting(self: &Rc<Self>, place: Place, selected: Vec<PathBuf>) {
    {
      let mut state = self.state.borrow_mut();
      if state.place != place {
        let previous = state.place.clone();
        state.back.push(previous);
        state.forward.clear();
      }
    }
    self.load(place, selected);
  }

  fn go_back(self: &Rc<Self>) {
    let previous = {
      let mut state = self.state.borrow_mut();
      let previous = state.back.pop();
      if previous.is_some() {
        let current = state.place.clone();
        state.forward.push(current);
      }
      previous
    };
    if let Some(place) = previous {
      self.load(place, Vec::new());
    }
  }

  fn go_forward(self: &Rc<Self>) {
    let next = {
      let mut state = self.state.borrow_mut();
      let next = state.forward.pop();
      if next.is_some() {
        let current = state.place.clone();
        state.back.push(current);
      }
      next
    };
    if let Some(place) = next {
      self.load(place, Vec::new());
    }
  }

  fn go_up(self: &Rc<Self>) {
    if let Some(folder) = self.folder()
      && let Some(parent) = folder.parent()
    {
      self.go_selecting(Place::Folder(parent.to_path_buf()), vec![folder.clone()]);
    }
  }

  fn folder(&self) -> Option<PathBuf> {
    match &self.state.borrow().place {
      Place::Folder(folder) => Some(folder.clone()),
      Place::Recent => None,
    }
  }

  fn load(self: &Rc<Self>, place: Place, selected: Vec<PathBuf>) {
    self.prompt.close();
    self.hide_notice();
    self.show_path_steps();
    self.search.set_text("");
    {
      let mut state = self.state.borrow_mut();
      state.place = place.clone();
      state.items.clear();
      self.back.set_sensitive(!state.back.is_empty());
      self.forward.set_sensitive(!state.forward.is_empty());
    }
    self.places.mark(&place);
    match &place {
      Place::Folder(folder) => {
        self.path_bar.show(folder, &self.home);
        self.up.set_sensitive(folder.parent().is_some());
      }
      Place::Recent => {
        self.path_bar.show_name(&self.texts.tr("place.recent"));
        self.up.set_sensitive(false);
      }
    }
    self
      .new_folder
      .set_sensitive(matches!(place, Place::Folder(_)));
    self.watch(&place);
    self.read(selected, true);
  }

  /// Reads the open place and shows it. A place that was already shown keeps
  /// its position and the keyboard.
  fn read(self: &Rc<Self>, selected: Vec<PathBuf>, is_new: bool) {
    let number = self.reading.get() + 1;
    self.reading.set(number);
    let place = self.state.borrow().place.clone();
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let items = match place {
        Place::Folder(folder) => read_items(&folder).await,
        Place::Recent => Ok(read_paths(recent_files()).await),
      };
      let Some(chooser) = this.upgrade() else {
        return;
      };
      if chooser.reading.get() != number {
        return;
      }
      match items {
        Ok(items) => {
          chooser.state.borrow_mut().items = items;
          chooser.refresh(&selected);
          if is_new {
            chooser.files.reveal();
            if chooser.has_no_other_focus() {
              chooser.focus_files();
            }
          }
        }
        Err(error) => {
          log::info!("the folder cannot be read: {error}");
          chooser.state.borrow_mut().items.clear();
          chooser
            .files
            .show_message(&chooser.texts.tr("message.unreadable"));
          chooser.update_accept();
        }
      }
    });
  }

  /// Whether no field is being written, so the files may take the keyboard.
  fn has_no_other_focus(&self) -> bool {
    gtk::prelude::RootExt::focus(&self.window)
      .is_none_or(|widget| !widget.is::<gtk::Text>() && !self.prompt.is_open())
  }

  fn focus_files(&self) {
    if !self.files.grab_focus() {
      self.places.grab_focus();
    }
  }

  /// Applies the filters and the order to what was read.
  fn refresh(&self, selected: &[PathBuf]) {
    let search = self.search.text().to_lowercase();
    let filter = self
      .extras
      .filter()
      .and_then(|position| self.request.filters.get(position));
    let state = self.state.borrow();
    let is_recent = state.place == Place::Recent;
    let mut items: Vec<Item> = state
      .items
      .iter()
      .filter(|item| state.settings.shows_hidden || !item.entry.is_hidden)
      .filter(|item| item.entry.is_folder || !self.request.purpose.wants_folder())
      .filter(|item| filter.is_none_or(|filter| item.passes(filter)))
      .filter(|item| search.is_empty() || item.entry.label.to_lowercase().contains(&search))
      .cloned()
      .collect();
    if !is_recent {
      let sort = state.settings.sort;
      items.sort_by(|left, right| sort.compare(&left.entry, &right.entry));
    }
    if items.is_empty() {
      let message = if state.items.is_empty() {
        "message.empty"
      } else {
        "message.no_match"
      };
      self.files.show_message(&self.texts.tr(message));
    } else {
      self.files.show(items, selected);
    }
    drop(state);
    self.update_accept();
  }

  fn watch(self: &Rc<Self>, place: &Place) {
    if let Some(monitor) = self.monitor.take() {
      monitor.cancel();
    }
    let Place::Folder(folder) = place else {
      return;
    };
    let monitor = gio::File::for_path(folder)
      .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE);
    let monitor = match monitor {
      Ok(monitor) => monitor,
      Err(error) => {
        log::info!("the folder is not followed: {error}");
        return;
      }
    };
    let this = Rc::downgrade(self);
    monitor.connect_changed(move |_, _, _, _| {
      if let Some(chooser) = this.upgrade() {
        chooser.folder_changed();
      }
    });
    self.monitor.replace(Some(monitor));
  }

  fn folder_changed(self: &Rc<Self>) {
    // A reading already waits; a folder that changes all the time is still
    // read at this pace.
    if self.folder_change.borrow().is_some() {
      return;
    }
    let this = Rc::downgrade(self);
    let source = glib::timeout_add_local_once(FOLDER_CHANGE_TIME, move || {
      if let Some(chooser) = this.upgrade() {
        chooser.folder_change.replace(None);
        chooser.read(chooser.selected_paths(), false);
      }
    });
    self.folder_change.replace(Some(source));
  }

  // What the user does.

  fn files_changed(self: &Rc<Self>, event: Event) {
    match event {
      Event::Activated(path) => self.activate(&path),
      Event::SelectionChanged => {
        self.hide_notice();
        if let (Some(entry), [item]) = (&self.name, self.files.selected().as_slice())
          && !item.entry.is_folder
        {
          entry.set_text(&item.entry.label);
        }
        self.update_accept();
      }
      Event::Sorted(sort) => {
        self.state.borrow_mut().settings.sort = sort;
        self.save_settings(None);
        self.refresh(&self.selected_paths());
      }
    }
  }

  /// Enter or a double click: opens a folder, chooses a file.
  fn activate(self: &Rc<Self>, path: &Path) {
    let is_folder = self
      .state
      .borrow()
      .items
      .iter()
      .any(|item| item.entry.path == path && item.entry.is_folder);
    if is_folder {
      self.go(Place::Folder(path.to_path_buf()));
      return;
    }
    match &self.request.purpose {
      Purpose::Save { .. } => self.save_as(path.to_path_buf()),
      // With several files chosen, Enter on one of them opens them all.
      _ if self.files.is_selected(path) => self.accept(),
      _ => self.finish(vec![path.to_path_buf()]),
    }
  }

  fn accept(self: &Rc<Self>) {
    if self.prompt.is_open() || !self.accept.is_sensitive() {
      return;
    }
    match &self.request.purpose {
      Purpose::OpenFiles { .. } => {
        let selected = self.files.selected();
        let files: Vec<_> = selected
          .iter()
          .filter(|item| !item.entry.is_folder)
          .map(|item| item.entry.path.clone())
          .collect();
        if !files.is_empty() {
          self.finish(files);
        } else if let [folder] = selected.as_slice() {
          self.go(Place::Folder(folder.entry.path.clone()));
        }
      }
      Purpose::OpenFolders { .. } => {
        let folders = self.selected_paths();
        if folders.is_empty() {
          self.finish(self.folder().into_iter().collect());
        } else {
          self.finish(folders);
        }
      }
      Purpose::Save { .. } => {
        if let (Some(folder), Some(entry)) = (self.folder(), &self.name) {
          let text = entry.text();
          let path = if name::is_valid(OsStr::new(text.as_str())) {
            // A name that starts with `~` is a name, not the home folder.
            folder.join(self.original_name(&text))
          } else {
            name::resolve(&text, &folder, &self.home)
          };
          self.save_as(path);
        }
      }
      Purpose::SaveMany { names } => self.save_many(names.clone()),
    }
  }

  /// The bytes of the suggested name, when the user kept it as it was shown.
  fn original_name(&self, text: &str) -> PathBuf {
    match &self.request.purpose {
      Purpose::Save { name } if display_name(name) == text => name.into(),
      _ => text.into(),
    }
  }

  fn save_as(self: &Rc<Self>, path: PathBuf) {
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let target = inspect(path.clone()).await;
      let Some(chooser) = this.upgrade() else {
        return;
      };
      match target {
        Target::Free => chooser.finish(vec![path]),
        Target::Folder => {
          chooser.go(Place::Folder(path));
          chooser.focus_files();
        }
        Target::File => chooser.confirm_replace(path),
        Target::ReadOnly => chooser.show_notice("notice.read_only"),
        Target::NoFolder => chooser.show_notice("notice.no_folder"),
      }
    });
  }

  fn confirm_replace(self: &Rc<Self>, path: PathBuf) {
    let name = path.file_name().map(display_name).unwrap_or_default();
    let question = self.texts.tr_args("save.replace", [("name", name)]);
    let (cancelled, accepted) = (Rc::downgrade(self), Rc::downgrade(self));
    self.prompt.confirm(
      &question,
      &self.texts.tr("action.replace"),
      &self.texts,
      move || {
        if let Some(chooser) = cancelled.upgrade() {
          chooser.close_prompt();
        }
      },
      move || {
        if let Some(chooser) = accepted.upgrade() {
          chooser.finish(vec![path.clone()]);
        }
      },
    );
    self.update_accept();
  }

  fn save_many(self: &Rc<Self>, names: Vec<std::ffi::OsString>) {
    let folder = match self.files.selected().as_slice() {
      [item] => Some(item.entry.path.clone()),
      _ => self.folder(),
    };
    let Some(folder) = folder else { return };
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let paths = free_paths(folder, names).await;
      let Some(chooser) = this.upgrade() else {
        return;
      };
      match paths {
        Some(paths) => chooser.finish(paths),
        None => chooser.show_notice("notice.read_only"),
      }
    });
  }

  fn ask_new_folder(self: &Rc<Self>) {
    if self.folder().is_none() {
      return;
    }
    let (cancelled, named) = (Rc::downgrade(self), Rc::downgrade(self));
    self.prompt.ask_name(
      &self.texts.tr("folder.name"),
      &self.texts.tr("action.create"),
      &self.texts,
      move || {
        if let Some(chooser) = cancelled.upgrade() {
          chooser.close_prompt();
        }
      },
      move |name| {
        if let Some(chooser) = named.upgrade() {
          chooser.create_folder(&name);
        }
      },
    );
    self.update_accept();
  }

  fn create_folder(self: &Rc<Self>, name: &str) {
    let Some(folder) = self.folder() else { return };
    if !name::is_valid(OsStr::new(name)) {
      self.show_notice("notice.bad_name");
      return;
    }
    let path = folder.join(name);
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let created = create_folder(path.clone()).await;
      let Some(chooser) = this.upgrade() else {
        return;
      };
      match created {
        Ok(()) => {
          chooser.go(Place::Folder(path));
          chooser.focus_after_prompt();
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
          chooser.show_notice("notice.exists");
        }
        Err(error) => {
          log::info!("the folder was not created: {error}");
          chooser.show_notice("notice.read_only");
        }
      }
    });
  }

  fn toggle_hidden(&self) {
    {
      let settings = &mut self.state.borrow_mut().settings;
      settings.shows_hidden = !settings.shows_hidden;
    }
    self.save_settings(None);
    self.show_toggles();
    self.refresh(&self.selected_paths());
  }

  fn toggle_view(&self) {
    let view = {
      let settings = &mut self.state.borrow_mut().settings;
      settings.view = match settings.view {
        View::List => View::Grid,
        View::Grid => View::List,
      };
      settings.view
    };
    self.save_settings(None);
    self.show_toggles();
    self.files.set_view(view);
    self.refresh(&self.selected_paths());
    self.focus_files();
  }

  fn show_toggles(&self) {
    let state = self.state.borrow();
    if state.settings.shows_hidden {
      self.hidden.add_css_class("files-active");
    } else {
      self.hidden.remove_css_class("files-active");
    }
    // The button shows the view it changes to.
    self.view.set_icon_name(match state.settings.view {
      View::List => "view-grid-symbolic",
      View::Grid => "view-list-symbolic",
    });
  }

  // The path written by hand.

  fn write_path(&self, text: Option<&str>) {
    let written = text.map_or_else(
      || {
        self.folder().map_or_else(String::new, |folder| {
          let mut text = display_name(folder.as_os_str());
          if !text.ends_with('/') {
            text.push('/');
          }
          text
        })
      },
      str::to_owned,
    );
    self.path_entry.set_text(&written);
    self.path_stack.set_visible_child_name(WRITTEN);
    self.path_entry.grab_focus();
    self.path_entry.set_position(-1);
  }

  fn is_writing_path(&self) -> bool {
    self.path_stack.visible_child_name().as_deref() == Some(WRITTEN)
  }

  fn show_path_steps(&self) {
    self.path_stack.set_visible_child_name(STEPS);
  }

  fn open_written_path(self: &Rc<Self>) {
    let base = self.folder().unwrap_or_else(|| self.home.clone());
    let path = name::resolve(&self.path_entry.text(), &base, &self.home);
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let target = inspect(path.clone()).await;
      let Some(chooser) = this.upgrade() else {
        return;
      };
      let exists = target != Target::NoFolder && path.symlink_metadata().is_ok();
      if target == Target::Folder {
        chooser.go(Place::Folder(path));
        chooser.focus_files();
      } else if let (true, Some(parent)) = (exists || chooser.name.is_some(), path.parent())
        && target != Target::NoFolder
      {
        chooser.go_selecting(Place::Folder(parent.to_path_buf()), vec![path.clone()]);
        if let (Some(entry), Some(name)) = (&chooser.name, path.file_name()) {
          entry.set_text(&display_name(name));
          entry.grab_focus();
        } else {
          chooser.focus_files();
        }
      } else {
        chooser.show_notice("notice.not_found");
      }
    });
  }

  // Keys.

  fn connect_keys(self: &Rc<Self>) {
    let this = Rc::downgrade(self);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, modifiers| {
      if this
        .upgrade()
        .is_some_and(|chooser| chooser.press(key, modifiers))
      {
        glib::Propagation::Stop
      } else {
        glib::Propagation::Proceed
      }
    });
    self.window.add_controller(keys);

    // Letters typed over the files look for a name.
    self
      .search
      .set_key_capture_widget(Some(self.files.widget()));
    // The field takes the keyboard then: the list would use the space bar to
    // choose a file.
    self.search.connect_search_started(|search| {
      if let Some(text) = search.delegate().and_downcast::<gtk::Text>() {
        text.grab_focus_without_selecting();
      }
    });
    let this = Rc::downgrade(self);
    self.search.connect_search_changed(move |_| {
      if let Some(chooser) = this.upgrade() {
        chooser.refresh(&chooser.selected_paths());
      }
    });
    let this = Rc::downgrade(self);
    self.search.connect_activate(move |_| {
      if let Some(chooser) = this.upgrade() {
        chooser.focus_files();
      }
    });
    let this = Rc::downgrade(self);
    self.path_entry.connect_activate(move |_| {
      if let Some(chooser) = this.upgrade() {
        chooser.open_written_path();
      }
    });
  }

  /// Returns whether the key was used.
  fn press(self: &Rc<Self>, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    use gdk::ModifierType as Modifier;
    let held = modifiers & (Modifier::CONTROL_MASK | Modifier::ALT_MASK | Modifier::SHIFT_MASK);
    if key == gdk::Key::Escape {
      self.escape();
      return true;
    }
    if held == Modifier::ALT_MASK {
      match key {
        gdk::Key::Up | gdk::Key::KP_Up => self.go_up(),
        gdk::Key::Left | gdk::Key::KP_Left => self.go_back(),
        gdk::Key::Right | gdk::Key::KP_Right => self.go_forward(),
        gdk::Key::Home | gdk::Key::KP_Home => self.go(Place::Folder(self.home.clone())),
        _ => return false,
      }
      return true;
    }
    if held == Modifier::CONTROL_MASK | Modifier::SHIFT_MASK && key.to_lower() == gdk::Key::n {
      self.ask_new_folder();
      return true;
    }
    if held == Modifier::CONTROL_MASK {
      match key.to_lower() {
        gdk::Key::Return | gdk::Key::KP_Enter => self.accept(),
        gdk::Key::l => self.write_path(None),
        gdk::Key::f => {
          self.search.grab_focus();
        }
        gdk::Key::h => self.toggle_hidden(),
        gdk::Key::g => self.toggle_view(),
        _ => return false,
      }
      return true;
    }
    if key == gdk::Key::F5 {
      self.read(self.selected_paths(), false);
      return true;
    }
    // Down leaves the search with the files it found.
    if key == gdk::Key::Down && self.search.focus_child().is_some() {
      self.focus_files();
      return true;
    }
    if !self.files.has_focus() {
      return false;
    }
    match key {
      gdk::Key::BackSpace => self.go_up(),
      gdk::Key::slash => self.write_path(Some("/")),
      gdk::Key::asciitilde => self.write_path(Some("~")),
      _ => return false,
    }
    true
  }

  /// Leaves the innermost thing that is open; the window is the last one.
  fn escape(&self) {
    if self.prompt.is_open() {
      self.close_prompt();
    } else if self.is_writing_path() {
      self.show_path_steps();
      self.hide_notice();
      self.focus_files();
    } else if !self.search.text().is_empty() {
      self.search.set_text("");
      self.refresh(&[]);
      self.focus_files();
    } else {
      self.close();
    }
  }

  // Feedback.

  fn close_prompt(&self) {
    self.prompt.close();
    self.hide_notice();
    self.update_accept();
    self.focus_after_prompt();
  }

  fn focus_after_prompt(&self) {
    match &self.name {
      Some(entry) => {
        entry.grab_focus();
      }
      None => self.focus_files(),
    }
  }

  fn show_notice(&self, key: &str) {
    let text = self.texts.tr(key);
    self.notice.set_label(&text);
    self.notice.set_visible(true);
    self
      .notice
      .announce(&text, gtk::AccessibleAnnouncementPriority::Medium);
  }

  fn hide_notice(&self) {
    self.notice.set_visible(false);
  }

  fn selected_paths(&self) -> Vec<PathBuf> {
    self
      .files
      .selected()
      .into_iter()
      .map(|item| item.entry.path)
      .collect()
  }

  /// The button works only when there is something to choose.
  fn update_accept(&self) {
    let has_folder = self.folder().is_some();
    let can_accept = match &self.request.purpose {
      // One folder alone is opened; several cannot be.
      Purpose::OpenFiles { .. } => {
        let selected = self.files.selected();
        selected.len() == 1 || selected.iter().any(|item| !item.entry.is_folder)
      }
      Purpose::OpenFolders { .. } | Purpose::SaveMany { .. } => has_folder,
      Purpose::Save { .. } => {
        has_folder
          && self
            .name
            .as_ref()
            .is_some_and(|entry| !entry.text().is_empty())
      }
    };
    self
      .accept
      .set_sensitive(can_accept && !self.prompt.is_open());
    self.bottom.set_visible(!self.prompt.is_open());
  }
}

/// Files other applications opened lately, newest first.
fn recent_files() -> Vec<PathBuf> {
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
