mod server_tests {
  use {
    crate::server::*,
    std::net::{IpAddr, Ipv4Addr},
  };

  #[tokio::test]
  async fn test_new() {
    let config: Config = Config::from(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
    let server: Result<Server, Error> = Server::new(config).await;

    assert!(server.is_ok())
  }

  #[tokio::test]
  async fn test_new_error() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: std::net::SocketAddr = listener.local_addr().unwrap();

    let config: Config = Config::from(addr.ip(), addr.port());
    let server: Result<Server, Error> = Server::new(config).await;

    assert!(server.is_err());
  }
}
