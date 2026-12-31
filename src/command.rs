use {
  crate::{extraction_error::ExtractionError, payload::Payload, topic::Topic},
  serde::{Deserialize, Serialize},
  serde_json::Error,
  std::{collections::HashMap, ops::ControlFlow},
};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Command {
  Ping,
  Topics,
  Topic {
    name: Topic,
  },
  DeleteTopic {
    name: Topic,
  },
  Subscriptions,
  Subscribe {
    topic: Topic,
  },
  Unsubscribe {
    topic: Topic,
  },
  Publish {
    topic: Topic,
    message: Payload,
    headers: Option<HashMap<String, String>>,
  },
}

impl Command {
  pub fn extract_messages(message_buffer: &mut Vec<u8>) -> Vec<Result<Self, ExtractionError>> {
    let mut messages: Vec<Result<Self, ExtractionError>> = Vec::new();

    loop {
      match Self::try_extract_message(message_buffer, &mut messages) {
        ControlFlow::Continue(()) => {},
        ControlFlow::Break(()) => break,
      }
    }

    messages
  }

  fn try_extract_message(
    message_buffer: &mut Vec<u8>,
    messages: &mut Vec<Result<Self, ExtractionError>>,
  ) -> ControlFlow<()> {
    message_buffer
      .iter()
      .position(|x| *x == b'\n')
      .map_or(ControlFlow::Break(()), |index| {
        Self::extract_message(message_buffer, messages, index)
      })
  }

  fn extract_message(
    message_buffer: &mut Vec<u8>,
    messages: &mut Vec<Result<Self, ExtractionError>>,
    index: usize,
  ) -> ControlFlow<()> {
    let message: Vec<u8> = message_buffer.drain(..=index).collect();
    let message: Result<Self, ExtractionError> = Self::parse_message(message);

    messages.push(message);
    ControlFlow::Continue(())
  }

  fn parse_message(message: Vec<u8>) -> Result<Self, ExtractionError> {
    let message: String = String::from_utf8(message)?;
    let message: &str = message.trim_end_matches('\n');
    let command: Self = serde_json::from_str(message)?;

    Ok(command)
  }
}

#[cfg(test)]
#[path = "./tests/commands_tests.rs"]
mod commands_tests;
