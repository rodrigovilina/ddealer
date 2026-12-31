use std::net::IpAddr;

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
  ip: IpAddr,
  port: u16,
}

impl Config {
  pub const fn from(ip: IpAddr, port: u16) -> Self {
    Self { ip, port }
  }
}

#[cfg(test)]
#[path = "./tests/config_tests.rs"]
mod config_tests;
