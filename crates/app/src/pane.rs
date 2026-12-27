//! One folder on screen: where it is, what it shows and what is chosen.

use argvus_files_core::history::History;
use argvus_files_core::operation::{Cancel, free_space};
use argvus_files_core::preferences::Preferences;
use argvus_files_core::search::{End, Query, search};
use argvus_files_core::texts::Texts;
use argvus_files_platform::item::{Item, read_paths, read_whole_items};
use argvus_files_platform::{bookmarks, trash};
use argvus_files_widgets::controls::column;
use argvus_files_widgets::folder_view::{Event, FolderView};
use argvus_files_widgets::icons::Icons;
use argvus_files_widgets::places::Place;
use argvus_files_widgets::recent::recent_files;
use argvus_files_widgets::watch::FolderWatch;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

/// Files a search below finds are shown together at this pace.
const FOUND_TIME: Duration = Duration::from_millis(150);

pub enum PaneEvent {
  /// Enter or a double click on a file.
  Activated(PathBuf),
  /// Another place is open.
  Moved,
  /// Other files are shown or chosen.
  Changed,
  Focused,
  Menu {
    path: Option<PathBuf>,
    at: (f64, f64),
  },
  Dropped {
    files: Vec<PathBuf>,
    folder: Option<PathBuf>,
    actions: gdk::DragAction,
  },
  /// i18n key of something the user has to know.
  Notice(&'static str),
}

type OnEvent = Box<dyn Fn(&Rc<Pane>, PaneEvent)>;

struct State {
  history: History<Place>,
  /// Everything read from the open place, before the filters.
  items: Vec<Item>,
  /// Part of the names that are shown.
  search: String,
  /// What a search below found; `None` when the open folder is shown.
  found: Option<Vec<Item>>,
}

pub struct Pane {
  root: gtk::Box,
  /// Names the folder when two panes are side by side.
  header: gtk::Label,
  files: FolderView,
  texts: Rc<Texts>,
  preferences: Rc<RefCell<Preferences>>,
  state: RefCell<State>,
  /// Number of the last reading asked for; older answers are dropped.
  reading: Cell<u64>,
  is_reading: Cell<bool>,
  free: Cell<Option<u64>>,
  watch: RefCell<Option<FolderWatch>>,
  searching: RefCell<Cancel>,
  on_event: OnEvent,
}

impl Pane {
  pub fn new(
    place: Place,
    texts: &Rc<Texts>,
    icons: &Rc<Icons>,
    preferences: &Rc<RefCell<Preferences>>,
    on_event: impl Fn(&Rc<Self>, PaneEvent) + 'static,
  ) -> Rc<Self> {
    let pane = Rc::new_cyclic(|this: &std::rc::Weak<Self>| {
      let reported = this.clone();
      let files = FolderView::new(texts, icons, true, true, move |event| {
        if let Some(pane) = reported.upgrade() {
          pane.files_changed(event);
        }
      });
      let root = column(6);
      let header = gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::Start)
        .css_classes(["files-pane-name"])
        .visible(false)
        .build();
      root.append(&header);
      root.append(files.widget());
      Self {
        root,
        header,
        files,
        texts: Rc::clone(texts),
        preferences: Rc::clone(preferences),
        state: RefCell::new(State {
          history: History::new(place),
          items: Vec::new(),
          search: String::new(),
          found: None,
        }),
        reading: Cell::default(),
        is_reading: Cell::default(),
        free: Cell::default(),
        watch: RefCell::default(),
        searching: RefCell::default(),
        on_event: Box::new(on_event),
      }
    });
    let focus = gtk::EventControllerFocus::new();
    let this = Rc::downgrade(&pane);
    focus.connect_enter(move |_| {
      if let Some(pane) = this.upgrade() {
        pane.report(PaneEvent::Focused);
      }
    });
    pane.root.add_controller(focus);
    pane.apply_preferences();
    pane
  }

  fn report(self: &Rc<Self>, event: PaneEvent) {
    (self.on_event)(self, event);
  }

  pub fn widget(&self) -> &gtk::Box {
    &self.root
  }

  pub fn files(&self) -> &FolderView {
    &self.files
  }

  /// Shows the name of the folder, and whether the commands go to this pane.
  pub fn show_header(&self, is_shown: bool, is_active: bool) {
    self.header.set_visible(is_shown);
    if is_active {
      self.header.add_css_class("files-current");
    } else {
      self.header.remove_css_class("files-current");
    }
  }

  /// Takes the view, the size and the order the user prefers.
  pub fn apply_preferences(&self) {
    let preferences = self.preferences.borrow();
    self.files.set_zoom(preferences.zoom());
    self.files.set_view(preferences.view);
    self.files.mark_sort(preferences.sort);
  }

  // Where it is.

  pub fn place(&self) -> Place {
    self.state.borrow().history.current().clone()
  }

  /// The open folder; `None` for the trash and the recent files.
  pub fn folder(&self) -> Option<PathBuf> {
    match self.place() {
      Place::Folder(folder) => Some(folder),
      Place::Recent | Place::Trash => None,
    }
  }

  /// A short name for tabs and titles.
  pub fn name(&self) -> String {
    match self.place() {
      Place::Recent => self.texts.tr("place.recent"),
      Place::Trash => self.texts.tr("place.trash"),
      Place::Folder(folder) if folder == glib::home_dir() => self.texts.tr("place.home"),
      Place::Folder(folder) => bookmarks::name_of(&folder),
    }
  }

  pub fn can_go_back(&self) -> bool {
    self.state.borrow().history.can_go_back()
  }

  pub fn can_go_forward(&self) -> bool {
    self.state.borrow().history.can_go_forward()
  }

  pub fn go(self: &Rc<Self>, place: Place) {
    self.go_selecting(place, Vec::new());
  }

  pub fn go_selecting(self: &Rc<Self>, place: Place, selected: Vec<PathBuf>) {
    self.state.borrow_mut().history.visit(place);
    self.load(selected);
  }

  pub fn go_back(self: &Rc<Self>) {
    let left = self.folder();
    let has_moved = self.state.borrow_mut().history.go_back();
    if has_moved {
      // The folder just left is where the user was.
      self.load(left.into_iter().collect());
    }
  }

  pub fn go_forward(self: &Rc<Self>) {
    let has_moved = self.state.borrow_mut().history.go_forward();
    if has_moved {
      self.load(Vec::new());
    }
  }

  pub fn go_up(self: &Rc<Self>) {
    if let Some(folder) = self.folder()
      && let Some(parent) = folder.parent()
    {
      self.go_selecting(Place::Folder(parent.to_path_buf()), vec![folder.clone()]);
    }
  }

  /// Shows the current place of the history.
  pub fn load(self: &Rc<Self>, selected: Vec<PathBuf>) {
    self.stop_search();
    {
      let mut state = self.state.borrow_mut();
      state.items.clear();
      state.search.clear();
    }
    let place = self.place();
    self.header.set_label(
      &self
        .folder()
        .map_or_else(|| self.name(), |folder| folder.display().to_string()),
    );
    self
      .files
      .show_locations(matches!(place, Place::Recent | Place::Trash));
    self.free.set(None);
    self.watch(&place);
    self.report(PaneEvent::Moved);
    self.read(selected, true);
  }

  fn watch(self: &Rc<Self>, place: &Place) {
    let this = Rc::downgrade(self);
    let on_change = move || {
      if let Some(pane) = this.upgrade() {
        pane.reload();
      }
    };
    self.watch.replace(match place {
      Place::Folder(folder) => FolderWatch::new(folder, on_change),
      Place::Trash => FolderWatch::for_file(&gio::File::for_uri("trash:///"), on_change),
      Place::Recent => None,
    });
  }

  /// Reads the place again, keeping what is chosen.
  pub fn reload(self: &Rc<Self>) {
    self.read(self.selected_paths(), false);
  }

  /// Reads the place again and chooses these files.
  pub fn reload_selecting(self: &Rc<Self>, selected: Vec<PathBuf>) {
    self.read(selected, true);
  }

  fn read(self: &Rc<Self>, selected: Vec<PathBuf>, is_new: bool) {
    let number = self.reading.get() + 1;
    self.reading.set(number);
    self.is_reading.set(true);
    let place = self.place();
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let items = read_place(place.clone()).await;
      let free = match &place {
        Place::Folder(folder) => {
          let folder = folder.clone();
          gio::spawn_blocking(move || free_space(&folder))
            .await
            .unwrap_or_default()
        }
        Place::Recent | Place::Trash => None,
      };
      let Some(pane) = this.upgrade() else { return };
      if pane.reading.get() != number {
        return;
      }
      pane.is_reading.set(false);
      pane.free.set(free);
      match items {
        Ok(items) => {
          pane.state.borrow_mut().items = items;
          pane.refresh(&selected);
          if is_new {
            pane.files.reveal();
            if pane.may_take_focus() {
              pane.files.grab_focus();
            }
          }
        }
        Err(error) => pane.failed(&error, &place),
      }
    });
    // A slow disk is told; a fast one shows nothing in between.
    let this = Rc::downgrade(self);
    glib::timeout_add_local_once(Duration::from_millis(400), move || {
      if let Some(pane) = this.upgrade()
        && pane.is_reading.get()
        && pane.reading.get() == number
        && is_new
      {
        pane.files.show_message(&pane.texts.tr("message.reading"));
      }
    });
  }

  fn failed(self: &Rc<Self>, error: &io::Error, place: &Place) {
    log::info!("the place cannot be read: {error}");
    if let Place::Folder(folder) = place
      && error.kind() == io::ErrorKind::NotFound
      && let Some(parent) = folder.ancestors().skip(1).find(|folder| folder.is_dir())
    {
      let parent = Place::Folder(parent.to_path_buf());
      self.state.borrow_mut().history.replace(parent);
      self.load(Vec::new());
      self.report(PaneEvent::Notice("notice.folder_gone"));
      return;
    }
    self.state.borrow_mut().items.clear();
    self.files.show_message(&self.texts.tr(match place {
      Place::Trash => "message.no_trash",
      _ => "message.unreadable",
    }));
    self.report(PaneEvent::Changed);
  }

  /// Whether nothing else is being written, so the files may take the keyboard.
  fn may_take_focus(&self) -> bool {
    self
      .root
      .root()
      .and_then(|window| window.focus())
      .is_none_or(|widget| widget.is_ancestor(&self.root) || widget.is::<gtk::Notebook>())
  }

  // What it shows.

  /// Applies the filters and the order to what was read.
  pub fn refresh(self: &Rc<Self>, selected: &[PathBuf]) {
    let state = self.state.borrow();
    let preferences = self.preferences.borrow();
    let is_ordered = *state.history.current() == Place::Recent;
    let query = Query::new(&state.search).filter(|_| state.found.is_none());
    let source = state.found.as_ref().unwrap_or(&state.items);
    let mut items: Vec<Item> = source
      .iter()
      .filter(|item| preferences.shows_hidden || !item.entry.is_hidden)
      .filter(|item| {
        query
          .as_ref()
          .is_none_or(|query| query.matches(&item.entry.label))
      })
      .cloned()
      .collect();
    if !is_ordered {
      items.sort_by(|left, right| preferences.compare(&left.entry, &right.entry));
    }
    if items.is_empty() {
      let message = if state.found.is_some() || !state.items.is_empty() {
        "message.no_match"
      } else if *state.history.current() == Place::Trash {
        "message.trash_empty"
      } else {
        "message.empty"
      };
      self.files.show_message(&self.texts.tr(message));
    } else {
      self.files.show(items, selected);
    }
    drop((state, preferences));
    self.report(PaneEvent::Changed);
  }

  pub fn selected(&self) -> Vec<Item> {
    self.files.selected()
  }

  pub fn selected_paths(&self) -> Vec<PathBuf> {
    self
      .selected()
      .into_iter()
      .map(|item| item.entry.path)
      .collect()
  }

  pub fn items(&self) -> Vec<Item> {
    self.state.borrow().items.clone()
  }

  fn files_changed(self: &Rc<Self>, event: Event) {
    match event {
      Event::Activated(path) => self.report(PaneEvent::Activated(path)),
      Event::SelectionChanged => self.report(PaneEvent::Changed),
      Event::Sorted(sort) => {
        self.preferences.borrow_mut().sort = sort;
        self.refresh(&self.selected_paths());
      }
      Event::Menu { path, at } => self.report(PaneEvent::Menu { path, at }),
      Event::Dropped {
        files,
        folder,
        actions,
      } => self.report(PaneEvent::Dropped {
        files,
        folder,
        actions,
      }),
    }
  }

  /// How many files there are and are chosen, and the free space.
  pub fn status(&self) -> String {
    let mut parts = Vec::new();
    let count = |key: &str, count: usize| self.texts.tr_args(key, [("count", count.to_string())]);
    let selected = self.selected();
    parts.push(count("status.items", self.files.count() as usize));
    if !selected.is_empty() {
      let size: u64 = selected
        .iter()
        .filter(|item| !item.entry.is_folder)
        .map(|item| item.entry.size)
        .sum();
      let mut chosen = count("status.selected", selected.len());
      if size > 0 {
        chosen.push_str(&format!(" ({})", glib::format_size(size)));
      }
      parts.push(chosen);
    }
    if let Some(free) = self.free.get() {
      let free = glib::format_size(free).to_string();
      parts.push(self.texts.tr_args("status.free", [("size", free)]));
    }
    parts.join("  ·  ")
  }

  // Search.

  pub fn search_text(&self) -> String {
    self.state.borrow().search.clone()
  }

  pub fn is_searching_below(&self) -> bool {
    self.state.borrow().found.is_some()
  }

  /// Shows the files whose names have `text`: at once in the open folder, or
  /// as they are found in the folders below it.
  pub fn search(self: &Rc<Self>, text: &str, is_below: bool) {
    let has_changed = {
      let mut state = self.state.borrow_mut();
      let has_changed = state.search != text || is_below != state.found.is_some();
      state.search = text.to_owned();
      has_changed
    };
    if !has_changed {
      return;
    }
    self.stop_search();
    if let (true, Some(folder), Some(query)) = (is_below, self.folder(), Query::new(text)) {
      self.search_below(folder, query);
    } else {
      self.show_locations();
      self.refresh(&self.selected_paths());
    }
  }

  fn show_locations(&self) {
    let is_shown = self.is_searching_below() || self.folder().is_none();
    self.files.show_locations(is_shown);
  }

  fn stop_search(&self) {
    self.searching.replace(Cancel::default()).request();
    self.state.borrow_mut().found = None;
  }

  fn search_below(self: &Rc<Self>, folder: PathBuf, query: Query) {
    self.state.borrow_mut().found = Some(Vec::new());
    self.show_locations();
    self.files.show_message(&self.texts.tr("message.searching"));
    let cancel = self.searching.borrow().clone();
    let with_hidden = self.preferences.borrow().shows_hidden;
    let (results, received) = async_channel::unbounded();
    let stop = cancel.clone();
    gio::spawn_blocking(move || {
      let mut batch = Vec::new();
      let mut last = std::time::Instant::now();
      let end = search(&folder, &query, with_hidden, &stop, |entry| {
        batch.push(Item::describe(entry));
        if last.elapsed() >= FOUND_TIME {
          last = std::time::Instant::now();
          let _ = results.send_blocking((std::mem::take(&mut batch), None));
        }
      });
      let _ = results.send_blocking((batch, Some(end)));
    });
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      while let Ok((batch, end)) = received.recv().await {
        let Some(pane) = this.upgrade() else {
          cancel.request();
          return;
        };
        if cancel.is_requested() {
          return;
        }
        let has_news = !batch.is_empty();
        if let Some(found) = &mut pane.state.borrow_mut().found {
          found.extend(batch);
        }
        if has_news || end.is_some() {
          pane.refresh(&pane.selected_paths());
        }
        if end == Some(End::Full) {
          pane.report(PaneEvent::Notice("notice.search_full"));
        }
      }
    });
  }
}

impl Drop for Pane {
  fn drop(&mut self) {
    self.searching.borrow().request();
  }
}

async fn read_place(place: Place) -> io::Result<Vec<Item>> {
  match place {
    Place::Folder(folder) => read_whole_items(&folder).await,
    Place::Recent => Ok(read_paths(recent_files()).await),
    Place::Trash => gio::spawn_blocking(|| trash::list().map_err(io::Error::other))
      .await
      .unwrap_or_else(|_| Err(io::Error::other("the trash reader stopped"))),
  }
}

/// Whether two paths are in the same disk, where moving is immediate.
pub fn is_same_disk(left: &Path, right: &Path) -> bool {
  use std::os::unix::fs::MetadataExt;
  let disk = |path: &Path| path.symlink_metadata().map(|metadata| metadata.dev()).ok();
  disk(left).is_some() && disk(left) == disk(right)
}
