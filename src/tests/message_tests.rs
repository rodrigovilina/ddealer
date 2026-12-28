mod message_tests {
  use crate::message::*;

  #[test]
  fn test_parse_empty_message() {
    let empty_message: Message = Message::parse("").unwrap();

    assert_eq!(empty_message, Message::Empty);
  }

  #[test]
  fn test_parse_ping_message() {
    let ping_message: Message = Message::parse("PING").unwrap();

    assert_eq!(ping_message, Message::Ping);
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
        message: String::new()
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
      ParseError::InvalidTopic(String::new())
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
    );
  }
}
