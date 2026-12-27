//! The part of ARGVUS Files that does not depend on a toolkit: what a folder
//! holds and in which order, the filters and the names an application asks
//! for, the preferences and the translated texts.

pub mod entry;
pub mod filter;
pub mod name;
pub mod request;
pub mod settings;
pub mod texts;

const I18N_DOMAIN: &str = "files";
