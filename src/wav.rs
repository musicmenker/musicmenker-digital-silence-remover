use crate::error::{Failure, Result};
use std::io::{Read, Seek, SeekFrom};
use waveadapter::{SampleFormat, WavReader};

pub fn invalid(cause: impl Into<String>) -> Failure {
    Failure::new(
        "INVALID_WAV",
        "Invalid WAV structure",
        cause,
        "Export a valid RIFF PCM WAV again.",
    )
}
pub fn corrupt(cause: impl Into<String>) -> Failure {
    Failure::new(
        "CORRUPTED_PCM",
        "Invalid PCM data",
        cause,
        "Repair or export the original audio again.",
    )
}
// Structural bounds check only; waveadapter owns format decoding and WAV writing.
pub fn check_bounds<R: Read + Seek>(r: &mut R, len: u64) -> Result<u64> {
    let mut header = [0; 12];
    r.read_exact(&mut header)
        .map_err(|e| invalid(e.to_string()))?;
    if &header[..4] != b"RIFF" || &header[8..] != b"WAVE" {
        return Err(invalid("Expected RIFF/WAVE"));
    }
    let end = u64::from(u32::from_le_bytes(header[4..8].try_into().unwrap())) + 8;
    if end != len || end < 12 {
        return Err(invalid("RIFF size differs from file length"));
    }
    let mut pos = 12;
    let mut data = None;
    let mut fmt = false;
    while pos < end {
        if end - pos < 8 {
            return Err(invalid("Incomplete chunk header"));
        }
        let mut h = [0; 8];
        r.read_exact(&mut h).map_err(|e| invalid(e.to_string()))?;
        let size = u64::from(u32::from_le_bytes(h[4..].try_into().unwrap()));
        let next = pos + 8 + size + size % 2;
        if next > end {
            return Err(if &h[..4] == b"data" {
                corrupt("Truncated data chunk")
            } else {
                invalid("Chunk exceeds RIFF boundary")
            });
        }
        match &h[..4] {
            b"fmt " => {
                if fmt || size < 16 {
                    return Err(invalid("Duplicate or short fmt chunk"));
                }
                fmt = true;
            }
            b"data" if data.replace(size).is_some() => {
                return Err(invalid("Duplicate data chunk"));
            }
            _ => {}
        }
        r.seek(SeekFrom::Start(next))
            .map_err(|e| Failure::io(e, false))?;
        pos = next;
    }
    if !fmt {
        return Err(invalid("Missing fmt chunk"));
    }
    r.seek(SeekFrom::Start(0))
        .map_err(|e| Failure::io(e, false))?;
    data.ok_or_else(|| invalid("Missing data chunk"))
}

pub fn format<R: Read + Seek>(
    reader: &WavReader<R>,
    data: u64,
) -> Result<(SampleFormat, usize, u16)> {
    let fmt = &reader.params().fmt;
    let kind = reader.sample_format().ok_or_else(|| {
        Failure::new(
            "UNSUPPORTED_SAMPLE_FORMAT",
            "Unsupported PCM format",
            format!("Format tag {:#x}", fmt.format_code),
            "Export integer or IEEE float PCM WAV.",
        )
    })?;
    let (bytes, bits) = match kind {
        SampleFormat::U8 => (1, 8),
        SampleFormat::I16 => (2, 16),
        SampleFormat::I24_3 => (3, 24),
        SampleFormat::I24_4 => (4, 24),
        SampleFormat::I32 => (4, 32),
        SampleFormat::F32 => (4, 32),
        SampleFormat::F64 => (8, 64),
        _ => {
            return Err(Failure::new(
                "UNSUPPORTED_SAMPLE_FORMAT",
                "Unsupported PCM format",
                "Compressed or non-PCM format",
                "Export integer or IEEE float PCM WAV.",
            ));
        }
    };
    let frame = reader
        .channels()
        .checked_mul(bytes)
        .ok_or_else(|| invalid("Frame size overflow"))?;
    if frame == 0
        || reader.sample_rate() == 0
        || frame != usize::from(fmt.block_align)
        || (frame as u64) * (reader.sample_rate() as u64) != u64::from(fmt.byte_rate)
    {
        return Err(invalid(
            "Inconsistent channel count, sample rate or block alignment",
        ));
    }
    if !data.is_multiple_of(frame as u64) || data / (frame as u64) != reader.frames() as u64 {
        return Err(corrupt("Data size does not match whole frames"));
    }
    if let Some(mask) = reader.params().channel_mask()
        && mask != 0
        && mask.count_ones() as usize != reader.channels()
    {
        return Err(invalid("Channel mask does not match channel count"));
    }
    Ok((kind, bytes, bits))
}
