use {
  crate::{
    payload::Payload, publish_result::PublishResult, published_message::PublishedMessage,
    topic::Topic,
  },
  std::collections::HashMap,
  time::OffsetDateTime,
  tokio::sync::broadcast::{Receiver, Sender, channel, error::SendError},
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

  pub fn delete_topic(&mut self, topic: &Topic) -> bool {
    self.topics.remove(topic).is_some()
  }

  pub fn subscribe(&self, topic: &Topic) -> Option<Receiver<PublishedMessage>> {
    let sender: Option<&Sender<PublishedMessage>> = self.topics.get(topic);

    sender.map(tokio::sync::broadcast::Sender::subscribe)
  }

  pub fn publish(
    &mut self,
    topic: &Topic,
    payload: Payload,
    headers: HashMap<String, String>,
  ) -> PublishResult {
    if !self.topics.contains_key(topic) {
      return PublishResult::TopicNotFound;
    }

    let id: u64 = self.next_message_id();
    let timestamp: OffsetDateTime = OffsetDateTime::now_utc();
    let message: PublishedMessage = PublishedMessage {
      id,
      timestamp,
      payload,
      headers,
    };
    let sender: &Sender<PublishedMessage> = &self.topics[topic];
    let publish_result: Result<usize, SendError<PublishedMessage>> = sender.send(message);

    publish_result.map_or(PublishResult::NoSubscribers { id }, |subscribers| {
      PublishResult::Published { id, subscribers }
    })
  }
}

#[cfg(test)]
#[path = "./tests/broker_tests.rs"]
mod broker_tests;
