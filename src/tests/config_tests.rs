mod config_tests {
  use {crate::config::*, std::net::Ipv4Addr};

  static ENV_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

  #[test]
  fn test_default_ip_and_port() {
    let _lock = ENV_MUTEX.lock().unwrap();
    let config: Config = Config::new().unwrap();

    assert_eq!(config.ip, IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
    assert_eq!(config.port, 8080);
  }

  #[test]
  fn test_ip() {
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
      std::env::set_var("BROKER_HOST", "127.0.0.2");
    }

    let config: Config = Config::new().unwrap();

    assert_eq!(config.ip, IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2)));
    assert_eq!(config.port, 8080);

    unsafe {
      std::env::remove_var("BROKER_HOST");
    }
  }

  #[test]
  fn test_port() {
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
      std::env::set_var("BROKER_PORT", "8081");
    }

    let config: Config = Config::new().unwrap();

    assert_eq!(config.ip, IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
    assert_eq!(config.port, 8081);

    unsafe {
      std::env::remove_var("BROKER_PORT");
    }
  }

  #[test]
  fn test_ip_error() {
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
      std::env::set_var("BROKER_HOST", "asdf");
    }

    assert!(matches!(Config::new(), Err(ConfigError::AddrParseError(_))));

    unsafe {
      std::env::remove_var("BROKER_HOST");
    }
  }

  #[test]
  fn test_port_error() {
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
      std::env::set_var("BROKER_PORT", "asdf");
    }

    assert!(matches!(Config::new(), Err(ConfigError::PortParseError(_))));

    unsafe {
      std::env::remove_var("BROKER_PORT");
    }
  }

  #[test]
  fn test_socket_addr() {
    let _lock = ENV_MUTEX.lock().unwrap();

    let config: Config = Config::new().unwrap();

    assert_eq!(
      config.socket_addr(),
      SocketAddr::new(config.ip, config.port)
    )
  }
}
