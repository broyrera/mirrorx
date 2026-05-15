use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Quality {
    Performance,
    Balanced,
    Ultra,
}

#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Codec {
    H264,
    H265,
}

#[derive(Debug, Parser)]
#[command(name = "mirrorx", version, about = "MirrorX desktop client")]
pub struct Cli {
    #[arg(long, value_enum, default_value_t = Quality::Balanced)]
    pub quality: Quality,

    #[arg(long)]
    pub max_size: Option<u32>,

    #[arg(long)]
    pub fps: Option<u32>,

    #[arg(long)]
    pub bitrate: Option<u32>,

    #[arg(long, value_enum)]
    pub codec: Option<Codec>,

    #[arg(long, default_value_t = 27183)]
    pub port: u16,

    #[arg(long, default_value = "127.0.0.1")]
    pub bind: String,

    #[arg(long, default_value_t = false)]
    pub auto_adb: bool,
}

#[derive(Debug, Clone)]
pub struct MirrorConfig {
    pub codec: Codec,
    pub max_size: u32,
    pub fps: u32,
    pub bitrate: u32,
    pub port: u16,
    pub bind: String,
    pub auto_adb: bool,
}

impl From<Cli> for MirrorConfig {
    fn from(cli: Cli) -> Self {
        let mut cfg = match cli.quality {
            Quality::Performance => Self {
                codec: Codec::H264,
                max_size: 1280,
                fps: 60,
                bitrate: 8_000_000,
                port: cli.port,
                bind: cli.bind.clone(),
                auto_adb: cli.auto_adb,
            },
            Quality::Balanced => Self {
                codec: Codec::H264,
                max_size: 1920,
                fps: 60,
                bitrate: 16_000_000,
                port: cli.port,
                bind: cli.bind.clone(),
                auto_adb: cli.auto_adb,
            },
            Quality::Ultra => Self {
                codec: Codec::H265,
                max_size: 2560,
                fps: 60,
                bitrate: 24_000_000,
                port: cli.port,
                bind: cli.bind.clone(),
                auto_adb: cli.auto_adb,
            },
        };
        if let Some(ms) = cli.max_size { cfg.max_size = ms; }
        if let Some(fps) = cli.fps { cfg.fps = fps; }
        if let Some(br) = cli.bitrate { cfg.bitrate = br; }
        if let Some(c) = cli.codec { cfg.codec = c; }
        cfg
    }
}
