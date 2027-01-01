mod json_serializer_tests {
  use {
    crate::json_serializer::*,
    serde::{Serialize, Serializer, ser::Error as SerdeError},
    std::io::Error,
  };
  pub struct FailingValue;

  impl Serialize for FailingValue {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      Err(S::Error::custom("Intentional serialization failure"))
    }
  }

  #[test]
  fn serialize_failing_value() {
    let result: Result<String, Error> = serialize(&FailingValue);

    assert!(result.is_err());
  }
}
