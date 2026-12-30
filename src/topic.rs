use {crate::topic_error::TopicError, serde::Serialize};

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Topic(String);

impl Topic {
  pub fn new(value: String) -> Result<Self, TopicError> {
    if value.is_empty() {
      return Err(TopicError::Empty);
    }

    if value.chars().any(char::is_whitespace) {
      return Err(TopicError::ContainsWhitespace);
    }

    Ok(Self(value))
  }

  pub const fn name(&self) -> &String {
    &self.0
  }
}

impl TryFrom<String> for Topic {
  type Error = TopicError;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    Self::new(value)
  }
}

#[cfg(test)]
#[path = "./tests/topic_tests.rs"]
mod topic_tests;
