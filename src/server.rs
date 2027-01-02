use {
  crate::broker::Broker,
  std::sync::Arc,
  tokio::{net::TcpListener, sync::Mutex},
};

pub struct Server {
  listener: TcpListener,
  broker: Arc<Mutex<Broker>>,
}
