mod broker_tests {
  use crate::broker::*;

  #[test]
  fn test_new() {
    let broker: Broker = Broker::new();

    assert_eq!(broker.next_message_id, 1);
    assert!(broker.topics.is_empty());
  }
}
