use {
  ddealer::{
    config::{Config, ConfigError},
    server::Server,
  },
  std::io::Error,
};

#[tokio::main]
async fn main() -> () {
  tracing_subscriber::fmt::init();

  let config: Result<Config, ConfigError> = Config::new();

  match config {
    Ok(config) => {
      let server: Result<Server, Error> = Server::new(config).await;

      match server {
        Ok(server) => server.start().await,
        Err(e) => tracing::error!(error = %e, "Couldn't initialize TCP connection"),
      }
    },
    Err(ConfigError::AddrParseError(e)) => {
      tracing::error!(error = %e, "Failed to parse the address");
    },
    Err(ConfigError::PortParseError(e)) => tracing::error!(error = %e, "Failed to parse the port"),
  }
}
