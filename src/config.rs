use {
  crate::config_error::ConfigError,
  std::{
    env,
    net::{IpAddr, SocketAddr},
  },
};

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: &str = "8080";

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
  ip: IpAddr,
  port: u16,
}

impl Config {
  pub fn new() -> Result<Self, ConfigError> {
    let ip: IpAddr = env::var("BROKER_HOST")
      .unwrap_or_else(|_| DEFAULT_HOST.to_string())
      .parse()
      .map_err(ConfigError::AddrParseError)?;
    let port: u16 = env::var("BROKER_PORT")
      .unwrap_or_else(|_| DEFAULT_PORT.to_string())
      .parse()
      .map_err(ConfigError::PortParseError)?;

    Ok(Self { ip, port })
  }

  pub const fn from(ip: IpAddr, port: u16) -> Self {
    Self { ip, port }
  }

  pub const fn socket_addr(&self) -> SocketAddr {
    SocketAddr::new(self.ip, self.port)
  }
}

#[cfg(test)]
#[path = "./tests/config_tests.rs"]
mod config_tests;
