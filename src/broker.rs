use {
  crate::published_message::PublishedMessage, std::collections::HashMap,
  tokio::sync::broadcast::Sender,
};

pub struct Broker {
  next_message_id: u64,
  pub topics: HashMap<String, Sender<PublishedMessage>>,
}
