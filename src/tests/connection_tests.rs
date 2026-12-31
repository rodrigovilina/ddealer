mod connection_tests {
  use {crate::connection::*, tokio::net::TcpListener};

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
}
