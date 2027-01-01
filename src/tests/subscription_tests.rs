mod subscription_tests {
  use {
    crate::{
      connection::*, json_serializer::JsonSerializer, payload::Payload, response::Response,
      response_serializer::ResponseSerializer, subscription::*,
    },
    std::{collections::HashMap, io::Error, net::SocketAddr},
    time::OffsetDateTime,
    tokio::{
      io::{AsyncBufReadExt, BufReader},
      net::{TcpListener, TcpStream},
      sync::broadcast::{self, Sender},
      task::{JoinError, JoinHandle},
    },
  };
  #[tokio::test]
  async fn test_subscription_run() {
    let (sender, receiver): (Sender<PublishedMessage>, Receiver<PublishedMessage>) =
      broadcast::channel(16);

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let (reader, writer) = socket.into_split();
    let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::new(Mutex::new(writer));
    let topic: Topic = Topic::new("test".into()).unwrap();
    let subscription: Subscription = Subscription::new(topic, receiver, writer);
    let task: JoinHandle<()> = tokio::spawn(subscription.run());
    let message: PublishedMessage = PublishedMessage {
      id: 1,
      timestamp: OffsetDateTime::now_utc(),
      payload: Payload::new("test"),
      headers: HashMap::new(),
    };
    sender.send(message.clone()).unwrap();

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();

    reader.read_line(&mut response).await.unwrap();
    let expected: String = format!("{}\n", serde_json::to_string(&message).unwrap());

    assert_eq!(response, expected);
    task.abort();
  }

  #[tokio::test]
  async fn test_read_subscription_recv_closed_error() {
    let (sender, receiver): (Sender<PublishedMessage>, Receiver<PublishedMessage>) =
      broadcast::channel(16);

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let (reader, writer) = socket.into_split();
    let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::new(Mutex::new(writer));
    let topic: Topic = Topic::new("test".into()).unwrap();
    let subscription: Subscription = Subscription::new(topic, receiver, writer);
    let task: JoinHandle<()> = tokio::spawn(subscription.run());
    drop(sender);
    let result: Result<(), JoinError> = task.await;

    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_read_subscription_recv_lagged_error() {
    let (sender, receiver): (Sender<PublishedMessage>, Receiver<PublishedMessage>) =
      broadcast::channel(2);

    let message1: PublishedMessage = PublishedMessage {
      id: 1,
      timestamp: OffsetDateTime::now_utc(),
      payload: Payload::new("first"),
      headers: HashMap::new(),
    };

    let message2: PublishedMessage = PublishedMessage {
      id: 2,
      timestamp: OffsetDateTime::now_utc(),
      payload: Payload::new("second"),
      headers: HashMap::new(),
    };

    let message3: PublishedMessage = PublishedMessage {
      id: 3,
      timestamp: OffsetDateTime::now_utc(),
      payload: Payload::new("third"),
      headers: HashMap::new(),
    };

    sender.send(message1).unwrap();
    sender.send(message2.clone()).unwrap();
    sender.send(message3.clone()).unwrap();

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();
    let (reader, writer) = socket.into_split();
    let writer: Arc<Mutex<OwnedWriteHalf>> = Arc::new(Mutex::new(writer));
    let topic: Topic = Topic::new("test".into()).unwrap();

    let subscription: Subscription = Subscription::new(topic, receiver, writer);
    let task: JoinHandle<()> = tokio::spawn(subscription.run());

    let mut reader: BufReader<TcpStream> = BufReader::new(client);

    let mut response1: String = String::new();
    reader.read_line(&mut response1).await.unwrap();

    let mut response2: String = String::new();
    reader.read_line(&mut response2).await.unwrap();

    let expected1: String = format!("{}\n", serde_json::to_string(&message2).unwrap());
    let expected2: String = format!("{}\n", serde_json::to_string(&message3).unwrap());

    assert_eq!(response1, expected1);
    assert_eq!(response2, expected2);

    task.abort();
  }
}
