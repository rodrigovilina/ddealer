mod command_tests {
  use crate::command::*;

  #[test]
  fn test_empty_buffer() {
    let mut message_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(messages.is_empty());
  }

  #[test]
  fn test_empty_message() {
    let mut message_buffer: Vec<u8> = vec![0x0A];
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Err(ExtractionError::InvalidJson(_))));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_empty_messages() {
    let mut message_buffer: Vec<u8> = vec![0x0A, 0x0A];
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Err(ExtractionError::InvalidJson(_))));
    assert!(matches!(messages[1], Err(ExtractionError::InvalidJson(_))));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_incomplete_message() {
    let mut message_buffer: Vec<u8> = r#"{"type":"PING"}"#.as_bytes().to_vec();
    let mut expected_buffer: Vec<u8> = r#"{"type":"PING"}"#.as_bytes().to_vec();
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(messages.is_empty());
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_single_message() {
    let mut message_buffer: Vec<u8> = (r#"{"type":"PING"}"#.to_string() + "\n").into_bytes();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_message_with_leading_and_trailing_whitespace() {
    let mut message_buffer: Vec<u8> = (r#" {"type":"PING"} "#.to_string() + "\n").into_bytes();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_complete_invalid_utf8_message() {
    let mut message_buffer: Vec<u8> = vec![0xFF, 0x0A];
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Err(ExtractionError::InvalidUtf8(_))));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_incomplete_invalid_utf8_message() {
    let mut message_buffer: Vec<u8> = vec![0xFF];
    let mut expected_buffer: Vec<u8> = vec![0xFF];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(messages.is_empty());
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_complete_invalid_json_message() {
    let mut message_buffer: Vec<u8> = (r#"invalid"#.to_string() + "\n").into_bytes();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Err(ExtractionError::InvalidJson(_))));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_crlf_delimiter() {
    let mut message_buffer: Vec<u8> = (r#"{"type":"PING"}"#.to_string() + "\r\n").into_bytes();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_multiple_valid_messages() {
    let mut message_buffer: Vec<u8> = (r#"{"type":"PING"}"#.to_string() + "\n")
      .repeat(2)
      .into_bytes();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert!(matches!(messages[1], Ok(Command::Ping)));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_valid_message_followed_by_incomplete_message() {
    let mut message_buffer: Vec<u8> =
      (r#"{"type":"PING"}"#.to_string() + "\n" + "test").into_bytes();
    let mut expected_buffer: Vec<u8> = "test".as_bytes().to_vec();
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_valid_message_followed_by_invalid_utf8_message() {
    let mut message_buffer: Vec<u8> = [
      (r#"{"type":"PING"}"#.to_string() + "\n").into_bytes(),
      vec![0xFF, 0x0A],
    ]
    .concat();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert!(matches!(messages[1], Err(ExtractionError::InvalidUtf8(_))));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_valid_message_followed_by_invalid_json_message() {
    let mut message_buffer: Vec<u8> = [
      (r#"{"type":"PING"}"#.to_string() + "\n").into_bytes(),
      "invalid\n".as_bytes().to_vec(),
    ]
    .concat();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Ok(Command::Ping)));
    assert!(matches!(messages[1], Err(ExtractionError::InvalidJson(_))));
    assert_eq!(message_buffer, expected_buffer);
  }

  #[test]
  fn test_invalid_message_followed_by_valid_message() {
    let mut message_buffer: Vec<u8> = [
      "invalid\n".as_bytes().to_vec(),
      (r#"{"type":"PING"}"#.to_string() + "\n").into_bytes(),
    ]
    .concat();
    let mut expected_buffer: Vec<u8> = vec![];
    let messages: Vec<Result<Command, ExtractionError>> =
      Command::extract_messages(&mut message_buffer);

    assert!(matches!(messages[0], Err(ExtractionError::InvalidJson(_))));
    assert!(matches!(messages[1], Ok(Command::Ping)));
    assert_eq!(message_buffer, expected_buffer);
  }
}
