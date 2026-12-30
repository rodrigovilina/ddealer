use {
  crate::{
    broker::{Broker, PublishResult},
    connection::Connection,
    topic::Topic,
  },
  std::sync::Arc,
  tokio::sync::Mutex,
};

impl Connection {
  pub(super) async fn handle_publish_message(
    &self,
    broker: &Arc<Mutex<Broker>>,
    topic: &Topic,
    message: &str,
  ) {
    let publish_result: PublishResult = broker
      .lock()
      .await
      .publish(topic.name(), message.to_owned());

    let response: String = match publish_result {
      PublishResult::Published(n) => {
        tracing::info!(topic = %topic.name(), subscribers = n, "Message published");

        format!("OK ({n})\n")
      },
      PublishResult::NoSubscribers => "OK (0)\n".into(),
      PublishResult::TopicNotFound => "TOPIC NOT FOUND\n".into(),
    };

    self.write_to_client(response).await;
  }
}
