use {
  crate::{response::Response, response_serializer::ResponseSerializer},
  serde::Serialize,
  std::io::Error,
};

pub struct JsonSerializer;

impl ResponseSerializer for JsonSerializer {
  fn serialize(&self, response: &Response) -> Result<String, Error> {
    serialize(response)
  }
}

fn serialize<T: Serialize>(value: &T) -> Result<String, Error> {
  serde_json::to_string(value).map_err(Error::other)
}

#[cfg(test)]
#[path = "./tests/json_serializer_tests.rs"]
mod json_serializer_tests;
