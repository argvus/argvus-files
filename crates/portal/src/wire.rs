//! Translation between the D-Bus messages of the portal and the requests.
//!
//! See `org.freedesktop.impl.portal.FileChooser` in the documentation of
//! `xdg-desktop-portal`.

use argvus_files_core::filter::{Filter, Rule};
use argvus_files_core::name::file_name_only;
use argvus_files_core::request::{Choice, Outcome, Purpose, Request, Selection};
use gtk::gio;
use gtk::glib::{Variant, VariantDict, VariantTy};
use gtk::prelude::*;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

const GLOB: u32 = 0;
const MIME: u32 = 1;

/// A filter as the portal writes it: `(sa(us))`.
type WireFilter = (String, Vec<(u32, String)>);
/// A choice as the portal writes it: `(ssa(ss)s)`.
type WireChoice = (String, String, Vec<(String, String)>, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
  OpenFile,
  SaveFile,
  SaveFiles,
}

impl Method {
  pub fn from_name(name: &str) -> Option<Self> {
    match name {
      "OpenFile" => Some(Self::OpenFile),
      "SaveFile" => Some(Self::SaveFile),
      "SaveFiles" => Some(Self::SaveFiles),
      _ => None,
    }
  }
}

/// Codes the portal defines for the end of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
  Success = 0,
  Cancelled = 1,
  Other = 2,
}

/// A call to the backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
  /// Path where the portal expects the object that can cancel the request.
  pub handle: String,
  /// Window of the application, such as `wayland:HANDLE`; may be empty.
  pub parent: String,
  pub request: Request,
}

/// Reads the parameters `(osssa{sv})`. Options with an unexpected type are
/// ignored, as the portal asks.
pub fn decode(method: Method, parameters: &Variant) -> Option<Call> {
  let text = |index| parameters.try_child_value(index)?.str().map(str::to_owned);
  let (handle, parent, title) = (text(0)?, text(2)?, text(3)?);
  let options = VariantDict::new(Some(&parameters.try_child_value(4)?));
  let flag = |name: &str| options.lookup::<bool>(name).ok().flatten();
  let current_file = bytes(&options, "current_file").map(PathBuf::from);

  let is_multiple = flag("multiple").unwrap_or(false);
  let purpose = match method {
    Method::OpenFile if flag("directory").unwrap_or(false) => Purpose::OpenFolders { is_multiple },
    Method::OpenFile => Purpose::OpenFiles { is_multiple },
    Method::SaveFile => Purpose::Save {
      name: current_file
        .as_deref()
        .and_then(Path::file_name)
        .map(OsStr::to_owned)
        .or_else(|| {
          let name = options.lookup::<String>("current_name").ok().flatten()?;
          file_name_only(OsStr::new(&name))
        })
        .unwrap_or_default(),
    },
    Method::SaveFiles => Purpose::SaveMany {
      names: options
        .lookup_value("files", Some(VariantTy::new("aay").ok()?))
        .map(|files| {
          files
            .iter()
            .filter_map(|name| file_name_only(&bytes_of(&name)?))
            .collect()
        })
        .unwrap_or_default(),
    },
  };
  let (filters, current_filter) = decode_filters(&options);
  let folder = current_file
    .as_deref()
    .and_then(Path::parent)
    .map(Path::to_path_buf)
    .or_else(|| bytes(&options, "current_folder").map(PathBuf::from))
    .filter(|folder| folder.is_absolute());
  Some(Call {
    handle,
    parent,
    request: Request {
      purpose,
      title,
      accept_label: options
        .lookup("accept_label")
        .ok()
        .flatten()
        .filter(|label: &String| !label.is_empty()),
      is_modal: flag("modal").unwrap_or(true),
      folder,
      filters,
      current_filter,
      choices: options
        .lookup::<Vec<WireChoice>>("choices")
        .ok()
        .flatten()
        .unwrap_or_default()
        .into_iter()
        .map(|(id, label, options, initial)| Choice {
          id,
          label,
          options,
          initial,
        })
        .collect(),
    },
  })
}

fn decode_filters(options: &VariantDict) -> (Vec<Filter>, Option<usize>) {
  let mut filters: Vec<Filter> = options
    .lookup::<Vec<WireFilter>>("filters")
    .ok()
    .flatten()
    .unwrap_or_default()
    .into_iter()
    .map(decode_filter)
    .collect();
  let current = options
    .lookup::<WireFilter>("current_filter")
    .ok()
    .flatten()
    .map(decode_filter);
  let position = current.map(|current| {
    filters
      .iter()
      .position(|filter| *filter == current)
      .unwrap_or_else(|| {
        // Without a list, the application asks for this filter alone.
        filters.push(current);
        filters.len() - 1
      })
  });
  let position = position.or_else(|| (!filters.is_empty()).then_some(0));
  (filters, position)
}

fn decode_filter((name, rules): WireFilter) -> Filter {
  Filter {
    name,
    rules: rules
      .into_iter()
      .filter_map(|(kind, text)| match kind {
        GLOB => Some(Rule::Glob(text)),
        MIME => Some(Rule::Mime(text)),
        _ => None,
      })
      .collect(),
  }
}

fn encode_filter(filter: &Filter) -> Variant {
  let rules: Vec<(u32, &str)> = filter
    .rules
    .iter()
    .map(|rule| match rule {
      Rule::Glob(pattern) => (GLOB, pattern.as_str()),
      Rule::Mime(mime) => (MIME, mime.as_str()),
    })
    .collect();
  (filter.name.as_str(), rules).to_variant()
}

fn bytes(options: &VariantDict, name: &str) -> Option<OsString> {
  bytes_of(&options.lookup_value(name, Some(VariantTy::BYTE_STRING))?)
}

/// File names travel as bytes that end with a zero.
fn bytes_of(value: &Variant) -> Option<OsString> {
  let bytes = value.fixed_array::<u8>().ok()?;
  let name = bytes.split(|byte| *byte == 0).next()?;
  (!name.is_empty()).then(|| OsString::from_vec(name.to_vec()))
}

/// The answer `(ua{sv})` of a finished request.
pub fn encode(method: Method, request: &Request, outcome: &Outcome) -> Variant {
  match outcome {
    Outcome::Selected(selection) => reply(
      Response::Success,
      encode_selection(method, request, selection),
    ),
    Outcome::Cancelled => empty(Response::Cancelled),
  }
}

pub fn empty(response: Response) -> Variant {
  reply(response, VariantDict::new(None))
}

fn reply(response: Response, results: VariantDict) -> Variant {
  Variant::tuple_from_iter([(response as u32).to_variant(), results.end()])
}

fn encode_selection(method: Method, request: &Request, selection: &Selection) -> VariantDict {
  let results = VariantDict::new(None);
  let uris: Vec<String> = selection
    .paths
    .iter()
    .map(|path| gio::File::for_path(path).uri().into())
    .collect();
  results.insert("uris", uris);
  if !selection.choices.is_empty() {
    results.insert("choices", selection.choices.clone());
  }
  if let Some(filter) = selection
    .filter
    .and_then(|position| request.filters.get(position))
  {
    results.insert_value("current_filter", &encode_filter(filter));
  }
  if method == Method::OpenFile {
    results.insert("writable", selection.is_writable);
  }
  results
}

/// The part of `wayland:HANDLE` that Wayland knows.
pub fn wayland_parent(parent: &str) -> Option<&str> {
  parent
    .strip_prefix("wayland:")
    .filter(|handle| !handle.is_empty())
}

/// Bytes of a name for a text field; anything that is not UTF-8 is replaced.
pub fn display_name(name: &OsStr) -> String {
  String::from_utf8_lossy(name.as_bytes()).into_owned()
}

#[cfg(test)]
mod tests {
  use super::*;
  use gtk::glib;

  /// Options as the portal prints them.
  fn call(method: Method, options: &str) -> Call {
    let text =
      format!("(objectpath '/request/1', 'app', 'wayland:abc', 'Title', @a{{sv}} {options})");
    let parameters = Variant::parse(Some(VariantTy::new("(osssa{sv})").unwrap()), &text).unwrap();
    decode(method, &parameters).unwrap()
  }

  #[test]
  fn an_open_request_keeps_filters_and_choices() {
    let call = call(
      Method::OpenFile,
      "{'multiple': <true>, 'accept_label': <'_Attach'>, 'modal': <false>,
        'filters': <[('Images', [(uint32 0, '*.png'), (1, 'image/jpeg')]), ('All', [(0, '*')])]>,
        'current_filter': <('All', [(uint32 0, '*')])>,
        'choices': <[('enc', 'Encoding', [('utf8', 'UTF-8')], 'utf8'), ('ro', 'Copy', [], 'true')]>,
        'current_folder': <b'/work/a b'>}",
    );
    assert_eq!(call.handle, "/request/1");
    assert_eq!(wayland_parent(&call.parent), Some("abc"));
    let request = call.request;
    assert_eq!(request.purpose, Purpose::OpenFiles { is_multiple: true });
    assert_eq!(request.accept_label.as_deref(), Some("_Attach"));
    assert!(!request.is_modal);
    assert_eq!(request.folder, Some("/work/a b".into()));
    assert_eq!(request.filters.len(), 2);
    assert_eq!(request.current_filter, Some(1));
    assert_eq!(request.choices[0].options.len(), 1);
    assert!(request.choices[1].options.is_empty());
  }

  #[test]
  fn an_empty_request_uses_the_defaults_of_the_portal() {
    let request = call(Method::OpenFile, "{}").request;
    assert_eq!(request.purpose, Purpose::OpenFiles { is_multiple: false });
    assert!(request.is_modal);
    assert_eq!(request.folder, None);
    assert_eq!(request.current_filter, None);
    let request = call(Method::OpenFile, "{'directory': <true>}").request;
    assert_eq!(request.purpose, Purpose::OpenFolders { is_multiple: false });
  }

  #[test]
  fn suggested_names_never_leave_the_folder() {
    let name = |options| match call(Method::SaveFile, options).request.purpose {
      Purpose::Save { name } => name,
      other => panic!("{other:?}"),
    };
    assert_eq!(name("{'current_name': <'../../.bashrc'>}"), ".bashrc");
    assert_eq!(name("{'current_name': <'..'>}"), "");
    let request = call(
      Method::SaveFile,
      "{'current_file': <b'/work/old.txt'>, 'current_folder': <b'/other'>}",
    )
    .request;
    assert_eq!(request.folder, Some("/work".into()));
    assert_eq!(
      request.purpose,
      Purpose::Save {
        name: "old.txt".into()
      }
    );
    let request = call(
      Method::SaveFiles,
      "{'files': <[b'a.txt', b'../b.txt', b'']>}",
    )
    .request;
    assert_eq!(
      request.purpose,
      Purpose::SaveMany {
        names: vec!["a.txt".into(), "b.txt".into()]
      }
    );
  }

  #[test]
  fn options_of_another_type_and_relative_folders_are_ignored() {
    let request = call(
      Method::OpenFile,
      "{'multiple': <'yes'>, 'filters': <3>, 'current_folder': <b'relative'>}",
    )
    .request;
    assert_eq!(request.purpose, Purpose::OpenFiles { is_multiple: false });
    assert!(request.filters.is_empty());
    assert_eq!(request.folder, None);
  }

  #[test]
  fn the_answer_has_the_type_and_the_addresses_the_portal_expects() {
    let request = call(
      Method::OpenFile,
      "{'filters': <[('Images', [(uint32 0, '*.png'), (1, 'image/jpeg')])]>}",
    )
    .request;
    let selection = Selection {
      paths: vec![PathBuf::from(OsStr::from_bytes(b"/work/caf\xe9 #1.png"))],
      filter: Some(0),
      choices: vec![("enc".into(), "utf8".into())],
      is_writable: true,
    };
    let answer = encode(Method::OpenFile, &request, &Outcome::Selected(selection));
    assert_eq!(answer.type_().as_str(), "(ua{sv})");
    assert_eq!(answer.child_value(0).get::<u32>(), Some(0));
    let results = VariantDict::new(Some(&answer.child_value(1)));
    assert_eq!(
      results.lookup::<Vec<String>>("uris").unwrap().unwrap(),
      ["file:///work/caf%E9%20%231.png"]
    );
    assert_eq!(results.lookup::<bool>("writable").unwrap(), Some(true));
    let filter = results
      .lookup_value("current_filter", None::<&glib::VariantTy>)
      .unwrap();
    assert_eq!(filter.type_().as_str(), "(sa(us))");
    let cancelled = encode(Method::SaveFile, &request, &Outcome::Cancelled);
    assert_eq!(cancelled.type_().as_str(), "(ua{sv})");
    assert_eq!(cancelled.child_value(0).get::<u32>(), Some(1));
  }
}
