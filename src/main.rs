// #![warn(clippy::cargo)]
#![warn(clippy::complexity)]
#![warn(clippy::nursery)]
// #![warn(clippy::pedantic)]
#![warn(clippy::perf)]
#![warn(clippy::style)]
#![warn(clippy::suspicious)]

mod protocol;

use {
  crate::protocol::{Message, extract_messages},
  std::{io, net::SocketAddr},
  tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
  },
};

const BUFFER_SIZE: usize = 1024;

#[tokio::main]
async fn main() -> io::Result<()> {
  let listener: TcpListener = TcpListener::bind("127.0.0.1:8080").await?;

  loop {
    match listener.accept().await {
      Ok((socket, addr)) => handle_connection(socket, addr),
      Err(e) => println!("couldn't get client: {e:?}"),
    }
  }
}

fn handle_connection(mut socket: TcpStream, addr: SocketAddr) {
  println!("new client connected at: {addr:?}");

  tokio::spawn(async move {
    println!("handling {addr:?} connection from an async task");

    read_messages(&mut socket, addr).await;

    println!("finished handling {addr:?}");
  });
}

async fn read_messages(socket: &mut TcpStream, addr: SocketAddr) {
  let mut buffer: [u8; 1024] = [0u8; BUFFER_SIZE];
  let mut message_buffer: Vec<u8> = Vec::new();

  loop {
    match socket.read(&mut buffer).await {
      Ok(bytes) => match bytes {
        0 => {
          println!("client reached EOF: {addr:?}");
          break;
        },
        n => parse_messages(socket, addr, buffer, &mut message_buffer, n).await,
      },
      Err(e) => {
        println!("error when reading socket at {addr:?}: {e:?}");
        break;
      },
    }
  }
}

async fn parse_messages(
  socket: &mut TcpStream,
  addr: SocketAddr,
  buffer: [u8; 1024],
  message_buffer: &mut Vec<u8>,
  n: usize,
) {
  println!("message recieved from {:?}: {:?}", addr, &buffer[..n]);

  message_buffer.extend_from_slice(&buffer[..n]);
  let messages: Vec<Message> = extract_messages(message_buffer);

  println!("message buffer: {:?}", *message_buffer);
  println!("messages: {:?}", messages);

  for message in messages {
    respond_to_message(socket, addr, &message).await;
  }
}

async fn respond_to_message(socket: &mut TcpStream, addr: SocketAddr, message: &Message) {
  match socket.write_all(message.response().as_bytes()).await {
    Ok(()) => {
      println!("sent message back to {:?}: {:?}", addr, message.response());
    },
    Err(e) => {
      println!("an error occurred when trying to write back to {addr:?}: {e:?}");
    },
  }
}
