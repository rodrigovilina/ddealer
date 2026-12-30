use {
  crate::payload::Payload,
  serde::Serialize,
  std::collections::HashMap,
  time::OffsetDateTime,
  tokio::sync::broadcast::{Receiver, Sender, error::SendError},
};

pub struct Broker {
  next_message_id: u64,
  pub topics: HashMap<String, Sender<PublishedMessage>>,
}

impl Broker {
  pub fn new() -> Self {
    Self {
      next_message_id: 1,
      topics: HashMap::new(),
    }
  }

  pub const fn next_message_id(&mut self) -> u64 {
    let id: u64 = self.next_message_id;
    self.next_message_id += 1;
    id
  }

  pub fn create_topic(&mut self, name: &str) -> Option<&Sender<PublishedMessage>> {
    if self.topics.contains_key(name) {
      None
    } else {
      let (sender, _) = tokio::sync::broadcast::channel::<PublishedMessage>(16);
      self.topics.insert(name.to_owned(), sender);
      tracing::info!(topic = %name, "Topic Created");
      self.topics.get(name)
    }
  }

  pub fn publish(
    &mut self,
    topic: &str,
    payload: Payload,
    headers: HashMap<String, String>,
  ) -> PublishResult {
    if !self.topics.contains_key(topic) {
      return PublishResult::TopicNotFound;
    }

    let id = self.next_message_id();
    let timestamp: OffsetDateTime = OffsetDateTime::now_utc();
    let message: PublishedMessage = PublishedMessage {
      id,
      timestamp,
      payload,
      headers,
    };

    let sender: &Sender<PublishedMessage> = &self.topics[topic];

    Self::publish_to_sender(sender, message)
  }

  pub fn subscribe(&self, topic: &String) -> Option<Receiver<PublishedMessage>> {
    let sender: Option<&Sender<PublishedMessage>> = self.topics.get(topic);

    sender.map(tokio::sync::broadcast::Sender::subscribe)
  }

  fn publish_to_sender(
    sender: &Sender<PublishedMessage>,
    message: PublishedMessage,
  ) -> PublishResult {
    let id: u64 = message.id;
    let publish_result: Result<usize, SendError<PublishedMessage>> = sender.send(message);

    publish_result.map_or(PublishResult::NoSubscribers { id }, |subscribers| {
      PublishResult::Published { id, subscribers }
    })
  }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PublishResult {
  Published { id: u64, subscribers: usize },
  NoSubscribers { id: u64 },
  TopicNotFound,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublishedMessage {
  pub id: u64,
  pub timestamp: OffsetDateTime,
  pub payload: Payload,
  pub headers: HashMap<String, String>,
}

#[cfg(test)]
#[path = "./tests/broker_tests.rs"]
mod broker_tests;
