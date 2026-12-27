//! The kinds of file an application asks for.

/// One condition of a filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
  /// A file name pattern, such as `*.png`.
  Glob(String),
  /// A media type, such as `image/png` or `image/*`.
  Mime(String),
}

/// A named list of rules; a file that meets any of them is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
  pub name: String,
  pub rules: Vec<Rule>,
}

impl Filter {
  /// `is_type` answers whether the file has a media type. It is only called
  /// when no pattern matches, because finding the type is the slower test.
  pub fn accepts(&self, file_name: &str, is_type: impl Fn(&str) -> bool) -> bool {
    self
      .rules
      .iter()
      .any(|rule| matches!(rule, Rule::Glob(pattern) if matches_glob(pattern, file_name)))
      || self
        .rules
        .iter()
        .any(|rule| matches!(rule, Rule::Mime(mime) if is_type(mime)))
  }
}

/// Matches `*`, `?` and sets such as `[pP]`, the syntax the portal defines.
/// Applications write `*.[pP][nN][gG]` when the case does not matter.
pub fn matches_glob(pattern: &str, text: &str) -> bool {
  let pattern: Vec<char> = pattern.chars().collect();
  let text: Vec<char> = text.chars().collect();
  let (mut at_pattern, mut at_text) = (0, 0);
  // Where to go on after the last `*`, taking one more character with it.
  // Only the last one matters, so the time does not grow with their number.
  let mut retry: Option<(usize, usize)> = None;
  while at_text < text.len() {
    if pattern.get(at_pattern) == Some(&'*') {
      at_pattern += 1;
      retry = Some((at_pattern, at_text));
    } else if let Some(next) = match_one(&pattern, at_pattern, text[at_text]) {
      at_pattern = next;
      at_text += 1;
    } else if let Some((after_star, taken)) = retry {
      at_pattern = after_star;
      at_text = taken + 1;
      retry = Some((after_star, at_text));
    } else {
      return false;
    }
  }
  pattern[at_pattern..].iter().all(|rest| *rest == '*')
}

/// The position after the element at `start`, when it matches `character`.
fn match_one(pattern: &[char], start: usize, character: char) -> Option<usize> {
  match *pattern.get(start)? {
    '?' => Some(start + 1),
    '[' => match set_end(pattern, start) {
      Some(end) => is_in_set(&pattern[start + 1..end], character).then_some(end + 1),
      // Without its end, the bracket is an ordinary character.
      None => (character == '[').then_some(start + 1),
    },
    literal => (literal == character).then_some(start + 1),
  }
}

/// The `]` that closes a set; one right after the start belongs to the set.
fn set_end(pattern: &[char], start: usize) -> Option<usize> {
  let mut first = start + 1;
  if matches!(pattern.get(first), Some('!' | '^')) {
    first += 1;
  }
  (first + 1..pattern.len()).find(|index| pattern[*index] == ']')
}

fn is_in_set(set: &[char], character: char) -> bool {
  let (is_negated, set) = match set {
    ['!' | '^', rest @ ..] => (true, rest),
    _ => (false, set),
  };
  let mut index = 0;
  let mut is_found = false;
  while index < set.len() {
    if set.get(index + 1) == Some(&'-') && index + 2 < set.len() {
      is_found |= (set[index]..=set[index + 2]).contains(&character);
      index += 3;
    } else {
      is_found |= set[index] == character;
      index += 1;
    }
  }
  is_found != is_negated
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn patterns_follow_the_portal_syntax() {
    for (pattern, text, expected) in [
      ("*", "anything", true),
      ("*.png", "a.png", true),
      ("*.png", "a.PNG", false),
      ("*.[pP][nN][gG]", "a.PnG", true),
      ("*.tar.*", "a.tar.tar.gz", true),
      ("page-?.txt", "page-1.txt", true),
      ("page-?.txt", "page-12.txt", false),
      ("[0-9]*", "7up", true),
      ("[!0-9]*", "7up", false),
      ("[abc", "[abc", true),
      ("*é", "café", true),
      ("", "a", false),
      ("a*", "", false),
    ] {
      assert_eq!(matches_glob(pattern, text), expected, "{pattern} on {text}");
    }
  }

  #[test]
  fn many_stars_do_not_take_exponential_time() {
    let pattern = "*a".repeat(40) + "b";
    assert!(!matches_glob(&pattern, &"a".repeat(250)));
  }

  #[test]
  fn the_type_is_asked_only_when_no_pattern_matches() {
    let filter = Filter {
      name: "Images".into(),
      rules: vec![Rule::Mime("image/*".into()), Rule::Glob("*.png".into())],
    };
    assert!(filter.accepts("a.png", |_| panic!("the pattern was enough")));
    assert!(filter.accepts("a.jpg", |mime| mime == "image/*"));
    assert!(!filter.accepts("a.txt", |_| false));
  }
}
