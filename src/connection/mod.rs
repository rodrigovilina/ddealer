use {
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
mod respond;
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
}
