use {
  crate::{published_message::PublishedMessage, topic::Topic},
  std::collections::HashMap,
  tokio::sync::broadcast::{Receiver, Sender, channel},
};

const CAPACITY: usize = 16;

#[derive(Debug)]
pub struct Broker {
  next_message_id: u64,
  pub topics: HashMap<Topic, Sender<PublishedMessage>>,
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

  pub fn create_topic(&mut self, topic: &Topic) -> Option<&Sender<PublishedMessage>> {
    if self.topics.contains_key(topic) {
      None
    } else {
      let (sender, _): (Sender<PublishedMessage>, Receiver<PublishedMessage>) =
        channel::<PublishedMessage>(CAPACITY);
      self.topics.insert(topic.clone(), sender);
      self.topics.get(topic)
    }
  }

  pub fn subscribe(&self, topic: &Topic) -> Option<Receiver<PublishedMessage>> {
    let sender: Option<&Sender<PublishedMessage>> = self.topics.get(topic);

    sender.map(tokio::sync::broadcast::Sender::subscribe)
  }
}

#[cfg(test)]
#[path = "./tests/broker_tests.rs"]
mod broker_tests;
