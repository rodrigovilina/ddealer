use std::{
  error::Error,
  fmt::{Display, Formatter},
  string::FromUtf8Error,
};

#[derive(Debug)]
pub enum ExtractionError {
  InvalidUtf8(FromUtf8Error),
  InvalidJson(serde_json::Error),
}

impl From<FromUtf8Error> for ExtractionError {
  fn from(error: FromUtf8Error) -> Self {
    Self::InvalidUtf8(error)
  }
}

impl From<serde_json::Error> for ExtractionError {
  fn from(error: serde_json::Error) -> Self {
    Self::InvalidJson(error)
  }
}

impl Display for ExtractionError {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::InvalidUtf8(error) => write!(f, "Invalid UTF-8: {error}"),
      Self::InvalidJson(error) => write!(f, "Invalid JSON: {error}"),
    }
  }
}

impl Error for ExtractionError {}

#[cfg(test)]
#[path = "./tests/extraction_error_tests.rs"]
mod extraction_error_tests;
