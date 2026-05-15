# MRX1 wire protocol

Byte order: **big-endian** (network order). All integers are unsigned unless
noted. The connection is a single long-lived TCP stream from phone → desktop.

## Fixed header (20 bytes)

| Offset | Size | Field        | Notes                                       |
|--------|------|--------------|---------------------------------------------|
| 0      | 4    | `MAGIC`      | ASCII `"MRX1"`                              |
| 4      | 1    | `TYPE`       | packet type, see below                      |
| 5      | 1    | `FLAGS`      | bit field, type-specific                    |
| 6      | 2    | `HEADER_LEN` | length of this header — always 20 for v1    |
| 8      | 8    | `PTS_US`     | i64, microseconds since first frame         |
| 16     | 4    | `PAYLOAD_LEN`| u32, bytes that follow                      |

`HEADER_LEN` is included so future versions can grow the header without
breaking parsers that only need the first 20 bytes.

## Packet types

| Code  | Name           | Payload                                      |
|-------|----------------|----------------------------------------------|
| 0x01  | `HELLO`        | UTF-8 JSON, see below                        |
| 0x02  | `VIDEO_CONFIG` | UTF-8 JSON, codec metadata (reserved)        |
| 0x03  | `VIDEO_FRAME`  | binary, Annex-B NAL units                    |
| 0x04  | `HEARTBEAT`    | empty                                        |
| 0x05  | `ERROR`        | UTF-8 string, free-form                      |

## `HELLO` payload

Sent once, immediately after the TCP handshake.

```json
{
  "app": "mirrorx",
  "version": 1,
  "codec": "h264",
  "width": 1920,
  "height": 1080,
  "fps": 60,
  "bitrate": 16000000,
  "orientation": 0
}
```

## `VIDEO_FRAME` flags

| Bit  | Name           | Meaning                                              |
|------|----------------|------------------------------------------------------|
| 0x01 | KEYFRAME       | payload starts with an IDR (H.264) / IRAP (H.265)    |
| 0x02 | CODEC_CONFIG   | payload is SPS/PPS (H.264) or VPS/SPS/PPS (H.265)    |
| 0x04 | END_OF_FRAME   | this packet completes a frame (always set for v1)    |

`CODEC_CONFIG` packets are emitted by MediaCodec via
`BUFFER_FLAG_CODEC_CONFIG` and **must** be prepended to the decoder's input
or sent as `AVCodecContext::extradata` before the first IDR.

## Packet ordering guarantees

1. `HELLO` is always the first packet.
2. A `CODEC_CONFIG` `VIDEO_FRAME` arrives before the first `KEYFRAME`.
3. Subsequent `VIDEO_FRAME`s arrive in monotonically non-decreasing `PTS_US`.

## Reserved for v2

- 0x06 `RESIZE` — viewport changed (rotation, fold).
- 0x07 `INPUT` — desktop → phone input events (reverse direction).
- Encryption frame around the whole stream.
