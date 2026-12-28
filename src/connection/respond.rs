use {
  crate::{
    broker::Broker,
    connection::Connection,
    message::{Message, ParseError},
  },
  std::{io::Error, sync::Arc},
  tokio::sync::Mutex,
};

impl Connection {
  pub async fn respond_to_message(&mut self, broker: &Arc<Mutex<Broker>>, message: &Message) {
    match message {
      Message::Empty => self.handle_empty_message().await,
      Message::Ping => self.handle_ping_message().await,
      Message::Topic(name) => self.handle_topic_message(broker, name).await,
      Message::Publish { topic, message: m } => {
        self.handle_publish_message(broker, topic, m).await;
      },
      Message::Subscribe(topic) => self.handle_subscribe_message(broker, topic).await,
    }
  }

  pub async fn respond_to_parse_error(&self, parse_error: &ParseError) -> Result<(), Error> {
    let response: String = match parse_error {
      ParseError::InvalidTopic(t) => format!("INVALID TOPIC ({t})\n"),
      ParseError::MissingArguments => "MISSING ARGUMENTS\n".into(),
      ParseError::MissingMessageSeparator => "MISSING MESSAGE SEPARATOR\n".into(),
      ParseError::MissingTopic => "MISSING TOPIC\n".into(),
      ParseError::UnknownCommand(command) => format!("UNKOWN: {command:?}\n"),
    };

    self.try_write_to_client(response).await
  }
}
