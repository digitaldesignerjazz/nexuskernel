use nexuskernel::Nexus;
use tracing::{info, Level};

#[tokio::main]
async fn main() -> eyre::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_target(false)
        .init();

    info!("🚀 Starting Nexus Kernel v0.1.0");

    let mut nexus = Nexus::new().await?;
    nexus.run().await?;

    Ok(())
}