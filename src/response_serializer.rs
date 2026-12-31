use {crate::response::Response, std::io::Error};

pub trait ResponseSerializer: Sync {
  fn serialize(&self, response: &Response) -> Result<String, Error>;
}
