use clap::Parser;
use tracing_subscriber::EnvFilter;

mod api;
mod server;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Bind ip
    #[arg(short, long, default_value = "127.0.0.1")]
    ip: String,
    ///
    #[arg(short, long, default_value_t = 8080)]
    port: u16,
}

#[cfg(debug_assertions)]
fn init_logger() {
    let filter = EnvFilter::new("debug");
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

#[cfg(not(debug_assertions))]
fn init_logger() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).with_target(false).compact().init();
}

#[tokio::main]
async fn main() {
    init_logger();

    // load .env
    let _ = dotenvy::dotenv();

    // parse args
    let args = Args::parse();
    let addr = format!("{}:{}", args.ip, args.port);

    // load routers and start server
    tracing::info!("🌐 Server starting at {}...", &addr);
    let routers = vec![api::router()];
    if let Err(e) = server::start(addr, routers).await {
        tracing::error!("❌ Server error: {}", e);
    }
    tracing::info!("🛑 Server stopped.");
}
