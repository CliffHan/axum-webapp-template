use anyhow::Result;
use axum::Router;
use std::net::SocketAddr;
use tokio::net::ToSocketAddrs;

#[cfg(feature = "embed-webapp")]
#[derive(rust_embed::Embed, Clone)]
#[folder = "frontend-dist"]
#[exclude = ".gitignore"]
struct EbmedWebappAsset;

#[cfg(not(feature = "embed-webapp"))]
const WEBAPP_DIST: &str = "frontend-dist";

// see https://github.com/tokio-rs/axum/blob/main/examples/graceful-shutdown/src/main.rs#L55-L77
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.expect("failed to install Ctrl+C handler");
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        let signal = signal(SignalKind::terminate()).expect("failed to install signal handler").recv().await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

pub async fn start<A: ToSocketAddrs>(addr: A, routers: Vec<Router>) -> Result<()> {
    // if you want to allow cors, change cors like next line
    // let cors = tower_http::cors::CorsLayer::new().allow_origin(tower_http::cors::Any);
    let cors = tower_http::cors::CorsLayer::new();

    // choose embed or external webapp dist dir according to feature flag
    #[cfg(not(feature = "embed-webapp"))]
    let static_file_service = tower_http::services::ServeDir::new(WEBAPP_DIST);
    #[cfg(feature = "embed-webapp")]
    let static_file_service = axum_embeddy::ServeEmbed::<EbmedWebappAsset>::new();

    // build app from routers and static file service
    let app = routers.into_iter().fold(Router::new(), Router::merge).fallback_service(static_file_service).layer(cors);

    // start server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    let service = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service).with_graceful_shutdown(shutdown_signal()).await?;

    Ok(())
}
