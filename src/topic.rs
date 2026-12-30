use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Topic(String);

#[derive(Debug)]
pub enum TopicError {
  Empty,
  ContainsWhitespace,
}

impl std::fmt::Display for TopicError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Empty => write!(f, "Topic name cannot be empty"),
      Self::ContainsWhitespace => write!(f, "Topic name cannot contain whitespace"),
    }
  }
}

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

  #[must_use]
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

impl<'de> Deserialize<'de> for Topic {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    let value: String = String::deserialize(deserializer)?;

    Self::try_from(value).map_err(serde::de::Error::custom)
  }
}
