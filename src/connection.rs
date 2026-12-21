use {
  std::{collections::HashMap, net::SocketAddr},
  tokio::{net::TcpStream, sync::broadcast::Receiver},
};

pub struct Connection {
  pub socket: TcpStream,
  pub addr: SocketAddr,
  pub subscriptions: HashMap<String, Receiver<String>>,
}

impl Connection {
  pub fn new(socket: TcpStream, addr: SocketAddr) -> Self {
    Self {
      socket,
      addr,
      subscriptions: HashMap::new(),
    }
  }

  pub fn subscribe(&mut self, topic: &String, receiver: Receiver<String>) {
    self.subscriptions.insert(topic.to_string(), receiver);
  }
}
