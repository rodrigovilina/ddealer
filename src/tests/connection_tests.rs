mod connection_tests {
  use {
    crate::{
      connection::*, json_serializer::JsonSerializer, payload::Payload, response::Response,
      response_serializer::ResponseSerializer,
    },
    std::io::Error,
    time::OffsetDateTime,
    tokio::{
      io::{AsyncBufReadExt, BufReader},
      net::TcpListener,
      task::{JoinError, JoinHandle},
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

  async fn create_client_and_connection() -> (TcpStream, Connection) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client: TcpStream = TcpStream::connect(listener.local_addr().unwrap())
      .await
      .unwrap();
    let (socket, addr): (TcpStream, SocketAddr) = listener.accept().await.unwrap();

    (client, Connection::new(socket, addr))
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
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let result: Result<(), Error> = connection.try_write_to_client("test\n".into()).await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();

    reader.read_line(&mut response).await.unwrap();

    assert_eq!(response, "test\n");
    assert!(result.is_ok())
  }

  #[tokio::test]
  async fn test_failing_write_response() {
    let (_, connection): (TcpStream, Connection) = create_client_and_connection().await;

    let result: Result<(), Error> = connection
      .write_response(&Response::Pong, &FailingSerializer::new(true))
      .await;

    assert!(result.is_err());
  }

  #[tokio::test]
  async fn test_failing_write_response_false() {
    let (_, connection): (TcpStream, Connection) = create_client_and_connection().await;

    let result: Result<(), Error> = connection
      .write_response(&Response::Pong, &FailingSerializer::new(false))
      .await;

    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_ping() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let result: Result<(), Error> = connection.handle_ping().await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(response, "{\"response\":\"PONG\"}\n");
    assert!(result.is_ok())
  }

  #[tokio::test]
  async fn test_handle_topic() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let result: Result<(), Error> = connection
      .handle_topic(&broker, &Topic::new("test".into()).unwrap())
      .await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPIC_CREATED\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_topic_already_exists() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    broker
      .lock()
      .await
      .create_topic(&Topic::new("test".into()).unwrap());
    let result: Result<(), Error> = connection
      .handle_topic(&broker, &Topic::new("test".into()).unwrap())
      .await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPIC_ALREADY_EXISTS\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_topics() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    broker
      .lock()
      .await
      .create_topic(&Topic::new("test_b".into()).unwrap());
    broker
      .lock()
      .await
      .create_topic(&Topic::new("test_a".into()).unwrap());
    let result: Result<(), Error> = connection.handle_topics(&broker).await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPICS\",\"topics\":[\"test_a\",\"test_b\"]}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_delete_topic() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    broker.lock().await.create_topic(&topic);
    let result: Result<(), Error> = connection.handle_delete_topic(&broker, &topic).await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPIC_DELETED\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_delete_inexsistant_topic() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    let result: Result<(), Error> = connection.handle_delete_topic(&broker, &topic).await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPIC_NOT_FOUND\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_subscription_to_existing_topic() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    broker.lock().await.create_topic(&topic);

    let result: Result<(), Error> = connection.handle_subscribe(&broker, &topic).await;
    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"SUBSCRIBED\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_subscription_to_inexisting_topic() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();

    let result: Result<(), Error> = connection.handle_subscribe(&broker, &topic).await;
    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPIC_NOT_FOUND\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_subscription_to_already_subscribed_topic() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    broker.lock().await.create_topic(&topic);

    connection.handle_subscribe(&broker, &topic).await;
    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    let result: Result<(), Error> = connection.handle_subscribe(&broker, &topic).await;
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"ALREADY_SUBSCRIBED\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_subscriptions_no_subscriptions() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let result: Result<(), Error> = connection.handle_subscriptions().await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(response, "{\"response\":\"SUBSCRIPTIONS\",\"topics\":[]}\n");
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_subscriptions() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    broker
      .lock()
      .await
      .create_topic(&Topic::new("test_b".into()).unwrap());
    broker
      .lock()
      .await
      .create_topic(&Topic::new("test_a".into()).unwrap());
    connection
      .handle_subscribe(&broker, &Topic::new("test_b".into()).unwrap())
      .await;
    connection
      .handle_subscribe(&broker, &Topic::new("test_a".into()).unwrap())
      .await;
    let result: Result<(), Error> = connection.handle_subscriptions().await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"SUBSCRIPTIONS\",\"topics\":[\"test_a\",\"test_b\"]}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_unsubscribe() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    broker.lock().await.create_topic(&topic);

    connection.handle_subscribe(&broker, &topic).await;
    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    let result: Result<(), Error> = connection.handle_unsubscribe(&topic).await;

    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"UNSUBSCRIBED\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_unsubscribe_to_not_subscribed_topic() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    broker.lock().await.create_topic(&topic);

    let result: Result<(), Error> = connection.handle_unsubscribe(&topic).await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"NOT_SUBSCRIBED\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_publish_topic_not_found() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    let payload: Payload = Payload::new("test");
    let headers: HashMap<String, String> = HashMap::new();

    let result: Result<(), Error> = connection
      .handle_publish(&broker, &topic, payload, headers)
      .await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"TOPIC_NOT_FOUND\",\"topic\":\"test\"}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_publish_no_subscribers() {
    let (client, connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    let payload: Payload = Payload::new("test");
    let headers: HashMap<String, String> = HashMap::new();
    broker.lock().await.create_topic(&topic);

    let result: Result<(), Error> = connection
      .handle_publish(&broker, &topic, payload, headers)
      .await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"PUBLISHED\",\"id\":1,\"subscribers\":0}\n"
    );
    assert!(result.is_ok());
  }

  #[tokio::test]
  async fn test_handle_publish() {
    let (client, mut connection): (TcpStream, Connection) = create_client_and_connection().await;
    let broker: Arc<Mutex<Broker>> = Arc::new(Mutex::new(Broker::new()));
    let topic: Topic = Topic::new("test".into()).unwrap();
    let payload: Payload = Payload::new("test");
    let headers: HashMap<String, String> = HashMap::new();
    broker.lock().await.create_topic(&topic);

    connection.handle_subscribe(&broker, &topic).await;
    let result: Result<(), Error> = connection
      .handle_publish(&broker, &topic, payload, headers)
      .await;

    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();
    let mut response: String = String::new();
    reader.read_line(&mut response).await.unwrap();

    assert_eq!(
      response,
      "{\"response\":\"PUBLISHED\",\"id\":1,\"subscribers\":1}\n"
    );
    assert!(result.is_ok());
  }
}
