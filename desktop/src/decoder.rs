//! FFmpeg decoder (H.264 / H.265). Feeds raw Annex-B NAL bytes from the wire
//! and yields decoded `YUV` frames for the renderer.

use crate::config::Codec;
use crate::error::{MirrorError, Result};

use ffmpeg_next as ffmpeg;
use ffmpeg::codec::Context as CodecContext;
use ffmpeg::codec::packet::Packet as AvPacket;
use ffmpeg::format::Pixel;
use ffmpeg::frame::Video as VideoFrame;

pub struct Decoder {
    decoder: ffmpeg::decoder::Video,
}

impl Decoder {
    pub fn init_lib() -> Result<()> {
        ffmpeg::init().map_err(|e| MirrorError::Decoder(format!("ffmpeg init: {e}")))
    }

    pub fn new(codec: Codec) -> Result<Self> {
        let id = match codec {
            Codec::H264 => ffmpeg::codec::Id::H264,
            Codec::H265 => ffmpeg::codec::Id::HEVC,
        };
        let av_codec = ffmpeg::decoder::find(id)
            .ok_or_else(|| MirrorError::Decoder(format!("no decoder for {id:?}")))?;
        let ctx = CodecContext::new_with_codec(av_codec);
        let decoder = ctx
            .decoder()
            .video()
            .map_err(|e| MirrorError::Decoder(format!("open: {e}")))?;
        Ok(Self { decoder })
    }

    pub fn feed(&mut self, data: &[u8], pts_us: i64) -> Result<()> {
        let mut pkt = AvPacket::copy(data);
        pkt.set_pts(Some(pts_us));
        self.decoder
            .send_packet(&pkt)
            .map_err(|e| MirrorError::Decoder(format!("send_packet: {e}")))
    }

    pub fn receive(&mut self) -> Result<Option<DecodedFrame>> {
        let mut frame = VideoFrame::empty();
        match self.decoder.receive_frame(&mut frame) {
            Ok(()) => Ok(Some(DecodedFrame::from(frame))),
            Err(ffmpeg::Error::Other { errno: ffmpeg::util::error::EAGAIN }) => Ok(None),
            Err(e) => Err(MirrorError::Decoder(format!("receive: {e}"))),
        }
    }
}

pub struct DecodedFrame {
    pub width: u32,
    pub height: u32,
    pub format: Pixel,
    pub planes: [Vec<u8>; 3],
    pub strides: [usize; 3],
    pub pts_us: i64,
}

impl From<VideoFrame> for DecodedFrame {
    fn from(f: VideoFrame) -> Self {
        let planes = [plane_copy(&f, 0), plane_copy(&f, 1), plane_copy(&f, 2)];
        let strides = [f.stride(0), f.stride(1), f.stride(2)];
        Self {
            width: f.width(),
            height: f.height(),
            format: f.format(),
            planes,
            strides,
            pts_us: f.pts().unwrap_or(0),
        }
    }
}

fn plane_copy(f: &VideoFrame, idx: usize) -> Vec<u8> {
    if idx >= f.planes() { return Vec::new(); }
    f.data(idx).to_vec()
}
