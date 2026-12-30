mod broker_tests {
  use {crate::broker::*, std::collections::HashSet};

  #[test]
  fn test_new_broker() {
    let broker: Broker = Broker::new();
    let expected_keys: HashSet<&String> = HashSet::new();

    assert_eq!(broker.topics.keys().collect::<HashSet<_>>(), expected_keys);
  }

  #[test]
  fn test_create_topic() {
    let mut broker: Broker = Broker::new();
    let key: &String = &"test".into();
    let expected_keys: HashSet<&String> = HashSet::from([key]);

    let topic: Option<&Sender<PublishedMessage>> = broker.create_topic("test");

    assert!(topic.is_some());
    assert_eq!(broker.topics.keys().collect::<HashSet<_>>(), expected_keys);
  }

  #[test]
  fn test_create_duplicate_topic() {
    let mut broker: Broker = Broker::new();
    let key: &String = &"test".into();
    let expected_keys: HashSet<&String> = HashSet::from([key]);

    broker.create_topic("test");
    let topic: Option<&Sender<PublishedMessage>> = broker.create_topic("test");

    assert!(topic.is_none());
    assert_eq!(broker.topics.keys().collect::<HashSet<_>>(), expected_keys);
  }

  #[test]
  fn test_publish_topic_not_found() {
    let mut broker: Broker = Broker::new();

    let result: PublishResult = broker.publish(
      "test",
      Payload::new("test"),
      HashMap::<String, String>::new(),
    );

    assert_eq!(result, PublishResult::TopicNotFound);
  }

  #[test]
  fn test_publish_no_subscribers() {
    let mut broker: Broker = Broker::new();
    broker.create_topic("test");

    let result: PublishResult = broker.publish(
      "test",
      Payload::new("test"),
      HashMap::<String, String>::new(),
    );

    assert_eq!(result, PublishResult::NoSubscribers { id: 1 });
  }

  #[test]
  fn test_publish() {
    let _ = tracing_subscriber::fmt::try_init();
    let mut broker: Broker = Broker::new();
    broker.create_topic("test");
    let _receiver: Option<Receiver<PublishedMessage>> = broker.subscribe(&"test".into());

    let result: PublishResult = broker.publish(
      "test",
      Payload::new("test"),
      HashMap::<String, String>::new(),
    );

    assert_eq!(
      result,
      PublishResult::Published {
        id: 1,
        subscribers: 1
      }
    );
  }
}
