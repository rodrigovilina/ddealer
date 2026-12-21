use std::ops::ControlFlow;

#[derive(Debug)]
pub enum Message {
  Empty,
  Ping,
  Topic(String),
  Publish { topic: String, message: String },
  Subscribe(String),
  Unknown(String),
}

impl Message {
  fn parse(message: String) -> Self {
    match message.as_str() {
      "" => Self::Empty,
      "PING" => Self::Ping,
      s if s.starts_with("TOPIC ") && s.len() > 6 => Self::Topic(s[6..].into()),
      s if s.starts_with("PUBLISH ") => match s[8..].split_once(' ') {
        Some((topic, message)) if !topic.is_empty() => Self::Publish {
          topic: topic.into(),
          message: message.into(),
        },
        _ => Self::Unknown(s.into()),
      },
      s if s.starts_with("SUBSCRIBE ") && s.len() > 10 => Self::Subscribe(s[10..].into()),
      s => Self::Unknown(s.into()),
    }
  }
}

pub fn extract_messages(message_buffer: &mut Vec<u8>) -> Vec<Message> {
  let mut messages: Vec<Message> = Vec::new();

  loop {
    match extract_message(message_buffer, &mut messages) {
      ControlFlow::Continue(()) => {},
      ControlFlow::Break(()) => break,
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
      let message: String = String::from_utf8_lossy(&message)
        .trim_end_matches('\n')
        .to_string();
      let message: Message = Message::parse(message);

      messages.push(message);

      ControlFlow::Continue(())
    })
}
