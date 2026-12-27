use {
  ddealer::{config::Config, server::Server},
  std::net::{IpAddr, SocketAddr},
  tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
  },
};

async fn connect_to_server() -> TcpStream {
  let ip: IpAddr = "127.0.0.1".parse().unwrap();
  let config: Config = Config::from(ip, 0);

  let server: Server = Server::new(config).await.unwrap();
  let addr: SocketAddr = server.local_addr().unwrap();

  tokio::spawn(async move {
    server.start().await;
  });

  TcpStream::connect(addr).await.unwrap()
}

#[tokio::test]
async fn server_accepts_connections() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"PING\n").await.unwrap();

  let mut buffer: [u8; 5] = [0; 5];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"PONG\n");
}

#[tokio::test]
async fn server_accepts_empty_message() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"\n").await.unwrap();

  let mut buffer: [u8; 6] = [0; 6];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"EMPTY\n");
}
