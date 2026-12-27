//! The operations of a window: one runs, the others wait, and each has a line
//! with its progress and a button to stop it.

use argvus_files_core::operation::{Cancel, Conflict, Decision, Progress, Report};
use argvus_files_core::texts::Texts;
use argvus_files_platform::job::{self, Event, Task};
use argvus_files_widgets::controls::{column, icon_button, line};
use async_channel::Sender;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

/// Shorter work shows no line.
const SHOW_TIME: Duration = Duration::from_millis(350);

type OnEnd = Box<dyn FnOnce(Report)>;

struct Job {
  task: Task,
  cancel: Cancel,
  row: Row,
  on_end: OnEnd,
}

#[derive(Clone)]
struct Row {
  root: gtk::Box,
  name: gtk::Label,
  bar: gtk::ProgressBar,
  title: Rc<str>,
}

impl Row {
  fn show(&self, progress: &Progress) {
    let mut text = format!("{}: {}", self.title, progress.name);
    if progress.total_bytes > 0 {
      text.push_str(&format!(
        " ({} / {})",
        glib::format_size(progress.bytes),
        glib::format_size(progress.total_bytes)
      ));
    }
    self.name.set_label(&text);
    match progress.fraction() {
      Some(fraction) => self.bar.set_fraction(fraction),
      None => self.bar.pulse(),
    }
  }
}

pub struct Jobs {
  root: gtk::Box,
  texts: Rc<Texts>,
  waiting: RefCell<VecDeque<Job>>,
  running: RefCell<Option<Cancel>>,
  count: Cell<usize>,
  on_conflict: Box<dyn Fn(Conflict, Sender<Decision>)>,
}

impl Jobs {
  pub fn new(
    texts: &Rc<Texts>,
    on_conflict: impl Fn(Conflict, Sender<Decision>) + 'static,
  ) -> Rc<Self> {
    Rc::new(Self {
      root: column(6),
      texts: Rc::clone(texts),
      waiting: RefCell::default(),
      running: RefCell::default(),
      count: Cell::default(),
      on_conflict: Box::new(on_conflict),
    })
  }

  pub fn widget(&self) -> &gtk::Box {
    &self.root
  }

  /// Operations that did not end yet.
  pub fn count(&self) -> usize {
    self.count.get()
  }

  /// Puts a task at the end of the queue.
  pub fn add(self: &Rc<Self>, title: &str, task: Task, on_end: impl FnOnce(Report) + 'static) {
    let cancel = Cancel::default();
    let row = self.add_row(title, &cancel);
    self.count.set(self.count.get() + 1);
    self.waiting.borrow_mut().push_back(Job {
      task,
      cancel,
      row,
      on_end: Box::new(on_end),
    });
    self.run_next();
  }

  pub fn cancel_all(&self) {
    self.waiting.borrow_mut().clear();
    if let Some(cancel) = &*self.running.borrow() {
      cancel.request();
    }
  }

  fn add_row(&self, title: &str, cancel: &Cancel) -> Row {
    let root = line(10);
    root.set_visible(false);
    let name = gtk::Label::builder()
      .label(title)
      .xalign(0.0)
      .hexpand(true)
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .build();
    let bar = gtk::ProgressBar::builder()
      .valign(gtk::Align::Center)
      .width_request(160)
      .css_classes(["files-progress"])
      .build();
    bar.update_property(&[gtk::accessible::Property::Label(title)]);
    let request = cancel.clone();
    let stop = icon_button(
      "process-stop-symbolic",
      &self.texts.tr("action.cancel"),
      move || request.request(),
    );
    root.append(&name);
    root.append(&bar);
    root.append(&stop);
    self.root.append(&root);
    let shown = root.downgrade();
    glib::timeout_add_local_once(SHOW_TIME, move || {
      if let Some(row) = shown.upgrade() {
        row.set_visible(true);
      }
    });
    Row {
      root,
      name,
      bar,
      title: title.into(),
    }
  }

  fn run_next(self: &Rc<Self>) {
    if self.running.borrow().is_some() {
      return;
    }
    let Some(job) = self.waiting.borrow_mut().pop_front() else {
      return;
    };
    self.running.replace(Some(job.cancel.clone()));
    let events = job::start(job.task, job.cancel);
    // The program goes on after the window closes until the work ends, so a
    // cancelled copy can remove what it had written.
    let hold = gio::Application::default().map(|application| application.hold());
    let this = Rc::clone(self);
    glib::spawn_future_local(async move {
      let mut report = Report::default();
      while let Ok(event) = events.recv().await {
        match event {
          Event::Progress(progress) => job.row.show(&progress),
          Event::Conflict(conflict, answer) => (this.on_conflict)(conflict, answer),
          Event::End(end) => report = end,
        }
      }
      this.root.remove(&job.row.root);
      this.running.replace(None);
      this.count.set(this.count.get() - 1);
      (job.on_end)(report);
      this.run_next();
      drop(hold);
    });
  }
}
