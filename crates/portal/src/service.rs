//! The D-Bus side: one window for each call, answered when the window closes.

use crate::chooser::Chooser;
use crate::wire::{self, Call, Method, Response};
use argvus_files_core::texts::Texts;
use gtk::{gio, glib};
use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Duration;

const BUS_NAME: &str = "org.freedesktop.impl.portal.desktop.argvus";
const OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";
/// Time without windows after which the process ends.
const IDLE_TIME: Duration = Duration::from_secs(60);

const FILE_CHOOSER: &str = r#"<node>
  <interface name="org.freedesktop.impl.portal.FileChooser">
    <method name="OpenFile">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <method name="SaveFile">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <method name="SaveFiles">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
  </interface>
</node>"#;

const REQUEST: &str = r#"<node>
  <interface name="org.freedesktop.impl.portal.Request">
    <method name="Close"/>
  </interface>
</node>"#;

/// Serves the portal until the process has nothing to do.
pub fn run() -> ExitCode {
  let main_loop = glib::MainLoop::new(None, false);
  let exit = Rc::new(Cell::new(ExitCode::SUCCESS));
  let service = Rc::new(Service {
    main_loop: main_loop.clone(),
    open: Cell::new(0),
    idle: RefCell::default(),
    owner: RefCell::default(),
  });

  let exported = Rc::clone(&service);
  let (failed, stop) = (Rc::clone(&exit), main_loop.clone());
  let (lost, stop_lost) = (Rc::clone(&exit), main_loop.clone());
  let owner = gio::bus_own_name(
    gio::BusType::Session,
    BUS_NAME,
    gio::BusNameOwnerFlags::NONE,
    move |connection, _| {
      if let Err(error) = exported.export(&connection) {
        log::error!("the file chooser cannot be offered: {error}");
        failed.set(ExitCode::FAILURE);
        stop.quit();
      }
    },
    |_, _| {},
    move |_, name| {
      log::error!("the name {name} is not available on the session bus");
      lost.set(ExitCode::FAILURE);
      stop_lost.quit();
    },
  );
  service.owner.replace(Some(owner));
  service.wait_for_requests();
  main_loop.run();
  exit.get()
}

struct Service {
  main_loop: glib::MainLoop,
  /// Windows waiting for the user.
  open: Cell<usize>,
  idle: RefCell<Option<glib::SourceId>>,
  owner: RefCell<Option<gio::OwnerId>>,
}

impl Service {
  fn export(self: &Rc<Self>, connection: &gio::DBusConnection) -> Result<(), glib::Error> {
    let interface = interface(FILE_CHOOSER)?;
    let service = Rc::clone(self);
    connection
      .register_object(OBJECT_PATH, &interface)
      .method_call(move |connection, _, _, _, method, parameters, invocation| {
        service.answer(&connection, method, &parameters, invocation);
      })
      .build()?;
    Ok(())
  }

  fn answer(
    self: &Rc<Self>,
    connection: &gio::DBusConnection,
    method: &str,
    parameters: &glib::Variant,
    invocation: gio::DBusMethodInvocation,
  ) {
    let Some((method, call)) = Method::from_name(method)
      .and_then(|method| Some((method, wire::decode(method, parameters)?)))
    else {
      invocation.return_error(gio::DBusError::InvalidArgs, "the request is not valid");
      return;
    };
    self.stop_waiting();
    self.open.set(self.open.get() + 1);
    let Call {
      handle,
      parent,
      request,
    } = call;

    // The window and the object that cancels it end together, once.
    let ending = Rc::new(Ending {
      service: Rc::clone(self),
      connection: connection.clone(),
      invocation: RefCell::new(Some(invocation)),
      registration: RefCell::default(),
    });
    let asked = request.clone();
    let finished = Rc::clone(&ending);
    let chooser = Chooser::open(request, Texts::load(), move |outcome| {
      finished.end(&wire::encode(method, &asked, &outcome));
    });
    if let Err(error) = ending.offer_close(&handle, &chooser) {
      // The request still works; only the application cannot cancel it.
      log::warn!("the request cannot be cancelled from {handle}: {error}");
    }
    chooser.present(wire::wayland_parent(&parent));
  }

  fn wait_for_requests(self: &Rc<Self>) {
    let service = Rc::clone(self);
    let source = glib::timeout_add_local_once(IDLE_TIME, move || {
      service.idle.replace(None);
      service.leave();
    });
    if let Some(previous) = self.idle.replace(Some(source)) {
      previous.remove();
    }
  }

  fn stop_waiting(&self) {
    if let Some(source) = self.idle.take() {
      source.remove();
    }
  }

  /// Gives the name back first: from then on D-Bus starts a new process for a
  /// new call. A call already on its way is still answered before the end.
  fn leave(self: &Rc<Self>) {
    if let Some(owner) = self.owner.take() {
      gio::bus_unown_name(owner);
    }
    let service = Rc::clone(self);
    glib::timeout_add_local(Duration::from_millis(500), move || {
      if service.open.get() > 0 {
        return glib::ControlFlow::Continue;
      }
      service.main_loop.quit();
      glib::ControlFlow::Break
    });
  }

  fn window_closed(self: &Rc<Self>) {
    self.open.set(self.open.get().saturating_sub(1));
    if self.open.get() == 0 && self.owner.borrow().is_some() {
      self.wait_for_requests();
    }
  }
}

/// What is left to do when a request ends.
struct Ending {
  service: Rc<Service>,
  connection: gio::DBusConnection,
  invocation: RefCell<Option<gio::DBusMethodInvocation>>,
  registration: RefCell<Option<gio::RegistrationId>>,
}

impl Ending {
  fn end(&self, answer: &glib::Variant) {
    let Some(invocation) = self.invocation.take() else {
      return;
    };
    invocation.return_value(Some(answer));
    if let Some(registration) = self.registration.take()
      && let Err(error) = self.connection.unregister_object(registration)
    {
      log::warn!("a finished request is still offered: {error}");
    }
    self.service.window_closed();
  }

  /// Lets the portal close the window, when the application cancels or ends.
  fn offer_close(self: &Rc<Self>, handle: &str, chooser: &Rc<Chooser>) -> Result<(), glib::Error> {
    let interface = interface(REQUEST)?;
    let (ending, chooser) = (Rc::downgrade(self), Rc::downgrade(chooser));
    let registration = self
      .connection
      .register_object(handle, &interface)
      .method_call(move |_, _, _, _, _, _, invocation| {
        invocation.return_value(None);
        if let Some(ending) = ending.upgrade() {
          ending.end(&wire::empty(Response::Other));
        }
        if let Some(chooser) = chooser.upgrade() {
          chooser.close();
        }
      })
      .build()?;
    self.registration.replace(Some(registration));
    Ok(())
  }
}

fn interface(xml: &str) -> Result<gio::DBusInterfaceInfo, glib::Error> {
  gio::DBusNodeInfo::for_xml(xml)?
    .interfaces()
    .first()
    .cloned()
    .ok_or_else(|| glib::Error::new(gio::IOErrorEnum::InvalidData, "no interface is described"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_offered_interfaces_are_valid() {
    let chooser = interface(FILE_CHOOSER).unwrap();
    for method in ["OpenFile", "SaveFile", "SaveFiles"] {
      assert!(chooser.lookup_method(method).is_some());
      assert!(Method::from_name(method).is_some());
    }
    assert!(interface(REQUEST).unwrap().lookup_method("Close").is_some());
  }
}
