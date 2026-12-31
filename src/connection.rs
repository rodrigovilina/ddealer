use {
  std::{collections::HashMap, net::SocketAddr, sync::Arc},
  tokio::{
    net::tcp::{OwnedReadHalf, OwnedWriteHalf},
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
