mod adapters;
mod core;
mod handlers;
mod infra;

#[tokio::main]
async fn main() {
    if let Err(error) = infra::server::run().await {
        eprintln!("Audio Director service stopped with an error: {error}");
        std::process::exit(1);
    }
}
