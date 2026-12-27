//! The part of ARGVUS Files that does not depend on a toolkit: what a folder
//! holds and in which order, the filters and the names an application asks
//! for, the preferences and the translated texts.

pub mod batch_rename;
pub mod entry;
pub mod filter;
pub mod folder_colors;
pub mod history;
pub mod name;
pub mod operation;
pub mod preferences;
pub mod request;
pub mod search;
pub mod settings;
mod state_file;
pub mod texts;

const I18N_DOMAIN: &str = "files";
