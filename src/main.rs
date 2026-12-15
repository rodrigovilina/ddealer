use {
  std::{io, time::Duration},
  tokio::{net::TcpListener, time::sleep},
};

#[tokio::main]
async fn main() -> io::Result<()> {
  let listener: TcpListener = TcpListener::bind("127.0.0.1:8080").await?;

  loop {
    match listener.accept().await {
      Ok((socket, addr)) => {
        println!("new client connected at: {:?}", addr);
        tokio::spawn(async move {
          println!("handling {:?} connection from an async task", addr);
          sleep(Duration::from_secs(10)).await;
          println!("finished handling {:?}", addr);

          drop(socket);
        });
      },
      Err(e) => println!("couldn't get client: {:?}", e),
    }
  }
}
