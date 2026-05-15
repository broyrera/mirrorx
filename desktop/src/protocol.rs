//! MRX1 wire format. See docs/protocol.md.

use bytes::Bytes;
use serde::Deserialize;
use tokio::io::{AsyncRead, AsyncReadExt};

use crate::error::{MirrorError, Result};

pub const MAGIC: [u8; 4] = *b"MRX1";
pub const HEADER_LEN: usize = 20;
pub const MAX_PAYLOAD: u32 = 32 * 1024 * 1024;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketType {
    Hello = 0x01,
    VideoConfig = 0x02,
    VideoFrame = 0x03,
    Heartbeat = 0x04,
    Error = 0x05,
}

impl PacketType {
    pub fn from_u8(v: u8) -> Result<Self> {
        match v {
            0x01 => Ok(Self::Hello),
            0x02 => Ok(Self::VideoConfig),
            0x03 => Ok(Self::VideoFrame),
            0x04 => Ok(Self::Heartbeat),
            0x05 => Ok(Self::Error),
            v => Err(MirrorError::UnknownPacketType(v)),
        }
    }
}

pub mod flags {
    pub const KEYFRAME: u8 = 0x01;
    pub const CODEC_CONFIG: u8 = 0x02;
    pub const END_OF_FRAME: u8 = 0x04;
}

#[derive(Debug)]
pub struct Packet {
    pub ty: PacketType,
    pub flags: u8,
    pub pts_us: i64,
    pub payload: Bytes,
}

impl Packet {
    pub fn is_keyframe(&self) -> bool { self.flags & flags::KEYFRAME != 0 }
    pub fn is_codec_config(&self) -> bool { self.flags & flags::CODEC_CONFIG != 0 }
}

#[derive(Debug, Deserialize, Clone)]
pub struct HelloMsg {
    pub app: String,
    pub version: u32,
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate: u32,
    #[serde(default)]
    pub orientation: i32,
}

pub async fn read_packet<R: AsyncRead + Unpin>(reader: &mut R) -> Result<Packet> {
    let mut hdr = [0u8; HEADER_LEN];
    reader.read_exact(&mut hdr).await?;

    let magic: [u8; 4] = hdr[0..4].try_into().unwrap();
    if magic != MAGIC {
        return Err(MirrorError::BadMagic(magic));
    }
    let ty = PacketType::from_u8(hdr[4])?;
    let flags = hdr[5];
    let header_len = u16::from_be_bytes([hdr[6], hdr[7]]);
    if header_len as usize != HEADER_LEN {
        return Err(MirrorError::MalformedHeader(header_len));
    }
    let pts_us = i64::from_be_bytes(hdr[8..16].try_into().unwrap());
    let payload_len = u32::from_be_bytes(hdr[16..20].try_into().unwrap());
    if payload_len > MAX_PAYLOAD {
        return Err(MirrorError::PayloadTooLarge(payload_len));
    }

    let mut buf = vec![0u8; payload_len as usize];
    if payload_len > 0 {
        reader.read_exact(&mut buf).await?;
    }
    Ok(Packet { ty, flags, pts_us, payload: Bytes::from(buf) })
}

pub fn parse_hello(payload: &[u8]) -> Result<HelloMsg> {
    serde_json::from_slice(payload)
        .map_err(|e| MirrorError::Protocol(format!("hello json: {e}")))
}
