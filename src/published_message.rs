use {crate::payload::Payload, serde::Serialize, std::collections::HashMap, time::OffsetDateTime};

#[derive(Debug, Clone, Serialize)]
pub struct PublishedMessage {
  pub id: u64,
  pub timestamp: OffsetDateTime,
  pub payload: Payload,
  pub headers: HashMap<String, String>,
}
