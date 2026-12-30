use {
  bytes::Bytes,
  std::collections::HashMap,
  tokio::sync::broadcast::{Receiver, Sender},
};

pub struct Broker {
  pub topics: HashMap<String, Sender<Bytes>>,
}

impl Broker {
  pub fn new() -> Self {
    Self {
      topics: HashMap::new(),
    }
  }

  pub fn create_topic(&mut self, name: &str) -> Option<&Sender<Bytes>> {
    if self.topics.contains_key(name) {
      None
    } else {
      let (sender, _) = tokio::sync::broadcast::channel::<Bytes>(16);
      self.topics.insert(name.to_owned(), sender);
      tracing::info!(topic = %name, "Topic Created");
      self.topics.get(name)
    }
  }

  pub fn publish(&self, topic: &str, message: Bytes) -> PublishResult {
    let sender: Option<&Sender<Bytes>> = self.topics.get(topic);

    sender.map_or(PublishResult::TopicNotFound, |sender: &Sender<Bytes>| {
      Self::publish_to_sender(sender, message)
    })
  }

  pub fn subscribe(&self, topic: &String) -> Option<Receiver<Bytes>> {
    let sender: Option<&Sender<Bytes>> = self.topics.get(topic);

    sender.map(tokio::sync::broadcast::Sender::subscribe)
  }

  fn publish_to_sender(sender: &Sender<Bytes>, message: Bytes) -> PublishResult {
    sender
      .send(message)
      .map_or(PublishResult::NoSubscribers, PublishResult::Published)
  }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PublishResult {
  Published(usize),
  NoSubscribers,
  TopicNotFound,
}

#[cfg(test)]
#[path = "./tests/broker_tests.rs"]
mod broker_tests;
