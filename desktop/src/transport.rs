use anyhow::Result;
use tokio::io::BufReader;
use tokio::net::{TcpListener, TcpStream};

use crate::config::MirrorConfig;
use crate::protocol::{self, PacketType};

pub async fn accept_and_serve(cfg: &MirrorConfig) -> Result<()> {
    let addr = format!("{}:{}", cfg.bind, cfg.port);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "listening for android client");

    let (sock, peer) = listener.accept().await?;
    tracing::info!(%peer, "android client connected");
    sock.set_nodelay(true)?;
    handle(sock).await
}

async fn handle(sock: TcpStream) -> Result<()> {
    let mut r = BufReader::with_capacity(1 << 16, sock);

    let mut frames: u64 = 0;
    let mut bytes: u64 = 0;

    loop {
        let pkt = match protocol::read_packet(&mut r).await {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(error = %e, "stream ended");
                break;
            }
        };

        match pkt.ty {
            PacketType::Hello => {
                let hello = protocol::parse_hello(&pkt.payload)?;
                tracing::info!(?hello, "HELLO");
            }
            PacketType::VideoConfig => {
                tracing::info!(bytes = pkt.payload.len(), "VIDEO_CONFIG");
            }
            PacketType::VideoFrame => {
                frames += 1;
                bytes += pkt.payload.len() as u64;
                if frames % 60 == 0 {
                    tracing::info!(
                        frames,
                        mib = bytes as f64 / 1024.0 / 1024.0,
                        pts_us = pkt.pts_us,
                        key = pkt.is_keyframe(),
                        cfg = pkt.is_codec_config(),
                        "VIDEO_FRAME tick"
                    );
                }
                // TODO: forward pkt.payload to decoder::feed_packet(...)
            }
            PacketType::Heartbeat => {}
            PacketType::Error => {
                tracing::warn!(payload = %String::from_utf8_lossy(&pkt.payload), "remote ERROR");
            }
        }
    }
    Ok(())
}
