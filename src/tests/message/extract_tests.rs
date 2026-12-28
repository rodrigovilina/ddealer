mod extract_tests {
  use crate::message::extract::*;

  #[test]
  fn test_extract_message_empty() {
    let mut message_buffer: Vec<u8> = Vec::new();
    let mut messages: Vec<Result<Message, ParseError>> = Vec::new();

    let control_flow: ControlFlow<()> = extract_message(&mut message_buffer, &mut messages);

    assert_eq!(message_buffer, Vec::new());
    assert_eq!(messages, Vec::new());
    assert_eq!(control_flow, ControlFlow::Break(()));
  }

  #[test]
  fn test_extract_message_ping() {
    let mut message_buffer: Vec<u8> = b"PING\n".into();
    let mut messages: Vec<Result<Message, ParseError>> = Vec::new();
    let expected_messages: Vec<Result<Message, ParseError>> =
      Vec::from([Result::Ok(Message::Ping)]);

    let control_flow: ControlFlow<()> = extract_message(&mut message_buffer, &mut messages);

    assert_eq!(message_buffer, Vec::new());
    assert_eq!(messages, expected_messages);
    assert_eq!(control_flow, ControlFlow::Continue(()));
  }

  #[test]
  fn test_extract_message_incomplete() {
    let mut message_buffer: Vec<u8> = b"PING".into();
    let mut messages: Vec<Result<Message, ParseError>> = Vec::new();

    let control_flow: ControlFlow<()> = extract_message(&mut message_buffer, &mut messages);

    assert_eq!(message_buffer, Vec::from(b"PING"));
    assert_eq!(messages, Vec::new());
    assert_eq!(control_flow, ControlFlow::Break(()));
  }

  #[test]
  fn test_extract_messages() {
    let mut message_buffer: Vec<u8> = b"PING\nASDF\nASDF".into();
    let messages: Vec<Result<Message, ParseError>> = extract_messages(&mut message_buffer);

    let expected_messages: Vec<Result<Message, ParseError>> = Vec::from([
      Result::Ok(Message::Ping),
      Result::Err(ParseError::UnknownCommand("ASDF".into())),
    ]);

    assert_eq!(message_buffer, Vec::from(b"ASDF"));
    assert_eq!(messages, expected_messages);
  }
}
