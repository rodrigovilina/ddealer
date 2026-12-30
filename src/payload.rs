use bytes::Bytes;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload(Bytes);

impl Payload {
  pub fn new(bytes: impl Into<Bytes>) -> Self {
    Self(bytes.into())
  }
}

#[cfg(test)]
#[path = "./tests/payload_tests.rs"]
mod payload_tests;
