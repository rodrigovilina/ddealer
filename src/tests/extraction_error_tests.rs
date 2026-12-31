mod extraction_error_tests {
  use crate::extraction_error::*;

  #[test]
  fn test_from_utf8_error() {
    let error: FromUtf8Error = String::from_utf8(vec![0xFF]).unwrap_err();
    let extraction_error: ExtractionError = error.into();

    assert!(matches!(extraction_error, ExtractionError::InvalidUtf8(_)))
  }

  #[test]
  fn test_from_json_error() {
    let error: serde_json::Error =
      serde_json::from_str::<serde_json::Value>("invalid").unwrap_err();
    let extraction_error: ExtractionError = error.into();

    assert!(matches!(extraction_error, ExtractionError::InvalidJson(_)))
  }
  #[test]
  fn test_display_utf8() {
    let error: FromUtf8Error = String::from_utf8(vec![0xFF]).unwrap_err();
    let extraction_error: ExtractionError = error.clone().into();

    assert_eq!(
      extraction_error.to_string(),
      format!("Invalid UTF-8: {error}")
    );
  }

  #[test]
  fn test_display_json() {
    let error: serde_json::Error =
      serde_json::from_str::<serde_json::Value>("invalid").unwrap_err();
    let extraction_error: ExtractionError = error.into();
    let error: serde_json::Error =
      serde_json::from_str::<serde_json::Value>("invalid").unwrap_err();

    assert_eq!(
      extraction_error.to_string(),
      format!("Invalid JSON: {error}")
    );
  }
}
