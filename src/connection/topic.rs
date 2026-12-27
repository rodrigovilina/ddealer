use {
  crate::{broker::Broker, connection::Connection},
  std::sync::Arc,
  tokio::sync::Mutex,
};

impl Connection {
  pub(super) async fn handle_topic_message(&self, broker: &Arc<Mutex<Broker>>, name: &str) {
    let response: String = match broker.lock().await.create_topic(name) {
      Some(_) => "CREATED\n".into(),
      None => "ALREADY CREATED\n".into(),
    };

    self.write_to_client(response).await;
  }
}
