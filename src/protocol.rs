use std::ops::ControlFlow;

#[derive(Debug)]
pub enum Message {
  Empty,
  Ping,
  Publish(String),
  Unknown(String),
}

impl Message {
  pub fn response(&self) -> String {
    match self {
      Self::Empty => "EMPTY\n",
      Self::Ping => "PONG\n",
      Self::Publish(_) => "OK\n",
      Self::Unknown(_) => "UNKNOWN\n",
    }
    .to_owned()
  }

  fn parse(message: String) -> Self {
    match message.as_str() {
      "" => Self::Empty,
      "PING" => Self::Ping,
      s if s.starts_with("PUBLISH ") && s.len() > 8 => Self::Publish(s[9..].into()),
      s => Self::Unknown(s.into()),
    }
  }
}

pub fn extract_messages(message_buffer: &mut Vec<u8>) -> Vec<Message> {
  let mut messages: Vec<Message> = Vec::new();

  loop {
    match extract_message(message_buffer, &mut messages) {
      ControlFlow::Continue(_) => {},
      ControlFlow::Break(_) => break,
    }
  }

  messages
}

fn extract_message(message_buffer: &mut Vec<u8>, messages: &mut Vec<Message>) -> ControlFlow<()> {
  message_buffer
    .iter()
    .position(|x| *x == b'\n')
    .map_or(ControlFlow::Break(()), |index| {
      let message: Vec<u8> = message_buffer.drain(..=index).collect();
      let message: String = String::from_utf8_lossy(&message).trim().to_string();
      let message: Message = Message::parse(message);

      messages.push(message);

      ControlFlow::Continue(())
    })
}
