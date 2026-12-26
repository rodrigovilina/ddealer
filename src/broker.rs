use {
  std::{collections::HashMap, sync::Arc},
  tokio::sync::{
    Mutex,
    broadcast::{Receiver, Sender},
  },
};

pub struct Broker {
  pub topics: HashMap<String, Sender<String>>,
}

impl Broker {
  pub fn new() -> Arc<Mutex<Self>> {
    Arc::new(Mutex::new(Self {
      topics: HashMap::new(),
    }))
  }

  pub fn create_topic(&mut self, name: &str) -> Option<&Sender<String>> {
    if self.topics.contains_key(name) {
      None
    } else {
      let (sender, _) = tokio::sync::broadcast::channel::<String>(16);
      self.topics.insert(name.to_owned(), sender);
      tracing::info!(topic = %name, "Topic Created");
      self.topics.get(name)
    }
  }

  pub fn publish(&self, name: &str, message: String) -> PublishResult {
    let sender: Option<&Sender<String>> = self.topics.get(name);

    sender.map_or(PublishResult::TopicNotFound, |sender: &Sender<String>| {
      Self::publish_to_sender(sender, message)
    })
  }

  fn publish_to_sender(sender: &Sender<String>, message: String) -> PublishResult {
    sender
      .send(message)
      .map_or(PublishResult::NoSubscribers, PublishResult::Published)
  }

  pub fn subscribe(&self, topic: &String) -> Option<Receiver<String>> {
    let sender: Option<&Sender<String>> = self.topics.get(topic);

    sender.map(tokio::sync::broadcast::Sender::subscribe)
  }
}

pub enum PublishResult {
  Published(usize),
  NoSubscribers,
  TopicNotFound,
}
