use ddealer::{
  config::{Config, ConfigError},
  server::Server,
};

#[tokio::main]
async fn main() -> () {
  tracing_subscriber::fmt::init();

  let config: Result<Config, ConfigError> = Config::new();

  match config {
    Ok(config) => {
      let server: Server = Server::new(config).await;
      server.start().await;
    },
    Err(ConfigError::AddrParseError(e)) => {
      tracing::error!(error = %e, "Failed to parse the address");
    },
    Err(ConfigError::PortParseError(e)) => tracing::error!(error = %e, "Failed to parse the port"),
  }
}
