#[tokio::main]
async fn main() {
  tokio::spawn(async {
    println!("Hello from a task!");
  });

  println!("Hello, world!");
}
