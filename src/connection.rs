use {
  crate::{
    json_serializer::JsonSerializer, response::Response, response_serializer::ResponseSerializer,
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
}

#[cfg(test)]
#[path = "./tests/connection_tests.rs"]
mod connection_tests;
