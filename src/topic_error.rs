use std::fmt::{Display, Formatter, Result};

#[derive(Debug, PartialEq, Eq)]
pub enum TopicError {
  Empty,
  ContainsWhitespace,
}

impl Display for TopicError {
  fn fmt(&self, f: &mut Formatter<'_>) -> Result {
    match self {
      Self::Empty => write!(f, "Topic name cannot be empty"),
      Self::ContainsWhitespace => write!(f, "Topic name cannot contain whitespace"),
    }
  }
}

#[cfg(test)]
#[path = "./tests/topic_error_tests.rs"]
mod topic_error_tests;
