//! The places visited, to go back and forward.

#[derive(Debug, Clone)]
pub struct History<P> {
  current: P,
  back: Vec<P>,
  forward: Vec<P>,
}

impl<P: PartialEq> History<P> {
  pub fn new(current: P) -> Self {
    Self {
      current,
      back: Vec::new(),
      forward: Vec::new(),
    }
  }

  pub fn current(&self) -> &P {
    &self.current
  }

  /// Goes to a new place. The open one is not visited twice.
  pub fn visit(&mut self, place: P) {
    if place != self.current {
      self.back.push(std::mem::replace(&mut self.current, place));
      self.forward.clear();
    }
  }

  /// Takes the place of the open one, which no longer exists.
  pub fn replace(&mut self, place: P) {
    self.current = place;
  }

  /// Returns whether there was a place to go back to.
  pub fn go_back(&mut self) -> bool {
    step(&mut self.back, &mut self.current, &mut self.forward)
  }

  pub fn go_forward(&mut self) -> bool {
    step(&mut self.forward, &mut self.current, &mut self.back)
  }

  pub fn can_go_back(&self) -> bool {
    !self.back.is_empty()
  }

  pub fn can_go_forward(&self) -> bool {
    !self.forward.is_empty()
  }
}

fn step<P>(from: &mut Vec<P>, current: &mut P, to: &mut Vec<P>) -> bool {
  let Some(place) = from.pop() else {
    return false;
  };
  to.push(std::mem::replace(current, place));
  true
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_new_place_forgets_the_way_forward() {
    let mut history = History::new("a");
    history.visit("b");
    history.visit("b");
    history.visit("c");
    assert!(history.go_back());
    assert_eq!(*history.current(), "b");
    assert!(history.go_forward());
    assert_eq!(*history.current(), "c");
    assert!(history.go_back() && history.go_back());
    assert!(!history.go_back());
    history.visit("d");
    assert!(!history.can_go_forward());
    assert!(history.go_back());
    assert_eq!(*history.current(), "a");
  }

  #[test]
  fn a_place_that_disappeared_is_replaced() {
    let mut history = History::new("a");
    history.visit("gone");
    history.replace("parent");
    assert!(history.go_back());
    assert_eq!(*history.current(), "a");
    assert!(history.go_forward());
    assert_eq!(*history.current(), "parent");
  }
}
