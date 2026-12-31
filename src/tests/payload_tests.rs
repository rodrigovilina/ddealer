mod payload_tests {
  use {crate::payload::*, base64::DecodeError, serde_json::Error};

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

  #[test]
  fn test_deserialize() {
    let payload: Payload = serde_json::from_str("\"SGVsbG8=\"").unwrap();

    assert_eq!(payload, Payload::new(Bytes::from("Hello")));
  }

  #[test]
  fn test_deserialize_non_string() {
    let result: Result<Payload, Error> = serde_json::from_str("123");

    assert!(result.is_err());
  }

  #[test]
  fn test_deserialize_invalid_base64() {
    let result: Result<Payload, Error> = serde_json::from_str(r#""&""#);

    assert!(result.is_err());
  }
}
