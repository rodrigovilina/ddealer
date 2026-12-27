use std::{
  env,
  net::{AddrParseError, IpAddr, SocketAddr},
  num::ParseIntError,
};

pub struct Config {
  ip: IpAddr,
  port: u16,
}

#[derive(Debug)]
pub enum ConfigError {
  AddrParseError(AddrParseError),
  PortParseError(ParseIntError),
}

impl Config {
  pub fn new() -> Result<Self, ConfigError> {
    let ip: IpAddr = env::var("BROKER_HOST")
      .unwrap_or_else(|_| "127.0.0.1".to_owned())
      .parse()
      .map_err(ConfigError::AddrParseError)?;
    let port: u16 = env::var("BROKER_PORT")
      .unwrap_or_else(|_| "8080".to_owned())
      .parse()
      .map_err(ConfigError::PortParseError)?;

    Ok(Self { ip, port })
  }

  #[must_use]
  pub const fn from(ip: IpAddr, port: u16) -> Self {
    Self { ip, port }
  }

  #[must_use]
  pub const fn socket_addr(&self) -> SocketAddr {
    SocketAddr::new(self.ip, self.port)
  }
}

#[cfg(test)]
#[path = "./tests/config_tests.rs"]
mod config_tests;
