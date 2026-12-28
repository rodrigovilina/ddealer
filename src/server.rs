use {
  crate::{
    broker::Broker,
    config::Config,
    connection::Connection,
    message::{Message, ParseError, extract::extract_messages},
  },
  std::{io::Error, net::SocketAddr, ops::ControlFlow, sync::Arc},
  tokio::{io::AsyncReadExt, net::TcpListener, sync::Mutex},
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
        handle_succesful_connection(&self.broker, connection);
      },
      Err(e) => handle_failed_connection(&e),
    }
  }
}

fn handle_succesful_connection(broker: &Arc<Mutex<Broker>>, mut connection: Connection) {
  tracing::info!(addr = %connection.addr, "New client connected");

  let broker: Arc<Mutex<Broker>> = Arc::clone(broker);

  tokio::spawn(async move {
    read_messages(&broker, &mut connection).await;
  });
}

fn handle_failed_connection(e: &Error) {
  tracing::error!(error = %e, "Failed to accept client connection");
}

async fn read_messages(broker: &Arc<Mutex<Broker>>, connection: &mut Connection) {
  loop {
    match read_message(broker, connection).await {
      ControlFlow::Break(()) => break,
      ControlFlow::Continue(()) => {},
    }
  }

  connection.subscription_tasks.shutdown().await;
}

async fn read_message(broker: &Arc<Mutex<Broker>>, connection: &mut Connection) -> ControlFlow<()> {
  match connection.reader.read(&mut connection.buffer).await {
    Ok(bytes) => match bytes {
      0 => {
        tracing::info!(addr = %connection.addr, "Client disconnected");
        ControlFlow::Break(())
      },
      n => {
        let messages: Vec<Result<Message, ParseError>> = parse_messages(connection, n);

        for message in messages {
          match message {
            Ok(message) => connection.respond_to_message(broker, &message).await,
            Err(parse_error) => match connection.respond_to_parse_error(&parse_error).await {
              Ok(()) => {},
              Err(_) => return ControlFlow::Break(()),
            },
          }
        }
        ControlFlow::Continue(())
      },
    },
    Err(e) => {
      tracing::error!(addr = %connection.addr, error = %e, "Failed to read from client");
      ControlFlow::Break(())
    },
  }
}

fn parse_messages(connection: &mut Connection, n: usize) -> Vec<Result<Message, ParseError>> {
  connection
    .message_buffer
    .extend_from_slice(&connection.buffer[..n]);
  extract_messages(&mut connection.message_buffer)
}
