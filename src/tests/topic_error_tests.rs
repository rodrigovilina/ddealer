mod topic_error_tests {
  use crate::topic_error::*;

  #[test]
  fn test_display() {
    assert_eq!(TopicError::Empty.to_string(), "Topic name cannot be empty");
    assert_eq!(
      TopicError::ContainsWhitespace.to_string(),
      "Topic name cannot contain whitespace"
    );
  }
}
