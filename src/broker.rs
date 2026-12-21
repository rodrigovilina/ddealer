use {
  crate::logger,
  std::collections::HashMap,
  tokio::sync::broadcast::{Receiver, Sender},
};

pub struct Broker {
  pub topics: HashMap<String, Sender<String>>,
}

impl Broker {
  pub fn create_topic(&mut self, name: String) -> &Sender<String> {
    let sender: &mut Sender<String> = self.topics.entry(name.clone()).or_insert_with(|| {
      let (sender, _): (Sender<String>, Receiver<String>) =
        tokio::sync::broadcast::channel::<String>(16);
      sender
    });

    logger::topic_created(name);

    sender
  }

  pub fn publish(&self, name: String, message: String) -> bool {
    let sender: Option<&Sender<String>> = self.topics.get(&name);

    #[allow(clippy::option_if_let_else)]
    match sender {
      Some(sender) => {
        match sender.send(message) {
          Ok(_) => {},
          Err(e) => println!("[ERROR]: couldn't send message to broadcast sender ({e:?})"),
        }
        true
      },
      None => false,
    }
  }

  pub fn subscribe(&self, topic: &String) -> Receiver<String> {
    let sender: &Sender<String> = self.topics.get(topic).unwrap();

    sender.subscribe()
  }
}
