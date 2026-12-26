#![warn(clippy::cargo)]
#![warn(clippy::complexity)]
#![warn(clippy::nursery)]
#![warn(clippy::pedantic)]
#![warn(clippy::perf)]
#![warn(clippy::style)]
#![warn(clippy::suspicious)]
#![warn(clippy::expect_used)]
#![warn(clippy::panic)]
// #![warn(clippy::unwrap_used)]

mod broker;
mod connection;
mod logger;
mod message;

use {
  crate::{
    broker::Broker,
    connection::Connection,
    message::{Message, extract_messages},
  },
  std::{io::Error, ops::ControlFlow, process::exit, sync::Arc},
  tokio::{io::AsyncReadExt, net::TcpListener, sync::Mutex},
};

struct Server {
  listener: TcpListener,
  broker: Arc<Mutex<Broker>>,
}

impl Server {
  async fn new() -> Self {
    let listener: Result<TcpListener, Error> = TcpListener::bind("127.0.0.1:8080").await;

    match listener {
      Ok(listener) => {
        let broker: Arc<Mutex<Broker>> = Broker::new();

        Self { listener, broker }
      },
      Err(e) => {
        println!("Couldn't initialize TCP connection: {e}");
        exit(1);
      },
    }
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

#[tokio::main]
async fn main() -> () {
  tracing_subscriber::fmt::init();

  let server: Server = Server::new().await;

  loop {
    let () = &server.handle_connection().await;
  }
}

fn handle_succesful_connection(broker: &Arc<Mutex<Broker>>, mut connection: Connection) {
  logger::new_client_connected(connection.addr);

  let broker: Arc<Mutex<Broker>> = Arc::clone(broker);

  tokio::spawn(async move {
    logger::handling_connection(connection.addr);

    read_messages(&broker, &mut connection).await;

    logger::handling_connection_finished(connection.addr);
  });
}

fn handle_failed_connection(e: &Error) {
  logger::handle_failed_connection(e);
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
        logger::client_eof(connection.addr);
        ControlFlow::Break(())
      },
      n => {
        parse_messages(broker, connection, n).await;
        ControlFlow::Continue(())
      },
    },
    Err(e) => {
      logger::reading_error(connection.addr, &e);
      ControlFlow::Break(())
    },
  }
}

async fn parse_messages(broker: &Arc<Mutex<Broker>>, connection: &mut Connection, n: usize) {
  logger::message_received(connection.addr, &connection.buffer[..n]);

  connection
    .message_buffer
    .extend_from_slice(&connection.buffer[..n]);
  let messages: Vec<Message> = extract_messages(&mut connection.message_buffer);

  logger::parsed_messages(&messages, &connection.message_buffer);

  for message in messages {
    connection.respond_to_message(broker, &message).await;
  }
}
