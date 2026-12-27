//! What ARGVUS Files needs from the desktop, without a toolkit: media types,
//! the trash, bookmarks, archives, other applications and the thread where
//! operations run.
//!
//! A text interface would use this crate and `argvus-files-core` only. It would
//! read folders with [`item`], start work with [`job::start`] and answer its
//! events; every rule about files is already behind them.

pub mod archive;
pub mod bookmarks;
pub mod icon;
pub mod item;
pub mod job;
pub mod launch;
pub mod trash;
