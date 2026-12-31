mod payload_tests {
  use {crate::payload::*, base64::DecodeError};

  #[test]
  fn test_new() {
    let payload: Payload = Payload::new("test");

    assert_eq!(payload, Payload(Bytes::from("test")));
  }

  #[test]
  fn test_into_bytes() {
    let payload: Payload = Payload::new("test");

    assert_eq!(payload.into_bytes(), Bytes::from("test"));
  }

  #[test]
  fn test_from_base64() {
    let payload: Payload = Payload::from_base64("dGVzdA==").unwrap();

    assert_eq!(payload, Payload::new("test"));
  }

  #[test]
  fn test_from_base64_error() {
    let result: Result<Payload, DecodeError> = Payload::from_base64("&");

    assert!(matches!(result, Err(DecodeError::InvalidByte { .. })));
  }

  #[test]
  fn test_to_base64() {
    let payload: Payload = Payload::new("test");

    assert_eq!(payload.to_base64(), "dGVzdA==");
  }

  #[test]
  fn test_serialize() {
    let payload: Payload = Payload::new("test");
    let result: String = serde_json::to_string(&payload).unwrap();

    assert_eq!(result, r#""dGVzdA==""#);
  }
}
