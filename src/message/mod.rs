use std::ops::ControlFlow;

#[derive(Debug, PartialEq, Eq)]
pub enum Message {
  Empty,
  Ping,
  Topic(String),
  Publish { topic: String, message: String },
  Subscribe(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
  InvalidTopic(String),
  MissingArguments,
  MissingMessageSeparator,
  MissingTopic,
  UnknownCommand(String),
}

impl Message {
  fn parse(message: &str) -> Result<Self, ParseError> {
    match message {
      "" => Ok(Self::Empty),
      "PING" => Ok(Self::Ping),
      s if s.starts_with("TOPIC ") => {
        let topic: &str = &s[6..];

        if topic.is_empty() {
          Err(ParseError::MissingTopic)
        } else if topic.chars().any(char::is_whitespace) {
          Err(ParseError::InvalidTopic(topic.into()))
        } else {
          Ok(Self::Topic(topic.into()))
        }
      },
      s if s.starts_with("SUBSCRIBE ") => {
        let topic: &str = &s[10..];

        if topic.is_empty() {
          Err(ParseError::MissingTopic)
        } else if topic.chars().any(char::is_whitespace) {
          Err(ParseError::InvalidTopic(topic.into()))
        } else {
          Ok(Self::Subscribe(topic.into()))
        }
      },
      s if s.starts_with("PUBLISH ") => {
        let arguments = &s[8..];

        if arguments.trim().is_empty() {
          return Err(ParseError::MissingArguments);
        }

        let Some((topic, message)) = arguments.split_once(' ') else {
          return Err(ParseError::MissingMessageSeparator);
        };

        if topic.is_empty() || topic.chars().any(char::is_whitespace) {
          return Err(ParseError::InvalidTopic(topic.into()));
        }

        Ok(Self::Publish {
          topic: topic.into(),
          message: message.into(),
        })
      },
      "PUBLISH" => Err(ParseError::MissingArguments),
      "TOPIC" | "SUBSCRIBE" => Err(ParseError::MissingTopic),
      s => Err(ParseError::UnknownCommand(s.into())),
    }
  }
}

pub fn extract_messages(message_buffer: &mut Vec<u8>) -> Vec<Result<Message, ParseError>> {
  let mut messages: Vec<Result<Message, ParseError>> = Vec::new();

  loop {
    match extract_message(message_buffer, &mut messages) {
      ControlFlow::Continue(()) => {},
      ControlFlow::Break(()) => break,
    }
  }

  messages
}

fn extract_message(
  message_buffer: &mut Vec<u8>,
  messages: &mut Vec<Result<Message, ParseError>>,
) -> ControlFlow<()> {
  message_buffer
    .iter()
    .position(|x| *x == b'\n')
    .map_or(ControlFlow::Break(()), |index| {
      let message: Vec<u8> = message_buffer.drain(..=index).collect();
      let message: String = String::from_utf8_lossy(&message)
        .trim_end_matches('\n')
        .to_string();
      let message: Result<Message, ParseError> = Message::parse(&message);

      messages.push(message);

      ControlFlow::Continue(())
    })
}

#[cfg(test)]
#[path = "../tests/message_tests.rs"]
mod message_tests;
