use {std::io, tokio::net::TcpListener};

#[tokio::main]
async fn main() -> io::Result<()> {
  let listener: TcpListener = TcpListener::bind("127.0.0.1:8080").await?;

  match listener.accept().await {
    Ok((_socket, addr)) => println!("new client connected at: {:?}", addr),
    Err(e) => println!("couldn't get client: {:?}", e),
  }

  Ok(())
}
