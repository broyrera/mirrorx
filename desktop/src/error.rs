use thiserror::Error;

#[derive(Debug, Error)]
pub enum MirrorError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("bad magic: expected MRX1, got {0:?}")]
    BadMagic([u8; 4]),

    #[error("unknown packet type: 0x{0:02x}")]
    UnknownPacketType(u8),

    #[error("malformed header (len={0})")]
    MalformedHeader(u16),

    #[error("payload too large: {0} bytes")]
    PayloadTooLarge(u32),

    #[error("decoder: {0}")]
    Decoder(String),

    #[error("renderer: {0}")]
    Renderer(String),

    #[error("adb: {0}")]
    Adb(String),

    #[error("protocol: {0}")]
    Protocol(String),
}

pub type Result<T> = std::result::Result<T, MirrorError>;
