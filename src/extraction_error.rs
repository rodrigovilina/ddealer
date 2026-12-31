use std::string::FromUtf8Error;

#[derive(Debug)]
pub enum ExtractionError {
  InvalidUtf8(FromUtf8Error),
  InvalidJson(serde_json::Error),
}
