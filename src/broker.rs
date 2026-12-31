use {
  crate::published_message::PublishedMessage, std::collections::HashMap,
  tokio::sync::broadcast::Sender,
};

#[derive(Debug)]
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
}

#[cfg(test)]
#[path = "./tests/broker_tests.rs"]
mod broker_tests;
