mod payload_tests {
  use crate::payload::*;

  #[test]
  fn test_new() {
    let payload: Payload = Payload::new("test");

    assert_eq!(payload, Payload(Bytes::from("test")))
  }
}
