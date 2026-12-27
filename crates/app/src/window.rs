//! The window: tabs, panes, the bars around them, and the keyboard.

use crate::Start;
use crate::actions::Action;
use crate::clipboard::Files;
use crate::jobs::Jobs;
use crate::menus::{self, RUN, SWITCHES};
use crate::pane::{Pane, PaneEvent};
use argvus_files_core::name;
use argvus_files_core::operation::{Cancel, Conflict, Decision};
use argvus_files_core::preferences::Preferences;
use argvus_files_core::settings::View;
use argvus_files_core::texts::Texts;
use argvus_files_platform::job::Task;
use argvus_files_widgets::controls::{
  column, icon_button, label, line, paragraph, prepare_entry, remove_children,
};
use argvus_files_widgets::icons::{self, Icons};
use argvus_files_widgets::path_bar::PathBar;
use argvus_files_widgets::places::{Place, PlaceEvent, Places};
use argvus_files_widgets::prompt::Prompt;
use argvus_files_widgets::style;
use argvus_theme_selector::picker;
use async_channel::Sender;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Duration;

/// Below this width the side list and the shortcuts leave the room to files.
const NARROW: i32 = 760;
/// Time a message stays on screen.
const NOTICE_TIME: Duration = Duration::from_secs(8);

/// Children of the stack in the bar.
const STEPS: &str = "steps";
const WRITTEN: &str = "written";
const SEARCH: &str = "search";
/// Children of the main stack.
const FILES: &str = "files";
const PAGE: &str = "page";

pub struct Tab {
  /// Holds the only pane, or the two of them with a handle between.
  root: gtk::Box,
  panes: RefCell<Vec<Rc<Pane>>>,
  active: Cell<usize>,
}

impl Tab {
  pub fn active(&self) -> Rc<Pane> {
    let panes = self.panes.borrow();
    Rc::clone(panes.get(self.active.get()).unwrap_or(&panes[0]))
  }

  /// The pane beside the active one.
  pub fn other(&self) -> Option<Rc<Pane>> {
    let panes = self.panes.borrow();
    (panes.len() > 1).then(|| Rc::clone(&panes[1 - self.active.get()]))
  }
}

pub struct Window {
  pub window: gtk::ApplicationWindow,
  pub texts: Rc<Texts>,
  pub icons: Rc<Icons>,
  pub preferences: Rc<RefCell<Preferences>>,
  pub jobs: Rc<Jobs>,
  pub prompt: Prompt,
  /// Tasks that take back the last ones, and do them again.
  pub undo: RefCell<Vec<Task>>,
  pub redo: RefCell<Vec<Task>>,
  /// Files cut here that still wait to be pasted.
  pub cut: RefCell<Vec<PathBuf>>,
  pub closed: RefCell<Vec<Place>>,
  pub page_cancel: RefCell<Option<Cancel>>,
  tabs: RefCell<Vec<Rc<Tab>>>,
  notebook: gtk::Notebook,
  main: gtk::Stack,
  page: gtk::Box,
  page_title: gtk::Label,
  body: gtk::Paned,
  places: Places,
  path_stack: gtk::Stack,
  path_bar: PathBar,
  path_entry: gtk::Entry,
  search: gtk::SearchEntry,
  search_below: gtk::ToggleButton,
  back: gtk::Button,
  forward: gtk::Button,
  up: gtk::Button,
  view: gtk::Button,
  notice: gtk::Label,
  status: gtk::Label,
  hints: gtk::Box,
  is_narrow: Cell<bool>,
  /// The taken name that an operation waits to hear about.
  pub asking: RefCell<Option<(Conflict, Sender<Decision>)>>,
  /// The user agreed to stop the running work.
  is_leaving: Cell<bool>,
}

impl Window {
  pub fn open(application: &gtk::Application, starts: &[Start], is_split: bool) {
    let texts = Rc::new(Texts::load());
    if texts.is_right_to_left() {
      gtk::Widget::set_default_direction(gtk::TextDirection::Rtl);
    }
    let preferences = Rc::new(RefCell::new(Preferences::load()));
    let window = Rc::new_cyclic(|this| Self::build(this, application, texts, preferences));
    window.layout();
    window.connect();
    window.start(starts, is_split);
    window.window.present();
    // GTK owns the window, and the window owns the rest.
    let keep = RefCell::new(Some(window.clone()));
    window.window.connect_destroy(move |_| drop(keep.take()));
  }

  fn build(
    this: &Weak<Self>,
    application: &gtk::Application,
    texts: Rc<Texts>,
    preferences: Rc<RefCell<Preferences>>,
  ) -> Self {
    let tool = |icon: &str, action: Action| {
      let this = this.clone();
      let command = action.command();
      let mut name = texts.tr(command.label);
      if let Some(key) = command.key_label() {
        name.push_str(&format!(" ({key})"));
      }
      icon_button(icon, &name, move || {
        if let Some(window) = this.upgrade() {
          window.run(action);
        }
      })
    };
    let opened = this.clone();
    let path_bar = PathBar::new(move |folder| {
      if let Some(window) = opened.upgrade() {
        window.pane().go(Place::Folder(folder));
      }
    });
    let chosen = this.clone();
    let places = Places::new(&texts, true, true, move |event| {
      if let Some(window) = chosen.upgrade() {
        window.place_event(event);
      }
    });
    let asked = this.clone();
    let jobs = Jobs::new(&texts, move |conflict, answer| {
      // Without the window the answer is dropped, which cancels the work.
      if let Some(window) = asked.upgrade() {
        window.queue_conflict(conflict, answer);
      }
    });
    let path_entry = gtk::Entry::builder()
      .hexpand(true)
      .css_classes(["files-entry"])
      .build();
    prepare_entry(&path_entry, &texts.tr("path.write"));
    let search = gtk::SearchEntry::builder()
      .placeholder_text(texts.tr("search.hint"))
      .hexpand(true)
      .css_classes(["argvus-search"])
      .build();
    prepare_entry(&search, &texts.tr("search.hint"));
    Self {
      window: gtk::ApplicationWindow::builder()
        .application(application)
        .title("ARGVUS Files")
        .icon_name(crate::APPLICATION_ID)
        .build(),
      jobs,
      prompt: Prompt::default(),
      undo: RefCell::default(),
      redo: RefCell::default(),
      cut: RefCell::default(),
      closed: RefCell::default(),
      page_cancel: RefCell::default(),
      tabs: RefCell::default(),
      notebook: gtk::Notebook::builder()
        .scrollable(true)
        .show_border(false)
        .show_tabs(false)
        .vexpand(true)
        .css_classes(["files-tabs"])
        .build(),
      main: gtk::Stack::builder().vexpand(true).build(),
      page: column(12),
      page_title: label("", &["heading"]),
      body: gtk::Paned::builder()
        .orientation(gtk::Orientation::Horizontal)
        .shrink_start_child(false)
        .resize_start_child(false)
        .build(),
      places,
      path_stack: gtk::Stack::builder().hexpand(true).build(),
      path_bar,
      path_entry,
      search,
      search_below: gtk::ToggleButton::builder()
        .label(texts.tr("search.below"))
        .css_classes(["files-button"])
        .build(),
      back: tool("go-previous-symbolic", Action::Back),
      forward: tool("go-next-symbolic", Action::Forward),
      up: tool("go-up-symbolic", Action::Up),
      view: tool("view-grid-symbolic", Action::View),
      notice: paragraph("", &["files-notice"]),
      status: gtk::Label::builder()
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["detail"])
        .build(),
      hints: column(0),
      is_narrow: Cell::default(),
      asking: RefCell::default(),
      is_leaving: Cell::default(),
      icons: Rc::new(Icons::load()),
      preferences,
      texts,
    }
  }

  fn layout(self: &Rc<Self>) {
    let window: &gtk::Window = self.window.upcast_ref();
    picker::style_toplevel(window, &self.texts.locale());
    window.add_css_class("files-window");
    style::install(window);
    // The compositor decides the size after this; there is nothing to keep.
    let (width, height) = picker::APPLICATION_WINDOW_SIZE;
    window.set_default_size(width, height);
    let panel = picker::panel(window, "Files");

    self
      .path_stack
      .add_named(self.path_bar.widget(), Some(STEPS));
    self.path_stack.add_named(&self.path_entry, Some(WRITTEN));
    let searching = line(6);
    searching.append(&self.search);
    searching.append(&self.search_below);
    self.path_stack.add_named(&searching, Some(SEARCH));

    let toolbar = line(4);
    // Room for the outline of the button that has the keyboard.
    toolbar.set_margin_top(4);
    for button in [&self.back, &self.forward, &self.up] {
      toolbar.append(button);
    }
    toolbar.append(&self.path_stack);
    let this = Rc::downgrade(self);
    let search = icon_button(
      "system-search-symbolic",
      &self.texts.tr("hint.search"),
      move || {
        if let Some(window) = this.upgrade() {
          window.run(Action::Search);
        }
      },
    );
    toolbar.append(&search);
    toolbar.append(&self.view);
    let menu = gtk::MenuButton::builder()
      .child(&icons::symbolic_image(&icons::symbolic(
        "open-menu-symbolic",
      )))
      .tooltip_text(self.texts.tr("action.menu"))
      .menu_model(&menus::menu(&self.texts, &menus::window_groups()))
      .css_classes(["files-menu"])
      .build();
    menu.update_property(&[gtk::accessible::Property::Label(
      &self.texts.tr("action.menu"),
    )]);
    toolbar.append(&menu);

    let content = column(8);
    content.add_css_class("files-content");
    content.append(&toolbar);
    content.append(&self.notebook);
    self.body.set_start_child(Some(self.places.widget()));
    self.body.set_end_child(Some(&content));
    self
      .body
      .set_position(self.preferences.borrow().places_width.clamp(120, 600));

    let head = line(12);
    let this = Rc::downgrade(self);
    head.append(&icon_button(
      "go-previous-symbolic",
      &self.texts.tr("action.back"),
      move || {
        if let Some(window) = this.upgrade() {
          window.close_page();
        }
      },
    ));
    head.append(&self.page_title);
    self.page.append(&head);

    self.main.add_named(&self.body, Some(FILES));
    self.main.add_named(&self.page, Some(PAGE));
    panel.append(&self.main);
    self.notice.set_visible(false);
    panel.append(&self.notice);
    panel.append(self.prompt.widget());
    panel.append(self.jobs.widget());
    panel.append(&self.status);

    let hint = |action: Action| {
      let command = action.command();
      (
        command.key_label().unwrap_or_default(),
        self.texts.tr(command.label),
      )
    };
    let hints: Vec<_> = [
      Action::Commands,
      Action::Search,
      Action::Preview,
      Action::Rename,
      Action::NewTab,
      Action::Split,
      Action::Undo,
    ]
    .into_iter()
    .map(hint)
    .collect();
    let hints: Vec<_> = hints
      .iter()
      .map(|(key, name)| (key.as_str(), name.as_str()))
      .collect();
    picker::footer(&self.hints, &hints);
    // They only tell the keys, which work without them.
    self.hints.set_can_focus(false);
    panel.append(&self.hints);
  }

  fn connect(self: &Rc<Self>) {
    self.connect_actions();
    self.connect_bars();

    let this = Rc::downgrade(self);
    self.notebook.connect_switch_page(move |_, _, _| {
      // The notebook changes its page after this signal.
      let this = this.clone();
      glib::idle_add_local_once(move || {
        if let Some(window) = this.upgrade()
          && !window.tabs.borrow().is_empty()
        {
          window.show_pane();
          window.pane().files().grab_focus();
        }
      });
    });

    let this = Rc::downgrade(self);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, modifiers| {
      if this
        .upgrade()
        .is_some_and(|window| window.press(key, modifiers))
      {
        glib::Propagation::Stop
      } else {
        glib::Propagation::Proceed
      }
    });
    self.window.add_controller(keys);

    // The side buttons of a mouse go through the history.
    let this = Rc::downgrade(self);
    let buttons = gtk::GestureClick::builder()
      .button(0)
      .propagation_phase(gtk::PropagationPhase::Capture)
      .build();
    buttons.connect_pressed(move |gesture, _, _, _| {
      let action = match gesture.current_button() {
        8 => Action::Back,
        9 => Action::Forward,
        _ => return,
      };
      if let Some(window) = this.upgrade() {
        window.run(action);
      }
    });
    self.window.add_controller(buttons);

    let this = Rc::downgrade(self);
    self.window.connect_map(move |_| {
      let this = this.clone();
      // GTK gives the keyboard to the first button; it belongs to the files.
      glib::idle_add_local_once(move || {
        if let Some(window) = this.upgrade()
          && !window.pane().files().grab_focus()
        {
          gtk::prelude::GtkWindowExt::set_focus(&window.window, gtk::Widget::NONE);
        }
      });
    });
    let this = Rc::downgrade(self);
    self.window.connect_realize(move |window| {
      let this = this.clone();
      if let Some(surface) = window.surface() {
        surface.connect_layout(move |_, width, _| {
          if let Some(window) = this.upgrade() {
            window.fit(width);
          }
        });
      }
    });
    let this = Rc::downgrade(self);
    self.window.connect_close_request(move |_| {
      this
        .upgrade()
        .map_or(glib::Propagation::Proceed, |window| window.leave())
    });
    let this = Rc::downgrade(self);
    self.window.clipboard().connect_changed(move |clipboard| {
      if let Some(window) = this.upgrade()
        && !clipboard.is_local()
      {
        window.mark_cut(Vec::new());
      }
    });
  }

  fn connect_actions(self: &Rc<Self>) {
    let run = gio::SimpleAction::new(RUN, Some(glib::VariantTy::INT32));
    let this = Rc::downgrade(self);
    run.connect_activate(move |_, number| {
      let action = number
        .and_then(glib::Variant::get::<i32>)
        .and_then(Action::from_number);
      if let (Some(window), Some(action)) = (this.upgrade(), action) {
        window.run(action);
      }
    });
    self.window.add_action(&run);
    for (action, name) in SWITCHES {
      let switch = gio::SimpleAction::new_stateful(name, None, &false.to_variant());
      let this = Rc::downgrade(self);
      switch.connect_activate(move |_, _| {
        if let Some(window) = this.upgrade() {
          window.run(*action);
        }
      });
      self.window.add_action(&switch);
    }
  }

  fn connect_bars(self: &Rc<Self>) {
    let this = Rc::downgrade(self);
    self.path_entry.connect_activate(move |_| {
      if let Some(window) = this.upgrade() {
        window.open_written();
      }
    });
    // Letters typed over the files look for a name.
    self.search.set_key_capture_widget(Some(&self.notebook));
    let this = Rc::downgrade(self);
    self.search.connect_search_started(move |search| {
      if let Some(window) = this.upgrade() {
        window.path_stack.set_visible_child_name(SEARCH);
      }
      // The field takes the keyboard: the list would use the space bar.
      if let Some(text) = search.delegate().and_downcast::<gtk::Text>() {
        text.grab_focus_without_selecting();
      }
    });
    let this = Rc::downgrade(self);
    self.search.connect_search_changed(move |_| {
      if let Some(window) = this.upgrade() {
        window.apply_search();
      }
    });
    let this = Rc::downgrade(self);
    self.search.connect_activate(move |_| {
      if let Some(window) = this.upgrade() {
        // Enter may come before the text was applied.
        window.apply_search();
        window.pane().files().enter();
      }
    });
    let this = Rc::downgrade(self);
    self.search_below.connect_toggled(move |_| {
      if let Some(window) = this.upgrade() {
        window.apply_search();
      }
    });
  }

  fn start(self: &Rc<Self>, starts: &[Start], is_split: bool) {
    if starts.is_empty() {
      let folders: Vec<_> = {
        let preferences = self.preferences.borrow();
        let tabs = preferences.tabs.iter().filter(|_| preferences.reopens_tabs);
        tabs.filter(|folder| folder.is_dir()).cloned().collect()
      };
      for folder in &folders {
        self.add_tab(Place::Folder(folder.clone()), Vec::new());
      }
      if folders.is_empty() {
        self.add_tab(Place::Folder(glib::home_dir()), Vec::new());
      }
    }
    for start in starts {
      if let Start::Folder(folder) = start
        && is_split
        && self.tabs.borrow().len() == 1
        && self.other_pane().is_none()
      {
        self.add_pane(&self.tab(), Place::Folder(folder.clone()));
        continue;
      }
      match start {
        Start::Folder(folder) => self.add_tab(Place::Folder(folder.clone()), Vec::new()),
        Start::File(path) => {
          let folder = path.parent().unwrap_or(path);
          self.add_tab(Place::Folder(folder.into()), vec![path.clone()]);
        }
        Start::Address(address) => {
          self.add_tab(Place::Folder(glib::home_dir()), Vec::new());
          self.open_address(address);
        }
      }
    }
    if is_split && starts.len() < 2 {
      self.run(Action::Split);
    }
    self.show_switches();
    self.show_pane();
  }

  // Tabs and panes.

  fn tab(&self) -> Rc<Tab> {
    let tabs = self.tabs.borrow();
    let position = self
      .notebook
      .current_page()
      .map_or(0, |page| page as usize)
      .min(tabs.len().saturating_sub(1));
    Rc::clone(&tabs[position])
  }

  /// The pane the commands go to.
  pub fn pane(&self) -> Rc<Pane> {
    self.tab().active()
  }

  pub fn other_pane(&self) -> Option<Rc<Pane>> {
    self.tab().other()
  }

  fn new_pane(self: &Rc<Self>, place: Place) -> Rc<Pane> {
    let this = Rc::downgrade(self);
    Pane::new(
      place,
      &self.texts,
      &self.icons,
      &self.preferences,
      move |pane, event| {
        if let Some(window) = this.upgrade() {
          window.pane_event(pane, event);
        }
      },
    )
  }

  pub fn add_tab(self: &Rc<Self>, place: Place, selected: Vec<PathBuf>) {
    let pane = self.new_pane(place);
    let root = column(0);
    root.append(pane.widget());
    let tab = Rc::new(Tab {
      root,
      panes: RefCell::new(vec![Rc::clone(&pane)]),
      active: Cell::new(0),
    });
    let header = line(6);
    let name = gtk::Label::builder()
      .label(pane.name())
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .width_chars(10)
      .max_width_chars(22)
      .hexpand(true)
      .build();
    header.append(&name);
    let (this, closed) = (Rc::downgrade(self), Rc::downgrade(&tab));
    let close = icon_button(
      "window-close-symbolic",
      &self.texts.tr("action.close_tab"),
      move || {
        if let (Some(window), Some(tab)) = (this.upgrade(), closed.upgrade()) {
          window.close_tab(&tab);
        }
      },
    );
    header.append(&close);
    // The middle button closes a tab.
    let middle = gtk::GestureClick::builder()
      .button(gdk::BUTTON_MIDDLE)
      .build();
    let (this, closed) = (Rc::downgrade(self), Rc::downgrade(&tab));
    middle.connect_released(move |_, _, _, _| {
      if let (Some(window), Some(tab)) = (this.upgrade(), closed.upgrade()) {
        window.close_tab(&tab);
      }
    });
    header.add_controller(middle);

    let position = self.notebook.current_page().map(|page| page + 1);
    let index = position.map_or(0, |position| position as usize);
    let index = index.min(self.tabs.borrow().len());
    self.tabs.borrow_mut().insert(index, Rc::clone(&tab));
    let page = self
      .notebook
      .insert_page(&tab.root, Some(&header), position);
    self.notebook.set_show_tabs(self.tabs.borrow().len() > 1);
    self.notebook.set_current_page(Some(page));
    pane.load(selected);
  }

  pub fn close_tab(self: &Rc<Self>, tab: &Rc<Tab>) {
    if self.tabs.borrow().len() < 2 {
      self.window.close();
      return;
    }
    self.closed.borrow_mut().push(tab.active().place());
    let position = self.notebook.page_num(&tab.root);
    self
      .tabs
      .borrow_mut()
      .retain(|other| !Rc::ptr_eq(other, tab));
    self.notebook.remove_page(position);
    self.notebook.set_show_tabs(self.tabs.borrow().len() > 1);
    self.show_pane();
  }

  pub fn close_current_tab(self: &Rc<Self>) {
    self.close_tab(&self.tab());
  }

  pub fn step_tab(&self, is_forward: bool) {
    let count = self.tabs.borrow().len();
    let current = self.notebook.current_page().map_or(0, |page| page as usize);
    let next = if is_forward {
      (current + 1) % count
    } else {
      (current + count - 1) % count
    };
    self.notebook.set_current_page(u32::try_from(next).ok());
  }

  fn add_pane(self: &Rc<Self>, tab: &Tab, place: Place) {
    let pane = self.new_pane(place);
    let kept = tab.active();
    remove_children(&tab.root);
    let split = gtk::Paned::builder()
      .orientation(gtk::Orientation::Horizontal)
      .start_child(kept.widget())
      .end_child(pane.widget())
      .build();
    let width = tab.root.width();
    if width > 0 {
      split.set_position(width / 2);
    }
    tab.root.append(&split);
    tab.panes.borrow_mut().push(Rc::clone(&pane));
    pane.load(Vec::new());
  }

  /// Opens the second pane, or closes the one that is not active.
  pub fn toggle_split(self: &Rc<Self>) {
    let tab = self.tab();
    if tab.other().is_none() {
      let place = tab.active().place();
      self.add_pane(&tab, place);
    } else {
      let kept = tab.active();
      if let Some(split) = tab.root.first_child().and_downcast::<gtk::Paned>() {
        split.set_start_child(gtk::Widget::NONE);
        split.set_end_child(gtk::Widget::NONE);
      }
      remove_children(&tab.root);
      tab.root.append(kept.widget());
      tab.panes.replace(vec![Rc::clone(&kept)]);
      tab.active.set(0);
      kept.files().grab_focus();
    }
    self.show_switches();
    self.show_pane();
  }

  pub fn focus_other_pane(&self) {
    if let Some(pane) = self.other_pane()
      && !pane.files().grab_focus()
    {
      // Without files there is nothing to focus, but the pane is still the one.
      self.activate(&pane);
    }
  }

  fn activate(&self, pane: &Rc<Pane>) {
    let tab = self.tab();
    let position = tab
      .panes
      .borrow()
      .iter()
      .position(|other| Rc::ptr_eq(other, pane));
    if let Some(position) = position
      && position != tab.active.get()
    {
      tab.active.set(position);
      self.show_pane();
    }
  }

  fn pane_event(self: &Rc<Self>, pane: &Rc<Pane>, event: PaneEvent) {
    let is_active = Rc::ptr_eq(pane, &self.pane());
    match event {
      PaneEvent::Activated(path) => {
        self.activate(pane);
        self.open_path(&path);
      }
      PaneEvent::Moved | PaneEvent::Changed if is_active => {
        if matches!(event, PaneEvent::Moved) {
          self.show_pane();
        } else {
          self.show_status();
        }
      }
      PaneEvent::Moved => self.show_names(),
      PaneEvent::Changed => {}
      PaneEvent::Focused => self.activate(pane),
      PaneEvent::Menu { path, at } => {
        self.activate(pane);
        self.show_files_menu(path.is_some(), at);
      }
      PaneEvent::Dropped {
        files,
        folder,
        actions,
      } => {
        self.activate(pane);
        if let Some(folder) = folder.or_else(|| pane.folder()) {
          self.drop_files(files, folder, actions);
        } else if pane.place() == Place::Trash {
          self.trash(files);
        }
      }
      PaneEvent::Notice(key) => self.show_notice(&self.texts.tr(key)),
    }
  }

  // Feedback.

  /// Shows the active pane in the bars.
  pub fn show_pane(&self) {
    if self.tabs.borrow().is_empty() {
      return;
    }
    let pane = self.pane();
    self.back.set_sensitive(pane.can_go_back());
    self.forward.set_sensitive(pane.can_go_forward());
    let folder = pane.folder();
    self.up.set_sensitive(
      folder
        .as_ref()
        .is_some_and(|folder| folder.parent().is_some()),
    );
    match &folder {
      Some(folder) => self.path_bar.show(folder, &glib::home_dir()),
      None => self.path_bar.show_name(&pane.name()),
    }
    self.places.mark(&pane.place());
    let text = pane.search_text();
    if self.search.text() != text {
      self.search.set_text(&text);
    }
    if self.search_below.is_active() != pane.is_searching_below() {
      self.search_below.set_active(pane.is_searching_below());
    }
    self.search_below.set_sensitive(folder.is_some());
    self
      .path_stack
      .set_visible_child_name(if text.is_empty() { STEPS } else { SEARCH });
    self
      .window
      .set_title(Some(&format!("{} — ARGVUS Files", pane.name())));
    self.show_names();
    self.show_status();
  }

  fn show_names(&self) {
    for tab in &*self.tabs.borrow() {
      let active = tab.active();
      let name = self
        .notebook
        .tab_label(&tab.root)
        .and_then(|header| header.first_child())
        .and_downcast::<gtk::Label>();
      if let Some(name) = name {
        name.set_label(&active.name());
        name.set_tooltip_text(
          active
            .folder()
            .map(|folder| folder.display().to_string())
            .as_deref(),
        );
      }
      let panes = tab.panes.borrow();
      for pane in &*panes {
        pane.show_header(panes.len() > 1, Rc::ptr_eq(pane, &active));
      }
    }
  }

  fn show_status(&self) {
    self.status.set_label(&self.pane().status());
  }

  pub fn show_switches(&self) {
    let preferences = self.preferences.borrow();
    for (action, name) in SWITCHES {
      let is_on = match action {
        Action::Hidden => preferences.shows_hidden,
        Action::FoldersFirst => preferences.folders_first,
        Action::Places => preferences.shows_places,
        Action::KeepTabs => preferences.reopens_tabs,
        _ => self.other_pane().is_some(),
      };
      self.window.change_action_state(name, &is_on.to_variant());
    }
    // The button shows the view it changes to.
    let view = match preferences.view {
      View::List => "view-grid-symbolic",
      View::Grid => "view-list-symbolic",
    };
    icons::set_button_icon(&self.view, view);
    self
      .places
      .widget()
      .set_visible(preferences.shows_places && !self.is_narrow.get());
  }

  /// Applies the preferences to every pane.
  pub fn preferences_changed(&self) {
    self.show_switches();
    for tab in &*self.tabs.borrow() {
      for pane in &*tab.panes.borrow() {
        pane.apply_preferences();
        pane.refresh(&pane.selected_paths());
      }
    }
    self.save();
  }

  /// Draws the icons again, in the colors of now.
  pub fn draw_again(&self) {
    for tab in &*self.tabs.borrow() {
      for pane in &*tab.panes.borrow() {
        pane.apply_preferences();
      }
    }
  }

  /// Gives a narrow window, such as a tiled one, to the files.
  fn fit(&self, width: i32) {
    let is_narrow = width < NARROW;
    if self.is_narrow.replace(is_narrow) == is_narrow {
      return;
    }
    let places = self.places.widget().clone();
    let hints = self.hints.clone();
    let is_shown = self.preferences.borrow().shows_places && !is_narrow;
    // Widgets do not change their size while the window gives them one.
    glib::idle_add_local_once(move || {
      places.set_visible(is_shown);
      hints.set_visible(!is_narrow);
    });
  }

  /// Tells a problem.
  pub fn show_notice(&self, text: &str) {
    self.tell(text, true);
  }

  /// Tells that something was done.
  pub fn show_news(&self, text: &str) {
    self.tell(text, false);
  }

  fn tell(&self, text: &str, is_problem: bool) {
    self.notice.set_css_classes(if is_problem {
      &["files-notice"]
    } else {
      &["files-current"]
    });
    self.notice.set_label(text);
    self.notice.set_visible(true);
    self
      .notice
      .announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    let notice = self.notice.downgrade();
    let text = text.to_owned();
    glib::timeout_add_local_once(NOTICE_TIME, move || {
      if let Some(notice) = notice.upgrade().filter(|notice| notice.label() == text) {
        notice.set_visible(false);
      }
    });
  }

  pub fn hide_notice(&self) {
    self.notice.set_visible(false);
  }

  pub fn mark_cut(&self, paths: Vec<PathBuf>) {
    for tab in &*self.tabs.borrow() {
      for pane in &*tab.panes.borrow() {
        pane.files().mark_cut(&paths);
      }
    }
    self.cut.replace(paths);
  }

  /// Keeps copied or cut files, and dims the cut ones.
  pub fn keep_files(&self, files: &Files) {
    if crate::clipboard::write(&self.window.clipboard(), files).is_err() {
      self.show_notice(&self.texts.tr("notice.clipboard"));
      return;
    }
    self.mark_cut(if files.is_cut {
      files.paths.clone()
    } else {
      Vec::new()
    });
  }

  /// Reads every pane that shows `folder`, choosing `selected` in the active.
  pub fn folders_changed(&self, selected: &[PathBuf]) {
    let active = self.pane();
    for tab in &*self.tabs.borrow() {
      for pane in &*tab.panes.borrow() {
        if Rc::ptr_eq(pane, &active)
          && selected
            .first()
            .is_some_and(|path| path.parent() == pane.folder().as_deref())
        {
          pane.reload_selecting(selected.to_vec());
        } else {
          pane.reload();
        }
      }
    }
  }

  // Pages.

  pub fn show_page(&self, title: &str, content: &impl IsA<gtk::Widget>) {
    self.clear_page();
    self.page_title.set_label(title);
    content.set_vexpand(true);
    self.page.append(content);
    self.main.set_visible_child_name(PAGE);
  }

  fn clear_page(&self) {
    if let Some(cancel) = self.page_cancel.take() {
      cancel.request();
    }
    if let Some(content) = self.page.last_child()
      && self.page.first_child().as_ref() != Some(&content)
    {
      self.page.remove(&content);
    }
  }

  pub fn has_page(&self) -> bool {
    self.main.visible_child_name().as_deref() == Some(PAGE)
  }

  /// What the open page shows.
  pub fn page_content(&self) -> Option<gtk::Widget> {
    self.page.last_child().filter(|_| self.has_page())
  }

  pub fn close_page(&self) {
    self.main.set_visible_child_name(FILES);
    self.clear_page();
    self.pane().files().grab_focus();
  }

  // The bar.

  pub fn write_path(&self, text: Option<&str>) {
    let written = text.map_or_else(
      || {
        self.pane().folder().map_or_else(String::new, |folder| {
          let mut text = folder.to_string_lossy().into_owned();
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

  pub fn start_search(&self, is_below: bool) {
    self.path_stack.set_visible_child_name(SEARCH);
    if is_below && self.search_below.is_sensitive() {
      self.search_below.set_active(true);
    }
    self.search.grab_focus();
  }

  fn apply_search(&self) {
    self
      .pane()
      .search(&self.search.text(), self.search_below.is_active());
  }

  fn open_written(self: &Rc<Self>) {
    let text = self.path_entry.text();
    if let Some(address) = address_in(&text) {
      self.open_address(address);
      return;
    }
    let home = glib::home_dir();
    let base = self.pane().folder().unwrap_or_else(|| home.clone());
    let path = name::resolve(last_path(&text), &base, &home);
    let this = Rc::downgrade(self);
    glib::spawn_future_local(async move {
      let looked = path.clone();
      let found = gio::spawn_blocking(move || (looked.is_dir(), looked.symlink_metadata().is_ok()))
        .await
        .unwrap_or_default();
      let Some(window) = this.upgrade() else { return };
      match (found, path.parent()) {
        ((true, _), _) => window.go(Place::Folder(path)),
        ((false, true), Some(folder)) => {
          let folder = Place::Folder(folder.to_path_buf());
          window.pane().go_selecting(folder, vec![path]);
          window.pane().files().grab_focus();
        }
        _ => window.show_notice(&window.texts.tr("notice.not_found")),
      }
    });
  }

  /// Opens a place in the active pane and gives it the keyboard.
  pub fn go(&self, place: Place) {
    if self.has_page() {
      self.close_page();
    }
    let pane = self.pane();
    pane.go(place);
    self.path_stack.set_visible_child_name(STEPS);
    pane.files().grab_focus();
  }

  fn place_event(self: &Rc<Self>, event: PlaceEvent) {
    match event {
      PlaceEvent::Open(place) => self.go(place),
      PlaceEvent::Mount(volume) => self.mount(&volume),
      PlaceEvent::Eject(mount) => self.eject(&mount),
      PlaceEvent::Menu {
        place,
        is_favorite,
        at,
      } => self.show_place_menu(place, is_favorite, at),
      PlaceEvent::Dropped {
        place,
        files,
        actions,
      } => match place {
        Place::Folder(folder) => self.drop_files(files, folder, actions),
        Place::Trash => self.trash(files),
        Place::Recent => {}
      },
    }
  }

  /// Reads the favorites again.
  pub fn refresh_places(&self) {
    self.places.refresh();
  }

  /// The list the menu of a place points at.
  pub fn places_list(&self) -> &gtk::ListBox {
    self.places.list()
  }

  // Keys.

  /// Returns whether the key was used.
  fn press(self: &Rc<Self>, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    let focus = gtk::prelude::RootExt::focus(&self.window);
    // A menu has its own keys.
    if focus
      .as_ref()
      .is_some_and(|widget| widget.ancestor(gtk::Popover::static_type()).is_some())
    {
      return false;
    }
    if key == gdk::Key::Escape {
      return self.escape();
    }
    let is_writing = focus
      .as_ref()
      .is_some_and(|widget| widget.is::<gtk::Text>());
    if self.has_page() {
      return self.press_in_page(key, modifiers, is_writing);
    }
    if self.prompt.is_open()
      && focus
        .as_ref()
        .is_some_and(|widget| widget.is_ancestor(self.prompt.widget()))
    {
      // The question comes first; the text field keeps its own keys.
      let is_quit = Action::of_key(key, modifiers, is_writing) == Some(Action::Quit);
      if is_quit {
        self.run(Action::Quit);
      }
      return is_quit;
    }
    let pane = self.pane();
    let is_in_files = pane.files().has_focus();
    let action = Action::of_key(key, modifiers, is_writing);
    // Space presses a button that has the keyboard.
    if let Some(action) = action.filter(|action| *action != Action::Preview || is_in_files) {
      self.run(action);
      return true;
    }
    let is_searching = self.search.focus_child().is_some();
    if key == gdk::Key::Down && is_searching {
      pane.files().enter();
      return true;
    }
    if !is_in_files {
      return false;
    }
    match key {
      gdk::Key::BackSpace => pane.go_up(),
      gdk::Key::slash => self.write_path(Some("/")),
      gdk::Key::asciitilde => self.write_path(Some("~")),
      gdk::Key::Menu => self.show_menu_at_focus(),
      gdk::Key::F10 if modifiers.contains(gdk::ModifierType::SHIFT_MASK) => {
        self.show_menu_at_focus();
      }
      _ => return false,
    }
    true
  }

  /// Leaves the innermost thing that is open. The window itself stays: work
  /// may be under way.
  fn escape(self: &Rc<Self>) -> bool {
    if self.prompt.is_open() {
      self.close_prompt();
    } else if self.has_page() {
      self.close_page();
    } else if self.path_stack.visible_child_name().as_deref() != Some(STEPS) {
      let pane = self.pane();
      self.search_below.set_active(false);
      self.search.set_text("");
      pane.search("", false);
      self.path_stack.set_visible_child_name(STEPS);
      self.hide_notice();
      pane.files().grab_focus();
    } else if self.notice.is_visible() {
      self.hide_notice();
    } else {
      self.pane().files().select_none();
    }
    true
  }

  pub fn close_prompt(&self) {
    self.asking.take();
    self.prompt.close();
    self.hide_notice();
    self.pane().files().grab_focus();
  }

  // The end.

  fn leave(self: &Rc<Self>) -> glib::Propagation {
    let count = self.jobs.count();
    if count == 0 || self.is_leaving.get() {
      self.jobs.cancel_all();
      // Work that waits for an answer ends without one.
      self.asking.take();
      self.prompt.close();
      self.keep_window();
      self.save();
      return glib::Propagation::Proceed;
    }
    let question = self
      .texts
      .tr_args("leave.question", [("count", count.to_string())]);
    let (stayed, left) = (Rc::downgrade(self), Rc::downgrade(self));
    self.prompt.confirm(
      &question,
      &self.texts.tr("leave.accept"),
      &self.texts,
      move || {
        if let Some(window) = stayed.upgrade() {
          // The question that this one covered comes back.
          let asking = window.asking.take();
          window.close_prompt();
          if let Some((conflict, answer)) = asking {
            window.queue_conflict(conflict, answer);
          }
        }
      },
      move || {
        if let Some(window) = left.upgrade() {
          window.is_leaving.set(true);
          window.window.close();
        }
      },
    );
    glib::Propagation::Stop
  }

  fn keep_window(&self) {
    let mut preferences = self.preferences.borrow_mut();
    if self.places.widget().is_visible() {
      preferences.places_width = self.body.position();
    }
    preferences.tabs = self
      .tabs
      .borrow()
      .iter()
      .filter_map(|tab| tab.active().folder())
      .collect();
  }

  pub fn save(&self) {
    if let Err(error) = self.preferences.borrow().save() {
      log::warn!("the preferences were not saved: {error}");
    }
  }
}

/// The address in the field, without the folder the field starts with.
fn address_in(text: &str) -> Option<&str> {
  let (before, _) = text.split_once("://")?;
  Some(&text[before.rfind('/').map_or(0, |slash| slash + 1)..])
}

/// The field starts with the open folder, so an absolute path may be written
/// after it: only the last one counts.
fn last_path(text: &str) -> &str {
  text
    .rmatch_indices('/')
    .map(|(slash, _)| &text[slash + 1..])
    .find(|rest| rest.starts_with('/') || *rest == "~" || rest.starts_with("~/"))
    .unwrap_or(text)
}

/// Whether `path` is what the user sees as a folder.
pub fn is_folder(pane: &Pane, path: &Path) -> bool {
  pane
    .selected()
    .iter()
    .chain(&pane.items())
    .any(|item| item.entry.path == path && item.entry.is_folder)
    || path.is_dir()
}

#[cfg(test)]
mod tests {
  use super::{address_in, last_path};

  #[test]
  fn an_address_replaces_what_is_before_it() {
    assert_eq!(address_in("/home/a/trash:///"), Some("trash:///"));
    assert_eq!(address_in("sftp://host/b"), Some("sftp://host/b"));
    assert_eq!(address_in("/home/a"), None);
  }

  #[test]
  fn an_absolute_path_replaces_what_is_before_it() {
    assert_eq!(last_path("/home/a/docs"), "/home/a/docs");
    assert_eq!(last_path("/home/a//usr/bin"), "/usr/bin");
    assert_eq!(last_path("/home/a/~/docs"), "~/docs");
    assert_eq!(last_path("/home/a/~"), "~");
    assert_eq!(last_path("docs"), "docs");
  }
}
