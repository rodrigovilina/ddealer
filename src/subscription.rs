use {
  crate::{published_message::PublishedMessage, topic::Topic},
  std::sync::Arc,
  tokio::{
    io::AsyncWriteExt,
    net::tcp::OwnedWriteHalf,
    sync::{
      Mutex, MutexGuard,
      broadcast::{Receiver, error::RecvError},
    },
  },
};

pub struct Subscription {
  topic: Topic,
  receiver: Receiver<PublishedMessage>,
  writer: Arc<Mutex<OwnedWriteHalf>>,
}

impl Subscription {
  pub const fn new(
    topic: Topic,
    receiver: Receiver<PublishedMessage>,
    writer: Arc<Mutex<OwnedWriteHalf>>,
  ) -> Self {
    Self {
      topic,
      receiver,
      writer,
    }
  }

  pub async fn run(mut self) {
    loop {
      match self.receiver.recv().await {
        Ok(message) => {
          let mut writer: MutexGuard<'_, OwnedWriteHalf> = self.writer.lock().await;
          #[allow(clippy::unwrap_used)]
          let response: String = format!("{}\n", serde_json::to_string(&message).unwrap());

          if let Err(e) = writer.write_all(response.as_bytes()).await {
            // tracing::error!(topic = %topic, error = %e, "Failed to deliver message to subscriber");
            break;
          }
        },
        Err(RecvError::Lagged(n)) => {
          // tracing::warn!(topic = %topic, skipped_messages = n, "Subscriber lagged behind");
        },
        Err(RecvError::Closed) => {
          // tracing::debug!(topic = %topic, "Subscription channel closed");
          break;
        },
      }
    }
  }
}

#[cfg(test)]
#[path = "./tests/subscription_tests.rs"]
mod subscription_tests;
