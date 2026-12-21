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

  pub fn publish(&mut self, name: String, message: String) -> bool {
    let sender: Option<&Sender<String>> = self.topics.get(&name);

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

  pub fn subscribe(&mut self, topic: &String) -> Receiver<String> {
    let sender = self.topics.get(topic).unwrap();

    sender.subscribe()
  }
}
