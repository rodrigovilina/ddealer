use std::{net::AddrParseError, num::ParseIntError};

#[derive(Debug)]
pub enum ConfigError {
  AddrParseError(AddrParseError),
  PortParseError(ParseIntError),
}
