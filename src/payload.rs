use {
  base64::{Engine, engine::general_purpose::STANDARD},
  bytes::Bytes,
  serde::{Deserialize, Serialize},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload(Bytes);

impl Payload {
  pub fn new(bytes: impl Into<Bytes>) -> Self {
    Self(bytes.into())
  }

  pub fn into_bytes(self) -> Bytes {
    self.0
  }

  pub fn from_base64(encoded: &str) -> Result<Self, base64::DecodeError> {
    let payload: Vec<u8> = STANDARD.decode(encoded)?;
    let payload: Bytes = Bytes::from(payload);

    Ok(Self(payload))
  }

  pub fn to_base64(&self) -> String {
    STANDARD.encode(&self.0)
  }
}

impl Serialize for Payload {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: serde::Serializer,
  {
    serializer.serialize_str(&self.to_base64())
  }
}

impl<'de> Deserialize<'de> for Payload {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>,
  {
    let encoded: String = String::deserialize(deserializer)?;

    Self::from_base64(&encoded).map_err(serde::de::Error::custom)
  }
}

#[cfg(test)]
#[path = "./tests/payload_tests.rs"]
mod payload_tests;
