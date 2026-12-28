use {
  crate::{broker::Broker, config::Config, connection::Connection},
  std::{io::Error, net::SocketAddr, sync::Arc},
  tokio::{net::TcpListener, sync::Mutex},
};

mod connection;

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

  pub async fn start(self) {
    loop {
      let () = self.handle_connection().await;
    }
  }

  pub fn local_addr(&self) -> Result<SocketAddr, Error> {
    self.listener.local_addr()
  }

  async fn handle_connection(&self) {
    match self.listener.accept().await {
      Ok((socket, addr)) => {
        let connection: Connection = Connection::new(socket, addr);
        connection::handle_succesful_connection(&self.broker, connection);
      },
      Err(e) => handle_failed_connection(&e),
    }
  }
}

fn handle_failed_connection(e: &Error) {
  tracing::error!(error = %e, "Failed to accept client connection");
}
