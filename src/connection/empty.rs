use crate::connection::Connection;

impl Connection {
  pub(super) async fn handle_empty_message(&self) {
    self.write_to_client("EMPTY\n".to_owned()).await;
  }
}
