use crate::connection::Connection;

impl Connection {
  pub(super) async fn handle_ping_message(&self) {
    self.write_to_client("PONG\n".to_owned()).await;
  }
}
