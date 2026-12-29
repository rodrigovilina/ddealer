use {
  crate::{
    broker::Broker,
    connection::Connection,
    message::{Message, extract_messages},
  },
  std::{ops::ControlFlow, sync::Arc},
  tokio::{io::AsyncReadExt, sync::Mutex},
};

pub fn handle_succesful_connection(broker: &Arc<Mutex<Broker>>, mut connection: Connection) {
  tracing::info!(addr = %connection.addr, "New client connected");

  let broker: Arc<Mutex<Broker>> = Arc::clone(broker);

  tokio::spawn(async move {
    read_messages(&broker, &mut connection).await;
  });
}

async fn read_messages(broker: &Arc<Mutex<Broker>>, connection: &mut Connection) {
  loop {
    match read_message(broker, connection).await {
      ControlFlow::Break(()) => break,
      ControlFlow::Continue(()) => {},
    }
  }

  connection.subscription_tasks.shutdown().await;
}

async fn read_message(broker: &Arc<Mutex<Broker>>, connection: &mut Connection) -> ControlFlow<()> {
  match connection.reader.read(&mut connection.buffer).await {
    Ok(bytes) => match bytes {
      0 => {
        tracing::info!(addr = %connection.addr, "Client disconnected");
        ControlFlow::Break(())
      },
      n => {
        let messages: Vec<Result<Message, serde_json::Error>> = parse_messages(connection, n);

        for message in messages {
          match message {
            Ok(message) => connection.respond_to_message(broker, &message).await,
            Err(parse_error) => match connection.respond_to_parse_error(&parse_error).await {
              Ok(()) => {},
              Err(_) => return ControlFlow::Break(()),
            },
          }
        }
        ControlFlow::Continue(())
      },
    },
    Err(e) => {
      tracing::error!(addr = %connection.addr, error = %e, "Failed to read from client");
      ControlFlow::Break(())
    },
  }
}

fn parse_messages(
  connection: &mut Connection,
  n: usize,
) -> Vec<Result<Message, serde_json::Error>> {
  connection
    .message_buffer
    .extend_from_slice(&connection.buffer[..n]);
  extract_messages(&mut connection.message_buffer)
}
