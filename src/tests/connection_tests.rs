mod connection_tests {
  use {
    crate::{
      connection::*, json_serializer::JsonSerializer, response::Response,
      response_serializer::ResponseSerializer,
    },
    std::io::Error,
    tokio::{
      io::{AsyncBufReadExt, BufReader},
      net::TcpListener,
    },
  };

  pub struct FailingSerializer {
    should_fail: bool,
  }

  impl FailingSerializer {
    pub fn new(should_fail: bool) -> Self {
      Self { should_fail }
    }
  }

  impl ResponseSerializer for FailingSerializer {
    fn serialize(&self, response: &Response) -> Result<String, Error> {
      if self.should_fail {
        Err(Error::other("Serialization failed"))
      } else {
        JsonSerializer.serialize(response)
      }
    }
  }

  #[tokio::test]
  async fn test_new() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();

    let connection: Connection = Connection::new(socket, addr);

    assert_eq!(connection.addr, addr);
    assert_eq!(connection.buffer, [0; BUFFER_SIZE]);
    assert!(connection.message_buffer.is_empty());
    assert!(connection.subscriptions.is_empty());
    assert!(connection.subscription_tasks.is_empty());
  }

  #[tokio::test]
  async fn test_try_write_to_client() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let connection: Connection = Connection::new(socket, addr);
    let result: Result<(), Error> = connection.try_write_to_client("test\n".into()).await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();

    reader.read_line(&mut response).await.unwrap();

    assert_eq!(response, "test\n");
    assert!(result.is_ok())
  }

  #[tokio::test]
  async fn test_failing_write_response() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let connection: Connection = Connection::new(socket, addr);

    let result: Result<(), Error> = connection
      .write_response(&Response::Pong, &FailingSerializer::new(true))
      .await;

    assert!(result.is_err());
  }

  #[tokio::test]
  async fn test_failing_write_response_false() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let connection: Connection = Connection::new(socket, addr);

    let result: Result<(), Error> = connection
      .write_response(&Response::Pong, &FailingSerializer::new(false))
      .await;

    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_ping() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let connection: Connection = Connection::new(socket, addr);
    let result: Result<(), Error> = connection.handle_ping().await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();

    reader.read_line(&mut response).await.unwrap();

    assert_eq!(response, "\"PONG\"\n");
    assert!(result.is_ok())
  }
}
