use std::time::Duration;
use futures::StreamExt;
use litep2p::{
    config::ConfigBuilder as Litep2pConfigBuilder,
    crypto::ed25519::Keypair,
    protocol::libp2p::ping,
    Litep2p,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_ansi(false)
        .try_init();

    let (ping_config, mut ping_event_stream) = ping::Config::default();

    let config = Litep2pConfigBuilder::new()
        .with_keypair(Keypair::generate())
        .with_webrtc(Default::default())
        .with_libp2p_ping(ping_config)
        .with_keep_alive_timeout(Duration::from_secs(15))
        .build();

    let mut litep2p = Litep2p::new(config).unwrap();
    let address = litep2p.listen_addresses().next().unwrap().clone();
    tokio::fs::write("peer_address.txt", address.to_string()).await?;

    tracing::info!("listen address: {address:?}");

    loop {
        tokio::select! {
            event = litep2p.next_event() => {
                tracing::debug!("litep2p event received: {event:?}");
            }
            event = ping_event_stream.next() => {
                if std::matches!(event, None) {
                    tracing::error!("ping event stream terminated");
                    break
                }
                tracing::info!("ping event received: {event:?}");
            }
        }
    }

    Ok(())
}
