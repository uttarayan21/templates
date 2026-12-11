mod api;
mod cli;
mod errors;
use api::App;
use errors::*;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let args = <cli::Cli as clap::Parser>::parse();
    match args.cmd {
        cli::SubCommand::Serve(serve) => {
            let listener = tokio::net::TcpListener::bind(serve.addr)
                .await
                .change_context(Error)
                .attach_with(|| format!("failed to bind {}", serve.addr))?;
            tracing::info!(addr = %serve.addr, "listening");
            axum::serve(listener, App::default().router())
                .with_graceful_shutdown(shutdown_signal())
                .await
                .change_context(Error)?;
        }
        cli::SubCommand::Completions { shell } => {
            cli::Cli::completions(shell);
        }
    }
    Ok(())
}

async fn shutdown_signal() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => tracing::info!("shutting down"),
        Err(err) => tracing::error!(%err, "failed to listen for ctrl-c"),
    }
}
