use {
  crate::message::{Message, ParseError},
  std::ops::ControlFlow,
};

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
#[path = "../tests/message/extract_tests.rs"]
mod extract_tests;
