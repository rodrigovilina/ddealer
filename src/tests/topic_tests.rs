mod topic_tests {
  use {crate::topic::*, serde_json::Error};

  #[test]
  fn test_empty_topic() {
    let error: TopicError = Topic::new("".into()).unwrap_err();

    assert_eq!(error, TopicError::Empty)
  }

  #[test]
  fn test_whitespace_topic() {
    let error: TopicError = Topic::new("te st".into()).unwrap_err();

    assert_eq!(error, TopicError::ContainsWhitespace)
  }

  #[test]
  fn test_valid_topic() {
    let topic: Topic = Topic::new("test".into()).unwrap();

    assert_eq!(topic, Topic("test".into()))
  }

  #[test]
  fn test_name() {
    let topic: Topic = Topic::new("test".into()).unwrap();

    assert_eq!(topic.name(), "test")
  }

  #[test]
  fn test_try_from_string() {
    let topic: Topic = Topic::try_from("test".to_string()).unwrap();

    assert_eq!(topic, Topic("test".into()))
  }

  #[test]
  fn test_deserialize() {
    let topic: Topic = serde_json::from_str(r#""events""#).unwrap();

    assert_eq!(topic.name(), "events");
  }

  #[test]
  fn test_deserialize_invalid_topic() {
    let result: Result<Topic, Error> = serde_json::from_str(r#""""#);

    assert!(result.is_err());
  }

  #[test]
  fn test_deserialize_non_string() {
    let result: Result<Topic, Error> = serde_json::from_str("123");

    assert!(result.is_err());
  }
}
