use {
  crate::{
    broker::{Broker, PublishResult},
    connection::Connection,
    payload::Payload,
    topic::Topic,
  },
  std::{collections::HashMap, sync::Arc},
  tokio::sync::Mutex,
};

impl Connection {
  pub(super) async fn handle_publish_message(
    &self,
    broker: &Arc<Mutex<Broker>>,
    topic: &Topic,
    payload: Payload,
    headers: HashMap<String, String>,
  ) {
    let publish_result: PublishResult = broker.lock().await.publish(topic.name(), payload, headers);

    let response: String = match publish_result {
      PublishResult::Published { id, subscribers } => {
        tracing::info!(topic = %topic.name(), subscribers = subscribers, "Message published");

        format!("OK ({subscribers}) (id: {id})\n")
      },
      PublishResult::NoSubscribers { id } => format!("OK (0) (id: {id})\n"),
      PublishResult::TopicNotFound => "TOPIC NOT FOUND\n".into(),
    };

    self.write_to_client(response).await;
  }
}
