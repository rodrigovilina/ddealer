use {
  crate::{
    broker::{Broker, PublishResult},
    logger,
    message::Message,
  },
  std::{collections::HashMap, net::SocketAddr, sync::Arc},
  tokio::{
    io::AsyncWriteExt,
    net::{
      TcpStream,
      tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::{
      Mutex, MutexGuard,
      broadcast::{Receiver, error::RecvError},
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

  pub subscriptions: HashMap<String, AbortHandle>,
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

  pub async fn write_to_client(&self, response: String) {
    match self
      .writer
      .lock()
      .await
      .write_all(response.as_bytes())
      .await
    {
      Ok(()) => logger::message_response(self.addr, &response),
      Err(e) => logger::message_response_error(self.addr, &e),
    }
  }

  pub async fn respond_to_message(&mut self, broker: &Arc<Mutex<Broker>>, message: &Message) {
    match message {
      Message::Empty => self.handle_empty_message().await,
      Message::Ping => self.handle_ping_message().await,
      Message::Topic(name) => self.handle_topic_message(broker, name).await,
      Message::Publish { topic, message: m } => {
        self.handle_publish_message(broker, topic, m).await;
      },
      Message::Subscribe(topic) => self.respond_to_subscribe_message(broker, topic).await,
      Message::Unknown(response) => self.handle_unknown_message(response).await,
    }
  }

  async fn handle_empty_message(&self) {
    self.write_to_client("EMPTY\n".to_owned()).await;
  }

  async fn handle_ping_message(&self) {
    self.write_to_client("PONG\n".to_owned()).await;
  }

  async fn handle_unknown_message(&self, response: &String) {
    self
      .write_to_client(format!("UNKOWN: {response:?}\n").to_owned())
      .await;
  }

  // TODO: Handle already created topics
  async fn handle_topic_message(&self, broker: &Arc<Mutex<Broker>>, name: &str) {
    broker.lock().await.create_topic(name);

    logger::list_topics(&broker.lock().await.topics.keys());

    self.write_to_client("CREATED\n".to_owned()).await;
  }

  async fn handle_publish_message(&self, broker: &Arc<Mutex<Broker>>, topic: &str, message: &str) {
    let publish_result: PublishResult = broker.lock().await.publish(topic, message.to_owned());

    match publish_result {
      PublishResult::Published(n) => {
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

  async fn respond_to_subscribe_message(&mut self, broker: &Arc<Mutex<Broker>>, topic: &String) {
    if self.subscriptions.contains_key(topic) {
      self
        .write_to_client("ALREADY SUBSCRIBED\n".to_owned())
        .await;
      return;
    }

    let receiver: Option<Receiver<String>> = broker.lock().await.subscribe(topic);

    match receiver {
      Some(receiver) => {
        let topic: String = topic.to_owned();
        let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::clone(&self.writer);

        let abort_handle: AbortHandle =
          self
            .subscription_tasks
            .spawn(read_subscription(topic.clone(), receiver, writer));

        self.subscriptions.insert(topic, abort_handle);

        self.write_to_client("SUBSCRIBED\n".to_owned()).await;
      },
      None => {
        self.write_to_client("TOPIC NOT FOUND\n".to_owned()).await;
      },
    }
  }
}

async fn read_subscription(
  topic: String,
  mut receiver: Receiver<String>,
  writer: Arc<Mutex<OwnedWriteHalf>>,
) {
  loop {
    match receiver.recv().await {
      Ok(message) => {
        let mut writer: MutexGuard<'_, OwnedWriteHalf> = writer.lock().await;
        let response: String = format!("{topic}: {message}\n");

        if let Err(_e) = writer.write_all(response.as_bytes()).await {
          // log
          break;
        }
      },
      Err(RecvError::Lagged(_)) => {
        // log
        // continue;
      },
      Err(RecvError::Closed) => {
        // log
        break;
      },
    }
  }
}
