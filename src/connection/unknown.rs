use crate::connection::Connection;

impl Connection {
  pub(super) async fn handle_unknown_message(&self, response: &String) {
    self
      .write_to_client(format!("UNKOWN: {response:?}\n").to_owned())
      .await;
  }
}
