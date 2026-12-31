use std::net::{IpAddr, SocketAddr};

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
  ip: IpAddr,
  port: u16,
}

impl Config {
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
