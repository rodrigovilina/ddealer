use {
  bytes::Bytes,
  ddealer::{
    config::Config,
    message::{Command, Message},
    payload::Payload,
    server::Server,
    topic::Topic,
  },
  std::net::{IpAddr, SocketAddr},
  tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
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

async fn get_response(client: &mut TcpStream, message: &Message) -> String {
  let message: Vec<u8> = format!("{}\n", serde_json::to_string(message).unwrap()).into_bytes();
  client.write_all(&message).await.unwrap();
  let mut reader: BufReader<&mut TcpStream> = BufReader::new(client);

  let mut response: String = String::new();
  reader.read_line(&mut response).await.unwrap();

  response
}

#[tokio::test]
async fn server_accepts_connections() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Ping,
  };
  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "PONG\n");
}

#[tokio::test]
async fn server_creates_topic() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Topic {
      name: Topic::new("test".into()).unwrap(),
    },
  };
  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "CREATED\n");
}

#[tokio::test]
async fn server_handles_duplicate_topic() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Topic {
      name: Topic::new("test".into()).unwrap(),
    },
  };
  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "CREATED\n");

  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "ALREADY CREATED\n");
}

#[tokio::test]
async fn server_publish_to_inexistant_topic() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Publish {
      topic: Topic::new("test".into()).unwrap(),
      message: Payload::new("test"),
    },
  };
  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "TOPIC NOT FOUND\n");
}

#[tokio::test]
async fn server_publish_to_no_subscribers() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Topic {
      name: Topic::new("test".into()).unwrap(),
    },
  };
  let _: String = get_response(&mut client, &message).await;

  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Publish {
      topic: Topic::new("test".into()).unwrap(),
      message: Payload::new("test"),
    },
  };

  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "OK (0)\n");
}

#[tokio::test]
async fn server_publish_arbitrary_data() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Topic {
      name: Topic::new("test".into()).unwrap(),
    },
  };
  let _: String = get_response(&mut client, &message).await;

  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Publish {
      topic: Topic::new("test".into()).unwrap(),
      message: Payload::new(Bytes::from_static(&[0, 159, 255, 0, 42])),
    },
  };

  let response: String = get_response(&mut client, &message).await;

  assert_eq!(&response, "OK (0)\n");
}

#[tokio::test]
async fn server_publish_to_single_subscribers() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Topic {
      name: Topic::new("test".into()).unwrap(),
    },
  };
  let _: String = get_response(&mut client, &message).await;

  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Subscribe {
      topic: Topic::new("test".into()).unwrap(),
    },
  };
  let response: String = get_response(&mut client, &message).await;
  assert_eq!(&response, "SUBSCRIBED\n");

  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Publish {
      topic: Topic::new("test".into()).unwrap(),
      message: Payload::new("test"),
    },
  };
  let response: String = get_response(&mut client, &message).await;
  assert_eq!(&response, "OK (1)\n");
}

#[tokio::test]
async fn server_subscribe_to_inexistant_topic() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Subscribe {
      topic: Topic::new("test".into()).unwrap(),
    },
  };
  let response: String = get_response(&mut client, &message).await;
  assert_eq!(&response, "TOPIC NOT FOUND\n");
}

#[tokio::test]
async fn server_subscribe_twice() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Topic {
      name: Topic::new("test".into()).unwrap(),
    },
  };
  let _: String = get_response(&mut client, &message).await;

  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Subscribe {
      topic: Topic::new("test".into()).unwrap(),
    },
  };
  let response: String = get_response(&mut client, &message).await;
  assert_eq!(&response, "SUBSCRIBED\n");

  let response: String = get_response(&mut client, &message).await;
  assert_eq!(&response, "ALREADY SUBSCRIBED\n");
}

#[tokio::test]
async fn server_respond_to_unknown_command() {
  let mut client: TcpStream = connect_to_server().await;
  client.write_all(b"ASDF\n").await.unwrap();
  let mut reader: BufReader<&mut TcpStream> = BufReader::new(&mut client);
  let mut response: String = String::new();
  reader.read_line(&mut response).await.unwrap();

  assert_eq!(&response, "There was an error when parsing the message\n");
}

#[tokio::test]
async fn server_handles_incomplete_messages() {
  let mut client: TcpStream = connect_to_server().await;
  let message: Message = Message {
    id: None,
    timestamp: None,
    command: Command::Ping,
  };

  let serialized: String = serde_json::to_string(&message).unwrap();
  let (first_part, second_part): (&str, &str) = serialized.split_at(2);

  client.write_all(first_part.as_bytes()).await.unwrap();
  client
    .write_all(format!("{second_part}\n").as_bytes())
    .await
    .unwrap();

  let mut reader: BufReader<&mut TcpStream> = BufReader::new(&mut client);
  let mut response: String = String::new();
  reader.read_line(&mut response).await.unwrap();

  assert_eq!(&response, "PONG\n");
}
