use anyhow::Result;
use tokio::runtime::Builder;

use crate::adb;
use crate::config::MirrorConfig;
use crate::transport;

pub fn run(cfg: MirrorConfig) -> Result<()> {
    if cfg.auto_adb {
        if let Err(e) = adb::reverse(cfg.port) {
            tracing::warn!(error = %e, "adb reverse failed, continuing");
        }
    }

    let rt = Builder::new_multi_thread()
        .enable_all()
        .thread_name("mirrorx-net")
        .build()?;

    // For now: the network task drives everything (parses packets, logs them).
    // Next slice: spin up wgpu window on main thread, send decoded frames through
    // a channel into the renderer (see renderer::wgpu_renderer).
    rt.block_on(async move {
        if let Err(e) = transport::accept_and_serve(&cfg).await {
            tracing::error!(error = %e, "transport loop exited");
        }
    });

    Ok(())
}
