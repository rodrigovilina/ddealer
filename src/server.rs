use {
  crate::{broker::Broker, config::Config},
  std::{io::Error, sync::Arc},
  tokio::{net::TcpListener, sync::Mutex},
};

pub struct Server {
  listener: TcpListener,
  broker: Arc<Mutex<Broker>>,
}

impl Server {
  pub async fn new(config: Config) -> Result<Self, Error> {
    let listener: TcpListener = TcpListener::bind(config.socket_addr()).await?;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));

    Ok(Self { listener, broker })
  }
}

#[cfg(test)]
#[path = "./tests/server_tests.rs"]
mod server_tests;
