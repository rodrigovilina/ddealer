mod broker_tests {
  use crate::broker::*;

  #[test]
  fn test_new() {
    let broker: Broker = Broker::new();

    assert_eq!(broker.next_message_id, 1);
    assert!(broker.topics.is_empty());
  }

  #[test]
  fn test_next_message_id() {
    let mut broker: Broker = Broker::new();

    assert_eq!(broker.next_message_id(), 1);
    assert_eq!(broker.next_message_id, 2);
  }

  #[test]
  fn test_create_topic() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();

    let result: Option<&Sender<PublishedMessage>> = broker.create_topic(&topic);

    assert!(result.is_some());
    assert!(broker.topics.contains_key(&topic));
  }

  #[test]
  fn test_create_duplicate_topic() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();

    broker.create_topic(&topic);
    let result: Option<&Sender<PublishedMessage>> = broker.create_topic(&topic);

    assert!(result.is_none());
    assert!(broker.topics.contains_key(&topic));
  }

  #[test]
  fn test_delete_topic() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();

    broker.create_topic(&topic);
    let result: bool = broker.delete_topic(&topic);

    assert!(result);
    assert!(!broker.topics.contains_key(&topic));
  }

  #[test]
  fn test_delete_inexistant_topic() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();

    let result: bool = broker.delete_topic(&topic);

    assert!(!result);
  }

  #[test]
  fn test_subscribe() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();

    broker.create_topic(&topic);
    let result: Option<Receiver<PublishedMessage>> = broker.subscribe(&topic);

    assert!(result.is_some());
  }

  #[test]
  fn test_subscribe_topic_not_found() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();

    let result: Option<Receiver<PublishedMessage>> = broker.subscribe(&topic);

    assert!(result.is_none());
  }

  #[test]
  fn test_publish_topic_not_found() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();
    let payload: Payload = Payload::new("test");
    let headers: HashMap<String, String> = HashMap::new();

    let result: PublishResult = broker.publish(&topic, payload, headers);

    assert!(matches!(result, PublishResult::TopicNotFound))
  }

  #[test]
  fn test_publish_no_subscribers() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();
    let payload: Payload = Payload::new("test");
    let headers: HashMap<String, String> = HashMap::new();

    broker.create_topic(&topic);
    let result: PublishResult = broker.publish(&topic, payload, headers);

    assert!(matches!(result, PublishResult::NoSubscribers { id: 1 }))
  }

  #[tokio::test]
  async fn test_publish() {
    let mut broker: Broker = Broker::new();
    let topic: Topic = Topic::new("test".into()).unwrap();
    let payload: Payload = Payload::new("test");
    let headers: HashMap<String, String> = HashMap::new();

    broker.create_topic(&topic);
    let mut receiver: Receiver<PublishedMessage> = broker.subscribe(&topic).unwrap();
    let before: OffsetDateTime = OffsetDateTime::now_utc();
    let result: PublishResult = broker.publish(&topic, payload, headers);
    let after: OffsetDateTime = OffsetDateTime::now_utc();

    let message: PublishedMessage = receiver.recv().await.unwrap();

    assert!(matches!(
      result,
      PublishResult::Published {
        id: 1,
        subscribers: 1
      }
    ));
    assert_eq!(message.id, 1);
    assert_eq!(message.payload, Payload::new("test"));
    assert_eq!(message.headers, HashMap::new());
    assert!(message.timestamp >= before);
    assert!(message.timestamp <= after);
  }
}
