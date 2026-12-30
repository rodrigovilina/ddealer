use {
  crate::{broker::Broker, connection::Connection, topic::Topic},
  std::sync::Arc,
  tokio::sync::Mutex,
};

impl Connection {
  pub(super) async fn handle_topic_message(&self, broker: &Arc<Mutex<Broker>>, topic: &Topic) {
    let response: String = match broker.lock().await.create_topic(topic.name()) {
      Some(_) => "CREATED\n".into(),
      None => "ALREADY CREATED\n".into(),
    };

    self.write_to_client(response).await;
  }
}
