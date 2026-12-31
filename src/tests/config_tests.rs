mod config_tests {
  use {
    crate::config::*,
    std::{
      net::Ipv4Addr,
      sync::{Mutex, MutexGuard},
    },
  };

  static ENV_MUTEX: Mutex<()> = Mutex::new(());

  #[test]
  fn test_default_ip_and_port() {
    let _lock: MutexGuard<'_, ()> = ENV_MUTEX.lock().unwrap();
    let config: Config = Config::new().unwrap();

    assert_eq!(config.ip, IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert_eq!(config.port, 8080);
  }

  #[test]
  fn test_ip() {
    let _lock: MutexGuard<'_, ()> = ENV_MUTEX.lock().unwrap();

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
    let _lock: MutexGuard<'_, ()> = ENV_MUTEX.lock().unwrap();

    unsafe {
      std::env::set_var("BROKER_PORT", "8081");
    }

    let config: Config = Config::new().unwrap();

    assert_eq!(config.ip, IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert_eq!(config.port, 8081);

    unsafe {
      std::env::remove_var("BROKER_PORT");
    }
  }

  #[test]
  fn test_ip_error() {
    let _lock: MutexGuard<'_, ()> = ENV_MUTEX.lock().unwrap();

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
    let _lock: MutexGuard<'_, ()> = ENV_MUTEX.lock().unwrap();

    unsafe {
      std::env::set_var("BROKER_PORT", "asdf");
    }

    assert!(matches!(Config::new(), Err(ConfigError::PortParseError(_))));

    unsafe {
      std::env::remove_var("BROKER_PORT");
    }
  }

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
