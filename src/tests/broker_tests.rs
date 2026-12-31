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
}
