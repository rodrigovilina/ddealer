use {
  crate::{payload::Payload, topic::Topic},
  serde::{Deserialize, Serialize},
  std::{collections::HashMap, ops::ControlFlow},
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
  pub command: Command,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Command {
  Ping,
  Topic {
    name: Topic,
  },
  Subscribe {
    topic: Topic,
  },
  Publish {
    topic: Topic,
    message: Payload,
    headers: Option<HashMap<String, String>>,
  },
}

pub fn extract_messages(message_buffer: &mut Vec<u8>) -> Vec<Result<Message, serde_json::Error>> {
  let mut messages: Vec<Result<Message, serde_json::Error>> = Vec::new();

  loop {
    match extract_message(message_buffer, &mut messages) {
      ControlFlow::Continue(()) => {},
      ControlFlow::Break(()) => break,
    }
  }

  messages
}

impl Message {
  fn parse(message: &str) -> Result<Self, serde_json::Error> {
    serde_json::from_str(message)
  }
}

fn extract_message(
  message_buffer: &mut Vec<u8>,
  messages: &mut Vec<Result<Message, serde_json::Error>>,
) -> ControlFlow<()> {
  message_buffer
    .iter()
    .position(|x| *x == b'\n')
    .map_or(ControlFlow::Break(()), |index| {
      let message: Vec<u8> = message_buffer.drain(..=index).collect();
      let message: String = String::from_utf8_lossy(&message)
        .trim_end_matches('\n')
        .to_string();
      let message: Result<Message, serde_json::Error> = Message::parse(&message);

      messages.push(message);

      ControlFlow::Continue(())
    })
}
