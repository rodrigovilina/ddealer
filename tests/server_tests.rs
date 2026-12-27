use {
  ddealer::{config::Config, server::Server},
  std::net::{IpAddr, SocketAddr},
  tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
  },
};

async fn connect_to_server() -> TcpStream {
  let _ = tracing_subscriber::fmt::try_init();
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

#[tokio::test]
async fn server_creates_topic() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"TOPIC test\n").await.unwrap();

  let mut buffer: [u8; 8] = [0; 8];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"CREATED\n");
}

#[tokio::test]
async fn server_creates_topic_malformed() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"TOPIC\n").await.unwrap();

  let mut buffer: [u8; 14] = [0; 14];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"MISSING TOPIC\n");

  client.write_all(b"TOPIC \n").await.unwrap();

  let mut buffer: [u8; 14] = [0; 14];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"MISSING TOPIC\n");
}

#[tokio::test]
async fn server_handles_duplicate_topic() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"TOPIC test\n").await.unwrap();

  let mut buffer: [u8; 8] = [0; 8];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"CREATED\n");

  client.write_all(b"TOPIC test\n").await.unwrap();

  let mut buffer: [u8; 16] = [0; 16];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"ALREADY CREATED\n");
}

#[tokio::test]
async fn server_publish_to_inexistant_topic() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"PUBLISH test test\n").await.unwrap();

  let mut buffer: [u8; 16] = [0; 16];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"TOPIC NOT FOUND\n");
}

#[tokio::test]
async fn server_publish_to_no_subscribers() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"TOPIC test\n").await.unwrap();

  let mut buffer: [u8; 8] = [0; 8];
  client.read_exact(&mut buffer).await.unwrap();

  client.write_all(b"PUBLISH test test\n").await.unwrap();

  let mut buffer: [u8; 7] = [0; 7];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"OK (0)\n");
}

#[tokio::test]
async fn server_publish_to_single_subscribers() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"TOPIC test\n").await.unwrap();

  let mut buffer: [u8; 8] = [0; 8];
  client.read_exact(&mut buffer).await.unwrap();

  client.write_all(b"SUBSCRIBE test\n").await.unwrap();

  let mut buffer: [u8; 11] = [0; 11];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"SUBSCRIBED\n");

  client.write_all(b"PUBLISH test test\n").await.unwrap();

  let mut buffer: [u8; 7] = [0; 7];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"OK (1)\n");
}

#[tokio::test]
async fn server_subscribe_to_inexistant_topic() {
  let mut client: TcpStream = connect_to_server().await;

  client.write_all(b"SUBSCRIBE test\n").await.unwrap();

  let mut buffer: [u8; 16] = [0; 16];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"TOPIC NOT FOUND\n");
}

#[tokio::test]
async fn server_subscribe_twice() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"TOPIC test\n").await.unwrap();

  let mut buffer: [u8; 8] = [0; 8];
  client.read_exact(&mut buffer).await.unwrap();

  client.write_all(b"SUBSCRIBE test\n").await.unwrap();

  let mut buffer: [u8; 11] = [0; 11];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"SUBSCRIBED\n");

  client.write_all(b"SUBSCRIBE test\n").await.unwrap();

  let mut buffer: [u8; 19] = [0; 19];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"ALREADY SUBSCRIBED\n");
}

// #[tokio::test]
// async fn server_respond_to_unknown_command() {
//   let mut client: TcpStream = connect_to_server().await;
//   client.write_all(b"ASDF\n").await.unwrap();

//   let mut buffer: [u8; 16] = [0; 16];
//   client.read_exact(&mut buffer).await.unwrap();

//   assert_eq!(&buffer, b"UNKNOWN: \"ASDF\"\n");
// }

#[tokio::test]
async fn server_handles_incomplete_messages() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"PI").await.unwrap();
  client.write_all(b"NG\n").await.unwrap();

  let mut buffer: [u8; 5] = [0; 5];
  client.read_exact(&mut buffer).await.unwrap();

  assert_eq!(&buffer, b"PONG\n");
}
