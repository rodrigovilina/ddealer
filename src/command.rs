use {
  crate::{payload::Payload, topic::Topic},
  serde::{Deserialize, Serialize},
  std::collections::HashMap,
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Command {
  Ping,
  Topics,
  Topic {
    name: Topic,
  },
  DeleteTopic {
    name: Topic,
  },
  Subscriptions,
  Subscribe {
    topic: Topic,
  },
  Unsubscribe {
    topic: Topic,
  },
  Publish {
    topic: Topic,
    message: Payload,
    headers: Option<HashMap<String, String>>,
  },
}
