use {
  crate::topic_error::TopicError,
  serde::{Deserialize, Deserializer, Serialize},
};

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

impl<'de> Deserialize<'de> for Topic {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    let value: String = String::deserialize(deserializer)?;

    Self::try_from(value).map_err(serde::de::Error::custom)
  }
}

#[cfg(test)]
#[path = "./tests/topic_tests.rs"]
mod topic_tests;
