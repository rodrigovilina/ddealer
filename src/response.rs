use {crate::topic::Topic, serde::Serialize};

#[derive(Serialize)]
#[serde(tag = "response", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Response {
  Pong,
  Topics { topics: Vec<Topic> },
  TopicCreated { topic: Topic },
  TopicAlreadyExists { topic: Topic },
  TopicDeleted { topic: Topic },
  TopicNotFound { topic: Topic },
  AlreadySubscribed { topic: Topic },
  Subscribed { topic: Topic },
  Subscriptions { topics: Vec<Topic> },
  Unsubscribed { topic: Topic },
  NotSubscribed { topic: Topic },
  Published { id: u64, subscribers: usize },
}
