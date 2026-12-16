// #![warn(clippy::cargo)]
#![warn(clippy::complexity)]
#![warn(clippy::nursery)]
// #![warn(clippy::pedantic)]
#![warn(clippy::perf)]
#![warn(clippy::style)]
#![warn(clippy::suspicious)]

use {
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

    let buffer = [0u8; BUFFER_SIZE];

    read_messages(&mut socket, addr, buffer).await;

    println!("finished handling {addr:?}");
  });
}

async fn read_messages(socket: &mut TcpStream, addr: SocketAddr, mut buffer: [u8; BUFFER_SIZE]) {
  loop {
    match socket.read(&mut buffer).await {
      Ok(bytes) => match bytes {
        0 => {
          println!("client reached EOF: {addr:?}");
          break;
        },
        n => {
          println!("message recieved from {:?}: {:?}", addr, &buffer[..n]);

          match socket.write_all(&buffer[..n]).await {
            Ok(()) => {
              println!("sent message back to {:?}: {:?}", addr, &buffer[..n]);
            },
            Err(e) => {
              println!("an error occurred when trying to write back to {addr:?}: {e:?}");
            },
          }
        },
      },
      Err(e) => {
        println!("error when reading socket at {addr:?}: {e:?}");
        break;
      },
    }
  }
}
