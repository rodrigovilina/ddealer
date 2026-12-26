#![warn(clippy::cargo)]
#![warn(clippy::complexity)]
#![warn(clippy::nursery)]
#![warn(clippy::pedantic)]
#![warn(clippy::perf)]
#![warn(clippy::style)]
#![warn(clippy::suspicious)]
#![warn(clippy::expect_used)]
#![warn(clippy::panic)]
// #![warn(clippy::unwrap_used)]

mod broker;
mod connection;
mod message;
mod server;

use crate::server::Server;

#[tokio::main]
async fn main() -> () {
  tracing_subscriber::fmt::init();

  let server: Server = Server::new().await;
  server.start().await;
}
