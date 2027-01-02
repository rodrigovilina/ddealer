use {
  crate::{
    broker::Broker, json_serializer::JsonSerializer, payload::Payload,
    publish_result::PublishResult, published_message::PublishedMessage, response::Response,
    response_serializer::ResponseSerializer, subscription::Subscription, topic::Topic,
  },
  std::{collections::HashMap, io::Error, net::SocketAddr, sync::Arc},
  tokio::{
    io::AsyncWriteExt,
    net::{
      TcpStream,
      tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::{
      Mutex, MutexGuard,
      broadcast::{self, Receiver, Sender, error::RecvError},
    },
    task::{AbortHandle, JoinSet},
  },
};

const BUFFER_SIZE: usize = 1024;

pub struct Connection {
  pub reader: OwnedReadHalf,
  pub writer: Arc<Mutex<OwnedWriteHalf>>,
  pub addr: SocketAddr,

  pub buffer: [u8; BUFFER_SIZE],
  pub message_buffer: Vec<u8>,

  pub subscriptions: HashMap<Topic, AbortHandle>,
  pub subscription_tasks: JoinSet<()>,
}

impl Connection {
  pub fn new(socket: TcpStream, addr: SocketAddr) -> Self {
    let (reader, writer): (OwnedReadHalf, OwnedWriteHalf) = socket.into_split();
    let buffer: [u8; 1024] = [0u8; BUFFER_SIZE];
    let message_buffer: Vec<u8> = Vec::new();
    let subscription_tasks: JoinSet<()> = JoinSet::new();

    Self {
      reader,
      writer: Arc::new(Mutex::new(writer)),
      addr,
      buffer,
      message_buffer,
      subscriptions: HashMap::new(),
      subscription_tasks,
    }
  }

  pub async fn try_write_to_client(&self, response: String) -> Result<(), Error> {
    self
      .writer
      .lock()
      .await
      .write_all(response.as_bytes())
      .await
  }

  async fn write_response<S: ResponseSerializer>(
    &self,
    response: &Response,
    serializer: &S,
  ) -> Result<(), Error> {
    let response: String = serializer.serialize(response)?;
    self.try_write_to_client(response + "\n").await
  }

  async fn handle_ping(&self) -> Result<(), Error> {
    self.write_response(&Response::Pong, &JsonSerializer).await
  }

  async fn handle_topic(&self, broker: &Arc<Mutex<Broker>>, topic: &Topic) -> Result<(), Error> {
    let response: Response = match broker.lock().await.create_topic(topic) {
      Some(_) => Response::TopicCreated {
        topic: topic.clone(),
      },
      None => Response::TopicAlreadyExists {
        topic: topic.clone(),
      },
    };

    self.write_response(&response, &JsonSerializer).await
  }

  async fn handle_topics(&self, broker: &Arc<Mutex<Broker>>) -> Result<(), Error> {
    let mut topics: Vec<Topic> = broker.lock().await.topics.keys().cloned().collect();
    topics.sort();
    let response: Response = Response::Topics { topics };

    self.write_response(&response, &JsonSerializer).await
  }

  async fn handle_delete_topic(
    &self,
    broker: &Arc<Mutex<Broker>>,
    topic: &Topic,
  ) -> Result<(), Error> {
    let result: bool = broker.lock().await.delete_topic(topic);
    let response: Response = if result {
      Response::TopicDeleted {
        topic: topic.clone(),
      }
    } else {
      Response::TopicNotFound {
        topic: topic.clone(),
      }
    };
    self.write_response(&response, &JsonSerializer).await
  }

  async fn handle_subscribe(
    &mut self,
    broker: &Arc<Mutex<Broker>>,
    topic: &Topic,
  ) -> Result<(), Error> {
    if self.subscriptions.contains_key(topic) {
      let response: Response = Response::AlreadySubscribed {
        topic: topic.clone(),
      };
      return self.write_response(&response, &JsonSerializer).await;
    }

    let receiver: Option<Receiver<PublishedMessage>> = broker.lock().await.subscribe(topic);

    if let Some(receiver) = receiver {
      self.subscribe_to_topic(topic, receiver).await
    } else {
      let response: Response = Response::TopicNotFound {
        topic: topic.clone(),
      };
      self.write_response(&response, &JsonSerializer).await
    }
  }

  async fn handle_subscriptions(&self) -> Result<(), Error> {
    let mut topics: Vec<Topic> = self.subscriptions.keys().cloned().collect();
    topics.sort();
    let response: Response = Response::Subscriptions { topics };
    self.write_response(&response, &JsonSerializer).await
  }

  async fn handle_unsubscribe(&mut self, topic: &Topic) -> Result<(), Error> {
    if let Some(abort_handle) = self.subscriptions.remove(topic) {
      abort_handle.abort();

      let response: Response = Response::Unsubscribed {
        topic: topic.clone(),
      };
      self.write_response(&response, &JsonSerializer).await
    } else {
      let response: Response = Response::NotSubscribed {
        topic: topic.clone(),
      };
      self.write_response(&response, &JsonSerializer).await
    }
  }

  async fn handle_publish(
    &self,
    broker: &Arc<Mutex<Broker>>,
    topic: &Topic,
    payload: Payload,
    headers: HashMap<String, String>,
  ) -> Result<(), Error> {
    let publish_result: PublishResult = broker.lock().await.publish(topic, payload, headers);

    let response: Response = match publish_result {
      PublishResult::Published { id, subscribers } => Response::Published { id, subscribers },
      PublishResult::NoSubscribers { id } => Response::Published { id, subscribers: 0 },
      PublishResult::TopicNotFound => Response::TopicNotFound {
        topic: topic.clone(),
      },
    };

    self.write_response(&response, &JsonSerializer).await
  }

  async fn subscribe_to_topic(
    &mut self,
    topic: &Topic,
    receiver: Receiver<PublishedMessage>,
  ) -> Result<(), Error> {
    let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::clone(&self.writer);
    let mut subscription: Subscription = Subscription::new(topic.clone(), receiver, writer);
    let abort_handle: AbortHandle = self.subscription_tasks.spawn(subscription.run());
    self.subscriptions.insert(topic.clone(), abort_handle);
    // tracing::info!(topic = %topic, "Subscription Created");
    let response: Response = Response::Subscribed {
      topic: topic.clone(),
    };
    self.write_response(&response, &JsonSerializer).await
  }
}

#[cfg(test)]
#[path = "./tests/connection_tests.rs"]
mod connection_tests;
