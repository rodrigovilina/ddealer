use {
  crate::{
    broker::{Broker, PublishResult},
    connection::Connection,
  },
  std::sync::Arc,
  tokio::sync::Mutex,
};

impl Connection {
  pub(super) async fn handle_publish_message(
    &self,
    broker: &Arc<Mutex<Broker>>,
    topic: &str,
    message: &str,
  ) {
    let publish_result: PublishResult = broker.lock().await.publish(topic, message.to_owned());

    match publish_result {
      PublishResult::Published(n) => {
        tracing::info!(topic = %topic, subscribers = n, "Message published");

        self
          .write_to_client(format!("OK (sent to {n} subscribers)\n").to_owned())
          .await;
      },
      PublishResult::NoSubscribers => {
        self
          .write_to_client("OK (sent to no subscribers)\n".to_string().clone())
          .await;
      },
      PublishResult::TopicNotFound => self.write_to_client("TOPIC_NOT_FOUND\n".to_owned()).await,
    }
  }
}
