use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Topic(String);
