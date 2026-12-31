mod config_tests {
  use {crate::config::*, std::net::Ipv4Addr};

  #[test]
  fn test_from() {
    let config: Config = Config::from(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);

    assert_eq!(
      config,
      Config {
        ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port: 8080
      }
    )
  }

  #[test]
  fn test_socket_addr() {
    let config: Config = Config::from(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);
    let socket: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);

    assert_eq!(config.socket_addr(), socket)
  }
}
