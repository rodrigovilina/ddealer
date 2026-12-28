pub mod extract;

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
  fn parse_topic(topic: &str) -> Result<String, ParseError> {
    if topic.is_empty() {
      Err(ParseError::MissingTopic)
    } else if topic.chars().any(char::is_whitespace) {
      Err(ParseError::InvalidTopic(topic.into()))
    } else {
      Ok(topic.into())
    }
  }

  fn parse(message: &str) -> Result<Self, ParseError> {
    match message {
      "" => Ok(Self::Empty),
      "PING" => Ok(Self::Ping),
      s if s.starts_with("TOPIC ") => Self::parse_topic(&s[6..]).map(Self::Topic),
      s if s.starts_with("SUBSCRIBE ") => Self::parse_topic(&s[10..]).map(Self::Subscribe),
      s if s.starts_with("PUBLISH ") => Self::parse_publish(s),
      "PUBLISH" => Err(ParseError::MissingArguments),
      "TOPIC" | "SUBSCRIBE" => Err(ParseError::MissingTopic),
      s => Err(ParseError::UnknownCommand(s.into())),
    }
  }

  fn parse_publish(s: &str) -> Result<Self, ParseError> {
    let arguments: &str = &s[8..];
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
  }
}

#[cfg(test)]
#[path = "../tests/message_tests.rs"]
mod message_tests;
