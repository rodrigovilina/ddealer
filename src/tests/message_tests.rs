mod message_tests {
  use crate::message::*;

  #[test]
  fn test_parse_empty_message() {
    let empty_message: Message = Message::parse("").unwrap();

    assert_eq!(empty_message, Message::Empty)
  }

  #[test]
  fn test_parse_ping_message() {
    let ping_message: Message = Message::parse("PING").unwrap();

    assert_eq!(ping_message, Message::Ping)
  }

  #[test]
  fn test_parse_topic_message() {
    let topic_message: Message = Message::parse("TOPIC test").unwrap();

    assert_eq!(topic_message, Message::Topic("test".to_owned()));
  }

  #[test]
  fn test_parse_subscribe_message() {
    let subscribe_message: Message = Message::parse("SUBSCRIBE test").unwrap();

    assert_eq!(subscribe_message, Message::Subscribe("test".to_owned()));
  }

  #[test]
  fn test_parse_publish_message() {
    assert_eq!(
      Message::parse("PUBLISH test ").unwrap(),
      Message::Publish {
        topic: "test".into(),
        message: "".into()
      }
    );

    assert_eq!(
      Message::parse("PUBLISH test message").unwrap(),
      Message::Publish {
        topic: "test".into(),
        message: "message".into()
      }
    );

    assert_eq!(
      Message::parse("PUBLISH test hello world").unwrap(),
      Message::Publish {
        topic: "test".into(),
        message: "hello world".into()
      }
    );

    assert_eq!(
      Message::parse("PUBLISH test  hello").unwrap(),
      Message::Publish {
        topic: "test".into(),
        message: " hello".into()
      }
    );
  }

  #[test]
  fn test_parse_publish_message_errors() {
    assert_eq!(
      Message::parse("PUBLISH").unwrap_err(),
      ParseError::MissingArguments
    );

    assert_eq!(
      Message::parse("PUBLISH ").unwrap_err(),
      ParseError::MissingArguments
    );

    assert_eq!(
      Message::parse("PUBLISH  ").unwrap_err(),
      ParseError::MissingArguments
    );

    assert_eq!(
      Message::parse("PUBLISH test").unwrap_err(),
      ParseError::MissingMessageSeparator
    );

    assert_eq!(
      Message::parse("PUBLISH  test").unwrap_err(),
      ParseError::InvalidTopic("".into())
    );
  }

  #[test]
  fn test_parse_missing_topic_error() {
    assert_eq!(
      Message::parse("TOPIC").unwrap_err(),
      ParseError::MissingTopic
    );

    assert_eq!(
      Message::parse("TOPIC ").unwrap_err(),
      ParseError::MissingTopic
    );

    assert_eq!(
      Message::parse("SUBSCRIBE").unwrap_err(),
      ParseError::MissingTopic
    );

    assert_eq!(
      Message::parse("SUBSCRIBE ").unwrap_err(),
      ParseError::MissingTopic
    );
  }

  #[test]
  fn test_parse_invalid_topic_error() {
    assert_eq!(
      Message::parse("TOPIC  ").unwrap_err(),
      ParseError::InvalidTopic(" ".into())
    );

    assert_eq!(
      Message::parse("TOPIC  test").unwrap_err(),
      ParseError::InvalidTopic(" test".into())
    );

    assert_eq!(
      Message::parse("TOPIC test ").unwrap_err(),
      ParseError::InvalidTopic("test ".into())
    );

    assert_eq!(
      Message::parse("TOPIC te st").unwrap_err(),
      ParseError::InvalidTopic("te st".into())
    );

    assert_eq!(
      Message::parse("SUBSCRIBE  ").unwrap_err(),
      ParseError::InvalidTopic(" ".into())
    );

    assert_eq!(
      Message::parse("SUBSCRIBE  test").unwrap_err(),
      ParseError::InvalidTopic(" test".into())
    );

    assert_eq!(
      Message::parse("SUBSCRIBE test ").unwrap_err(),
      ParseError::InvalidTopic("test ".into())
    );

    assert_eq!(
      Message::parse("SUBSCRIBE te st").unwrap_err(),
      ParseError::InvalidTopic("te st".into())
    );
  }

  #[test]
  fn test_parse_unknown_command_message() {
    let unknown_command_message: ParseError = Message::parse("UNKNOWN").unwrap_err();

    assert_eq!(
      unknown_command_message,
      ParseError::UnknownCommand("UNKNOWN".into())
    )
  }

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
    let mut message_buffer: Vec<u8> = "PING\n".as_bytes().into();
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
    let mut message_buffer: Vec<u8> = "PING".as_bytes().into();
    let mut messages: Vec<Result<Message, ParseError>> = Vec::new();

    let control_flow: ControlFlow<()> = extract_message(&mut message_buffer, &mut messages);

    assert_eq!(message_buffer, Vec::from("PING".as_bytes()));
    assert_eq!(messages, Vec::new());
    assert_eq!(control_flow, ControlFlow::Break(()));
  }

  #[test]
  fn test_extract_messages() {
    let mut message_buffer: Vec<u8> = "PING\nASDF\nASDF".as_bytes().into();
    let messages: Vec<Result<Message, ParseError>> = extract_messages(&mut message_buffer);

    let expected_messages: Vec<Result<Message, ParseError>> = Vec::from([
      Result::Ok(Message::Ping),
      Result::Err(ParseError::UnknownCommand("ASDF".into())),
    ]);

    assert_eq!(message_buffer, Vec::from("ASDF".as_bytes()));
    assert_eq!(messages, expected_messages);
  }
}
