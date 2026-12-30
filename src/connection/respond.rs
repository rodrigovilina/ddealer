use {
  crate::{
    broker::Broker,
    connection::Connection,
    message::{Command, Message},
  },
  std::sync::Arc,
  tokio::sync::Mutex,
};

impl Connection {
  pub async fn respond_to_message(&mut self, broker: &Arc<Mutex<Broker>>, message: Message) {
    match message.command {
      Command::Ping => self.handle_ping_message().await,
      Command::Topic { name } => self.handle_topic_message(broker, &name).await,
      Command::Publish {
        topic,
        message,
        headers,
      } => {
        self
          .handle_publish_message(broker, &topic, message, headers.unwrap_or_default())
          .await;
      },
      Command::Subscribe { topic } => self.handle_subscribe_message(broker, &topic).await,
    }
  }

  pub async fn respond_to_parse_error(
    &self,
    _error: &serde_json::Error,
  ) -> Result<(), std::io::Error> {
    self
      .try_write_to_client("There was an error when parsing the message\n".to_string())
      .await
  }
}
