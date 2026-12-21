// #![warn(clippy::cargo)]
#![warn(clippy::complexity)]
#![warn(clippy::nursery)]
// #![warn(clippy::pedantic)]
#![warn(clippy::perf)]
#![warn(clippy::style)]
#![warn(clippy::suspicious)]

mod broker;
mod logger;
mod protocol;

use {
  crate::{
    broker::Broker,
    protocol::{Message, extract_messages},
  },
  std::{
    collections::HashMap,
    io::{self, Error},
    net::SocketAddr,
    ops::ControlFlow,
    sync::Arc,
  },
  tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{
      Mutex,
      broadcast::{Receiver, Sender},
    },
  },
};

const BUFFER_SIZE: usize = 1024;

#[tokio::main]
async fn main() -> io::Result<()> {
  let listener: TcpListener = TcpListener::bind("127.0.0.1:8080").await?;
  let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker {
    topics: HashMap::new(),
  }));

  loop {
    handle_connection(&broker, &listener).await;
  }
}

struct Connection {
  socket: TcpStream,
  addr: SocketAddr,
  subscriptions: HashMap<String, Receiver<String>>,
}

impl Connection {
  fn new(socket: TcpStream, addr: SocketAddr) -> Self {
    Self {
      socket,
      addr,
      subscriptions: HashMap::new(),
    }
  }

  fn subscribe(&mut self, topic: &String, receiver: Receiver<String>) {
    self.subscriptions.insert(topic.to_string(), receiver);
  }
}

async fn handle_connection(broker: &Arc<Mutex<Broker>>, listener: &TcpListener) {
  match listener.accept().await {
    Ok((socket, addr)) => {
      let connection: Connection = Connection::new(socket, addr);
      handle_succesful_connection(broker, connection)
    },
    Err(e) => handle_failed_connection(e),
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

fn handle_failed_connection(e: Error) {
  logger::handle_failed_connection(e);
}

async fn read_messages(broker: &Arc<Mutex<Broker>>, connection: &mut Connection) {
  let mut buffer: [u8; 1024] = [0u8; BUFFER_SIZE];
  let mut message_buffer: Vec<u8> = Vec::new();

  loop {
    match read_message(broker, connection, &mut buffer, &mut message_buffer).await {
      ControlFlow::Break(_) => break,
      ControlFlow::Continue(_) => {},
    }
  }
}

async fn read_message(
  broker: &Arc<Mutex<Broker>>,
  connection: &mut Connection,
  buffer: &mut [u8; BUFFER_SIZE],
  message_buffer: &mut Vec<u8>,
) -> ControlFlow<()> {
  match connection.socket.read(buffer).await {
    Ok(bytes) => match bytes {
      0 => {
        logger::client_eof(connection.addr);
        ControlFlow::Break(())
      },
      n => {
        parse_messages(broker, connection, *buffer, message_buffer, n).await;
        ControlFlow::Continue(())
      },
    },
    Err(e) => {
      logger::reading_error(connection.addr, e);
      ControlFlow::Break(())
    },
  }
}

async fn parse_messages(
  broker: &Arc<Mutex<Broker>>,
  connection: &mut Connection,
  buffer: [u8; 1024],
  message_buffer: &mut Vec<u8>,
  n: usize,
) {
  logger::message_received(connection.addr, &buffer[..n]);

  message_buffer.extend_from_slice(&buffer[..n]);
  let messages: Vec<Message> = extract_messages(message_buffer);

  logger::parsed_messages(&messages, message_buffer);

  for message in messages {
    respond_to_message(broker, connection, &message).await;
  }
}

async fn respond_to_message(
  broker: &Arc<Mutex<Broker>>,
  connection: &mut Connection,
  message: &Message,
) {
  match message {
    Message::Empty => respond_to_empty_message(connection).await,
    Message::Ping => respond_to_ping_message(connection).await,
    Message::Topic(name) => respond_to_topic_message(broker, connection, name).await,
    Message::Publish { topic, message: m } => {
      respond_to_publish_message(broker, connection, topic, m).await
    },
    Message::Subscribe(topic) => respond_to_subscribe_message(broker, connection, topic).await,
    Message::Unknown(response) => respond_to_unknown_message(connection, response).await,
  };
}

async fn respond_to_empty_message(connection: &mut Connection) {
  respond_to_client(connection, "EMPTY\n".to_owned()).await
}

async fn respond_to_ping_message(connection: &mut Connection) {
  respond_to_client(connection, "PONG\n".to_owned()).await
}

async fn respond_to_unknown_message(connection: &mut Connection, response: &String) {
  respond_to_client(connection, format!("UNKOWN: {:?}\n", response).to_owned()).await
}

async fn respond_to_topic_message(
  broker: &Arc<Mutex<Broker>>,
  connection: &mut Connection,
  name: &String,
) {
  broker.lock().await.create_topic(name.clone());

  logger::list_topics(broker.lock().await.topics.keys());

  respond_to_client(connection, "CREATED\n".to_owned()).await
}

async fn respond_to_publish_message(
  broker: &Arc<Mutex<Broker>>,
  connection: &mut Connection,
  topic: &String,
  message: &String,
) {
  broker
    .lock()
    .await
    .publish(topic.to_string(), message.to_string());

  respond_to_client(connection, "OK\n".to_owned()).await
}

async fn respond_to_subscribe_message(
  broker: &Arc<Mutex<Broker>>,
  connection: &mut Connection,
  topic: &String,
) {
  let receiver = broker.lock().await.subscribe(topic);

  connection.subscribe(topic, receiver);

  respond_to_client(connection, "SUBSCRIBED\n".to_owned()).await
}

async fn respond_to_client(connection: &mut Connection, response: String) {
  match connection.socket.write_all(response.as_bytes()).await {
    Ok(()) => logger::message_response(connection.addr, response),
    Err(e) => logger::message_response_error(connection.addr, e),
  }
}
