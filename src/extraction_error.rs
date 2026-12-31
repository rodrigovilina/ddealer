use std::string::FromUtf8Error;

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

#[cfg(test)]
#[path = "./tests/extraction_error_tests.rs"]
mod extraction_error_tests;
