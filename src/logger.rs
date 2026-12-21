use {
  crate::protocol::Message,
  std::{collections::hash_map::Keys, io::Error, net::SocketAddr},
  tokio::sync::broadcast::Sender,
};

pub fn message_received(addr: SocketAddr, msg: &[u8]) {
  println!(
    "[INFO]: message recieved from {:?}: {:?}",
    addr,
    String::from_utf8_lossy(msg)
  );
}

pub fn parsed_messages(messages: &Vec<Message>, message_buffer: &[u8]) {
  println!("[INFO]: parsed messages: {:?}", messages);
  println!(
    "[INFO]: remainder in message buffer: {:?}",
    String::from_utf8_lossy(message_buffer)
  );
}

pub fn topic_created(name: String) {
  println!("[INFO]: topic {:?} created", name);
}

pub fn list_topics(topics: Keys<'_, String, Sender<String>>) {
  println!("[INFO]: topics {:?}", topics);
}

pub fn client_eof(addr: SocketAddr) {
  println!("[INFO]: client reached EOF: {addr:?}");
}

pub fn new_client_connected(addr: SocketAddr) {
  println!("[INFO]: new client connected at: {addr:?}");
}

pub fn message_response(addr: SocketAddr, response: String) {
  println!("[INFO]: sent message back to {:?}: {:?}", addr, response);
}

pub fn handling_connection(addr: SocketAddr) {
  println!("[INFO]: handling {addr:?} connection from an async task");
}

pub fn handling_connection_finished(addr: SocketAddr) {
  println!("[INFO]: finished handling {addr:?}");
}

pub fn message_response_error(addr: SocketAddr, e: Error) {
  println!("[ERROR]: an error occurred when trying to write back to {addr:?}: {e:?}");
}

pub fn handle_failed_connection(e: Error) {
  println!("[ERROR]: couldn't get client: {e:?}")
}
pub fn reading_error(addr: SocketAddr, e: Error) {
  println!("[ERROR]: error when reading socket at {addr:?}: {e:?}");
}
