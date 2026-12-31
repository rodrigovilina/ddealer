#[derive(Debug, PartialEq, Eq)]
pub enum PublishResult {
  Published { id: u64, subscribers: usize },
  NoSubscribers { id: u64 },
  TopicNotFound,
}
