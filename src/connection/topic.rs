use {
  crate::{broker::Broker, connection::Connection},
  std::sync::Arc,
  tokio::sync::Mutex,
};

impl Connection {
  pub(super) async fn handle_topic_message(&self, broker: &Arc<Mutex<Broker>>, name: &str) {
    match broker.lock().await.create_topic(name) {
      Some(_) => self.write_to_client("CREATED\n".to_owned()).await,
      None => self.write_to_client("ALREADY CREATED\n".to_owned()).await,
    }
  }
}
