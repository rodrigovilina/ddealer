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

  pub const fn next_message_id(&mut self) -> u64 {
    let id: u64 = self.next_message_id;
    self.next_message_id += 1;
    id
  }
}

#[cfg(test)]
#[path = "./tests/broker_tests.rs"]
mod broker_tests;
