use {
  crate::{
    broker::Broker,
    message::{Message, ParseError},
  },
  std::{collections::HashMap, io::Error, net::SocketAddr, sync::Arc},
  tokio::{
    io::AsyncWriteExt,
    net::{
      TcpStream,
      tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::Mutex,
    task::{AbortHandle, JoinSet},
  },
};

mod empty;
mod ping;
mod publish;
mod subscribe;
mod topic;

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
      Ok(()) => {},
      Err(e) => {
        tracing::error!(addr = %self.addr, error = %e, "Failed to write response to client");
      },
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

  pub async fn respond_to_message(&mut self, broker: &Arc<Mutex<Broker>>, message: &Message) {
    match message {
      Message::Empty => self.handle_empty_message().await,
      Message::Ping => self.handle_ping_message().await,
      Message::Topic(name) => self.handle_topic_message(broker, name).await,
      Message::Publish { topic, message: m } => {
        self.handle_publish_message(broker, topic, m).await;
      },
      Message::Subscribe(topic) => self.handle_subscribe_message(broker, topic).await,
    }
  }

  pub async fn respond_to_parse_error(&self, parse_error: &ParseError) -> Result<(), Error> {
    let response: String = match parse_error {
      ParseError::InvalidTopic(t) => format!("INVALID TOPIC ({t})\n"),
      ParseError::MissingArguments => "MISSING ARGUMENTS\n".into(),
      ParseError::MissingMessageSeparator => "MISSING MESSAGE SEPARATOR\n".into(),
      ParseError::MissingTopic => "MISSING TOPIC\n".into(),
      ParseError::UnknownCommand(command) => format!("UNKOWN: {command:?}\n"),
    };

    self.try_write_to_client(response).await
  }
}
