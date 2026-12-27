//! The filter and the questions the application adds under the files.

use argvus_files_core::request::{Choice, Request};
use argvus_files_core::texts::Texts;
use argvus_files_widgets::controls::{field_name, line};
use gtk::prelude::*;

enum Answer {
  Toggle(gtk::CheckButton),
  Options(gtk::DropDown, Vec<String>),
}

pub struct Extras {
  root: gtk::FlowBox,
  filter: Option<gtk::DropDown>,
  choices: Vec<(String, Answer)>,
  read_only: Option<gtk::CheckButton>,
}

impl Extras {
  pub fn new(request: &Request, texts: &Texts, on_filter: impl Fn(usize) + 'static) -> Self {
    let root = gtk::FlowBox::builder()
      .selection_mode(gtk::SelectionMode::None)
      .column_spacing(16)
      .row_spacing(6)
      .max_children_per_line(6)
      .hexpand(true)
      .valign(gtk::Align::Center)
      .build();
    let filter = (!request.filters.is_empty()).then(|| {
      let names: Vec<_> = request
        .filters
        .iter()
        .map(|filter| filter.name.as_str())
        .collect();
      let menu = menu(&names, request.current_filter);
      menu.connect_selected_notify(move |menu| on_filter(menu.selected() as usize));
      add(&root, &named(&texts.tr("extras.filter"), &menu));
      menu
    });
    let choices = request
      .choices
      .iter()
      .map(|choice| (choice.id.clone(), add_choice(&root, choice)))
      .collect();
    let read_only = (!request.purpose.is_save() && !request.purpose.wants_folder()).then(|| {
      let check = gtk::CheckButton::with_label(&texts.tr("extras.read_only"));
      add(&root, &check);
      check
    });
    Self {
      root,
      filter,
      choices,
      read_only,
    }
  }

  pub fn widget(&self) -> &gtk::FlowBox {
    &self.root
  }

  pub fn filter(&self) -> Option<usize> {
    self.filter.as_ref().map(|menu| menu.selected() as usize)
  }

  pub fn is_writable(&self) -> bool {
    !self
      .read_only
      .as_ref()
      .is_some_and(gtk::CheckButton::is_active)
  }

  pub fn choices(&self) -> Vec<(String, String)> {
    self
      .choices
      .iter()
      .map(|(id, answer)| {
        let answer = match answer {
          Answer::Toggle(check) => check.is_active().to_string(),
          Answer::Options(menu, ids) => ids
            .get(menu.selected() as usize)
            .cloned()
            .unwrap_or_default(),
        };
        (id.clone(), answer)
      })
      .collect()
  }
}

fn add_choice(root: &gtk::FlowBox, choice: &Choice) -> Answer {
  if choice.options.is_empty() {
    let check = gtk::CheckButton::with_label(&choice.label);
    check.set_active(choice.initial == "true");
    add(root, &check);
    return Answer::Toggle(check);
  }
  let names: Vec<_> = choice
    .options
    .iter()
    .map(|(_, name)| name.as_str())
    .collect();
  let initial = choice
    .options
    .iter()
    .position(|(id, _)| *id == choice.initial);
  let menu = menu(&names, initial);
  add(root, &named(&choice.label, &menu));
  let ids = choice.options.iter().map(|(id, _)| id.clone()).collect();
  Answer::Options(menu, ids)
}

fn menu(names: &[&str], selected: Option<usize>) -> gtk::DropDown {
  let menu = gtk::DropDown::from_strings(names);
  if let Some(selected) = selected.and_then(|position| u32::try_from(position).ok()) {
    menu.set_selected(selected);
  }
  menu
}

fn named(name: &str, menu: &gtk::DropDown) -> gtk::Box {
  menu.update_property(&[gtk::accessible::Property::Label(name)]);
  let row = line(8);
  row.append(&field_name(name, &["detail"]));
  row.append(menu);
  row
}

/// The row that a flow box puts around each child must not take the keyboard.
fn add(root: &gtk::FlowBox, child: &impl IsA<gtk::Widget>) {
  root.insert(
    &gtk::FlowBoxChild::builder()
      .child(child)
      .focusable(false)
      .build(),
    -1,
  );
}
