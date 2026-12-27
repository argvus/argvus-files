//! New names for several files at once.

use crate::name;
use crate::operation::{Done, Reason, Report, publish};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What to do with each name. The extension of a file is never searched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
  /// Text replaced in the name; empty changes nothing.
  pub find: String,
  pub replacement: String,
  /// The new name: `{name}` is the old one and `{n}` a number, with as many
  /// digits as `n` is repeated (`{nnn}` gives `001`). Empty keeps the name.
  pub template: String,
}

impl Rules {
  /// The name number `position` of `count` files, from 0.
  fn apply(&self, path: &Path, is_folder: bool, position: usize) -> Option<OsString> {
    let name = path.file_name()?;
    let (stem, extension) = if is_folder {
      (Some(name), None)
    } else {
      (path.file_stem(), path.extension())
    };
    // Names that are not UTF-8 cannot be edited as text without losing bytes.
    let mut stem = stem?.to_str()?.to_owned();
    if !self.find.is_empty() {
      stem = stem.replace(&self.find, &self.replacement);
    }
    if !self.template.is_empty() {
      stem = fill(&self.template, &stem, position + 1);
    }
    let mut name = OsString::from(stem);
    if let Some(extension) = extension {
      name.push(".");
      name.push(extension);
    }
    Some(name)
  }
}

fn fill(template: &str, name: &str, number: usize) -> String {
  let mut text = String::new();
  let mut rest = template;
  while let Some(start) = rest.find('{') {
    let (before, after) = rest.split_at(start);
    text.push_str(before);
    let Some(end) = after.find('}') else {
      rest = after;
      break;
    };
    match &after[1..end] {
      "name" => text.push_str(name),
      digits if !digits.is_empty() && digits.chars().all(|digit| digit == 'n') => {
        text.push_str(&format!("{number:0width$}", width = digits.len()));
      }
      _ => text.push_str(&after[..=end]),
    }
    rest = &after[end + 1..];
  }
  text.push_str(rest);
  text
}

/// One line of the preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
  pub path: PathBuf,
  pub name: OsString,
  /// The name cannot be used, or two files would have it.
  pub is_refused: bool,
}

/// The new names, in the order of `files`, each with whether it is a folder.
pub fn plan(files: &[(PathBuf, bool)], rules: &Rules) -> Vec<Change> {
  let mut changes: Vec<Change> = files
    .iter()
    .enumerate()
    .map(|(position, (path, is_folder))| {
      let new = rules.apply(path, *is_folder, position);
      Change {
        is_refused: !new.as_ref().is_some_and(|name| name::is_valid(name)),
        name: new.unwrap_or_else(|| path.file_name().unwrap_or_default().to_owned()),
        path: path.clone(),
      }
    })
    .collect();
  let sources: HashSet<PathBuf> = files.iter().map(|(path, _)| path.clone()).collect();
  let mut used = HashSet::new();
  for change in &mut changes {
    let target = change.path.with_file_name(&change.name);
    // A name of the list is free by the time it is used.
    let is_taken = !sources.contains(&target) && target.symlink_metadata().is_ok();
    change.is_refused |= is_taken || !used.insert(target);
  }
  changes
}

/// Changes the names. Every file first gets a temporary one, so that files can
/// take the names of each other; one that fails keeps the name it had.
pub fn run(changes: &[Change]) -> Report {
  let mut report = Report::default();
  if changes.iter().any(|change| change.is_refused) {
    return report;
  }
  let mut waiting = Vec::new();
  for (position, change) in changes.iter().enumerate() {
    let target = change.path.with_file_name(&change.name);
    if target == change.path {
      continue;
    }
    let temporary = change
      .path
      .with_file_name(format!(".argvus-{}-{position}.rename", std::process::id()));
    match publish(&change.path, &temporary, false) {
      Ok(()) => waiting.push((&change.path, temporary, target)),
      Err(error) => report.fail(&change.path, error.into()),
    }
  }
  for (source, temporary, target) in waiting {
    match publish(&temporary, &target, false) {
      Ok(()) => report.done.push(Done {
        source: source.clone(),
        target,
        has_replaced: false,
      }),
      Err(error) => {
        report.fail(source, error.into());
        if let Err(error) = publish(&temporary, source, false) {
          report.fail(&temporary, Reason::from(error));
        }
      }
    }
  }
  report
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::fs;

  fn names(changes: &[Change]) -> Vec<&str> {
    changes
      .iter()
      .map(|change| change.name.to_str().unwrap())
      .collect()
  }

  fn files(folder: &Path, names: &[&str]) -> Vec<(PathBuf, bool)> {
    names
      .iter()
      .map(|name| {
        let path = folder.join(name);
        fs::write(&path, name).unwrap();
        (path, false)
      })
      .collect()
  }

  #[test]
  fn names_follow_the_rules_and_keep_their_extension() {
    let folder = tempfile::tempdir().unwrap();
    let files = files(folder.path(), &["IMG_1.txt.png", "IMG_2.png"]);
    let rules = Rules {
      find: "IMG_".into(),
      replacement: String::new(),
      template: "trip {nnn} {name} {x}".into(),
    };
    assert_eq!(
      names(&plan(&files, &rules)),
      ["trip 001 1.txt {x}.png", "trip 002 2 {x}.png"]
    );
    assert_eq!(fill("{n", "a", 1), "{n");
    assert_eq!(
      names(&plan(&files, &Rules::default())),
      ["IMG_1.txt.png", "IMG_2.png"]
    );
  }

  #[test]
  fn repeated_and_taken_names_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let files = files(folder.path(), &["a.txt", "b.txt"]);
    fs::write(folder.path().join("taken.txt"), "").unwrap();
    let with = |template: &str| {
      plan(
        &files,
        &Rules {
          template: template.into(),
          ..Rules::default()
        },
      )
    };
    assert!(with("same")[1].is_refused);
    assert!(with("taken")[0].is_refused);
    assert!(with("a/{n}")[0].is_refused);
    assert_eq!(run(&with("same")), Report::default());
    assert!(files[0].0.exists());
  }

  #[test]
  fn files_can_take_the_names_of_each_other() {
    let folder = tempfile::tempdir().unwrap();
    let files = files(folder.path(), &["2.txt", "1.txt"]);
    let rules = Rules {
      template: "{n}".into(),
      ..Rules::default()
    };
    let report = run(&plan(&files, &rules));
    assert_eq!((report.done.len(), report.failures.len()), (2, 0));
    let read = |name: &str| fs::read_to_string(folder.path().join(name)).unwrap();
    assert_eq!(read("1.txt"), "2.txt");
    assert_eq!(read("2.txt"), "1.txt");
  }
}
