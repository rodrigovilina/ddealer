use {
  std::{collections::HashMap, net::SocketAddr},
  tokio::{
    net::{
      TcpStream,
      tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::broadcast::Receiver,
  },
};

pub struct Connection {
  pub reader: OwnedReadHalf,
  pub writer: OwnedWriteHalf,
  pub addr: SocketAddr,
  pub subscriptions: HashMap<String, Receiver<String>>,
}

impl Connection {
  pub fn new(socket: TcpStream, addr: SocketAddr) -> Self {
    let (reader, writer): (OwnedReadHalf, OwnedWriteHalf) = socket.into_split();
    Self {
      reader,
      writer,
      addr,
      subscriptions: HashMap::new(),
    }
  }

  pub fn subscribe(&mut self, topic: &str, receiver: Receiver<String>) {
    self.subscriptions.insert(topic.to_owned(), receiver);
  }
}
