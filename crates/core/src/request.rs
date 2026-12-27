//! What an application asks the file chooser for, and what it gets back.

use crate::filter::Filter;
use std::ffi::OsString;
use std::path::PathBuf;

/// The kind of answer the application waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purpose {
  OpenFiles {
    is_multiple: bool,
  },
  OpenFolders {
    is_multiple: bool,
  },
  /// One new file, with the name the application suggests.
  Save {
    name: OsString,
  },
  /// A folder that receives files with these names.
  SaveMany {
    names: Vec<OsString>,
  },
}

impl Purpose {
  pub fn is_multiple(&self) -> bool {
    matches!(
      self,
      Self::OpenFiles { is_multiple: true } | Self::OpenFolders { is_multiple: true }
    )
  }

  /// Whether the answer is a folder, so files are only shown for reference.
  pub fn wants_folder(&self) -> bool {
    matches!(self, Self::OpenFolders { .. } | Self::SaveMany { .. })
  }

  pub fn is_save(&self) -> bool {
    matches!(self, Self::Save { .. } | Self::SaveMany { .. })
  }
}

/// An extra question the application adds to the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
  pub id: String,
  pub label: String,
  /// Identifier and text of each option. Without options it is a yes or no
  /// question, answered with `true` or `false`.
  pub options: Vec<(String, String)>,
  pub initial: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
  pub purpose: Purpose,
  pub title: String,
  /// Text of the button that accepts, when the application gives one.
  pub accept_label: Option<String>,
  pub is_modal: bool,
  pub folder: Option<PathBuf>,
  pub filters: Vec<Filter>,
  /// Position in `filters` of the one to start with.
  pub current_filter: Option<usize>,
  pub choices: Vec<Choice>,
}

/// What the user chose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
  pub paths: Vec<PathBuf>,
  /// Position in [`Request::filters`].
  pub filter: Option<usize>,
  /// Identifier of each choice with its answer.
  pub choices: Vec<(String, String)>,
  /// Whether the application may write to the opened files.
  pub is_writable: bool,
}

/// How a request ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
  Selected(Selection),
  Cancelled,
}
