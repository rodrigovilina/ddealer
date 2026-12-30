use {
  crate::{broker::Broker, connection::Connection, topic::Topic},
  bytes::Bytes,
  std::sync::Arc,
  tokio::{
    io::AsyncWriteExt,
    net::tcp::OwnedWriteHalf,
    sync::{
      Mutex, MutexGuard,
      broadcast::{Receiver, error::RecvError},
    },
    task::AbortHandle,
  },
};

impl Connection {
  pub(super) async fn handle_subscribe_message(
    &mut self,
    broker: &Arc<Mutex<Broker>>,
    topic: &Topic,
  ) {
    if self.subscriptions.contains_key(topic.name()) {
      self
        .write_to_client("ALREADY SUBSCRIBED\n".to_owned())
        .await;
      return;
    }

    let receiver: Option<Receiver<Bytes>> = broker.lock().await.subscribe(topic.name());

    match receiver {
      Some(receiver) => self.subscribe_to_topic(topic.name(), receiver).await,
      None => {
        self.write_to_client("TOPIC NOT FOUND\n".to_owned()).await;
      },
    }
  }

  async fn subscribe_to_topic(&mut self, topic: &String, receiver: Receiver<Bytes>) {
    let topic: String = topic.to_owned();
    let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::clone(&self.writer);
    let abort_handle: AbortHandle =
      self
        .subscription_tasks
        .spawn(read_subscription(topic.clone(), receiver, writer));
    self.subscriptions.insert(topic.clone(), abort_handle);
    tracing::info!(topic = %topic, "Subscription Created");
    self.write_to_client("SUBSCRIBED\n".to_owned()).await;
  }
}

async fn read_subscription(
  topic: String,
  mut receiver: Receiver<Bytes>,
  writer: Arc<Mutex<OwnedWriteHalf>>,
) {
  loop {
    match receiver.recv().await {
      Ok(message) => {
        let mut writer: MutexGuard<'_, OwnedWriteHalf> = writer.lock().await;
        let message: String = String::from_utf8(message.to_vec()).unwrap();
        let response: String = format!("{topic}: {message}\n");

        if let Err(e) = writer.write_all(response.as_bytes()).await {
          tracing::error!(topic = %topic, error = %e, "Failed to deliver message to subscriber");
          break;
        }
      },
      Err(RecvError::Lagged(n)) => {
        tracing::warn!(topic = %topic, skipped_messages = n, "Subscriber lagged behind");
      },
      Err(RecvError::Closed) => {
        tracing::debug!(topic = %topic, "Subscription channel closed");
        break;
      },
    }
  }
}
