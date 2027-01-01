use crate::wav::{check_bounds, corrupt, format};
use crate::{
    cli::Args,
    error::{Failure, Result},
};
use serde_json::{Value, json};
use std::io::Write;
use std::{
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
    time::Instant,
};
use waveadapter::{Fact, SampleFormat, WavReader, WavWriter};
const BUFFER_BYTES: usize = 64 * 1024;
pub fn process(input: &Path, output: Option<&Path>, a: &Args) -> Result<Value> {
    let start = Instant::now();
    let meta = std::fs::metadata(input).map_err(|e| Failure::io(e, false))?;
    if !meta.is_file() {
        return Err(Failure::new(
            "INPUT_NOT_FILE",
            "Input is not a regular file",
            "A non-regular file was specified",
            "Select a WAV file.",
        ));
    }
    if meta.len() == 0 {
        return Err(Failure::new(
            "INPUT_EMPTY",
            "Input is empty",
            "File contains zero bytes",
            "Export a valid PCM WAV file.",
        ));
    }
    let mut file = BufReader::new(File::open(input).map_err(|e| Failure::io(e, false))?);
    let data = check_bounds(&mut file, meta.len())?;
    let mut reader = WavReader::new(file).map_err(|e| Failure::wav(e, false))?;
    let (kind, bytes, bits) = format(&reader, data)?;
    let channels = reader.channels();
    let rate = reader.sample_rate() as u32;
    let frame_bytes = channels * bytes;
    let block = (BUFFER_BYTES / frame_bytes).max(1);
    let floating = matches!(kind, SampleFormat::F32 | SampleFormat::F64);
    let amplitude = a.threshold.map_or(0.0, |db| 10f64.powf(db / 20.0));
    let integer_threshold = if floating {
        0
    } else {
        ((1u64 << (bits - 1)) as f64 * amplitude).floor() as u64
    };
    let threshold = if floating {
        json!(amplitude)
    } else {
        json!(integer_threshold)
    };
    if a.threshold.is_some() && (amplitude == 0.0 || !floating && integer_threshold == 0) {
        eprintln!("WARNING: Threshold resolves to zero; equivalent to exact silence removal.");
    }
    let total = reader.frames() as u64;
    let mut first = None;
    let mut last = 0;
    let mut count = 0u64;
    let mut peak = 0.0f64;
    let mut buf = Vec::with_capacity(block * frame_bytes);
    while count < total {
        let want = block.min((total - count) as usize);
        buf.clear();
        let got = reader
            .read_raw_interleaved(want, &mut buf)
            .map_err(|e| Failure::wav(e, false))?;
        if got != want || buf.len() != got * frame_bytes {
            return Err(corrupt("Incomplete PCM block"));
        }
        for frame in buf.chunks_exact(frame_bytes) {
            let mut silent = true;
            for (channel, sample) in frame.chunks_exact(bytes).enumerate() {
                let (magnitude, zero) = match kind {
                    SampleFormat::F32 => {
                        let b = u32::from_le_bytes(sample.try_into().unwrap()) & 0x7fff_ffff;
                        if b >= 0x7f80_0000 {
                            return Err(corrupt(format!(
                                "Non-finite Float32 at frame {count}, channel {}",
                                channel + 1
                            )));
                        }
                        (f32::from_bits(b) as f64, b == 0)
                    }
                    SampleFormat::F64 => {
                        let b =
                            u64::from_le_bytes(sample.try_into().unwrap()) & 0x7fff_ffff_ffff_ffff;
                        if b >= 0x7ff0_0000_0000_0000 {
                            return Err(corrupt(format!(
                                "Non-finite Float64 at frame {count}, channel {}",
                                channel + 1
                            )));
                        }
                        (f64::from_bits(b), b == 0)
                    }
                    _ => {
                        let n = match kind {
                            SampleFormat::U8 => i32::from(sample[0]) - 128,
                            SampleFormat::I16 => {
                                i32::from(i16::from_le_bytes(sample.try_into().unwrap()))
                            }
                            SampleFormat::I24_3 => {
                                i32::from_le_bytes([0, sample[0], sample[1], sample[2]]) >> 8
                            }
                            SampleFormat::I24_4 => {
                                i32::from_le_bytes(sample.try_into().unwrap()) >> 8
                            }
                            SampleFormat::I32 => i32::from_le_bytes(sample.try_into().unwrap()),
                            _ => unreachable!(),
                        };
                        (f64::from(n.unsigned_abs()), n == 0)
                    }
                };
                peak = peak.max(magnitude);
                silent &= if a.threshold.is_none() || floating && amplitude == 0.0 {
                    zero
                } else if floating {
                    magnitude <= amplitude
                } else {
                    magnitude <= integer_threshold as f64
                };
            }
            if !silent {
                first.get_or_insert(count);
                last = count;
            }
            count += 1;
        }
    }
    if total == 0 {
        return Err(Failure::new(
            "NO_AUDIO_FRAMES",
            "No audio frames",
            "PCM data is empty",
            "Export a WAV containing audio.",
        ));
    }
    let first = first.ok_or_else(|| {
        Failure::new(
            "ALL_SILENT",
            "All frames meet the silence criterion",
            format!("{total} frames; peak amplitude {peak}; threshold {threshold}"),
            if peak == 0.0 {
                "Check the original audio source."
            } else {
                "Choose a lower dBFS threshold or use mm-silence-trim."
            },
        )
    })?;
    let trailing = total - last - 1;
    let left = if a.trailing {
        0
    } else {
        first.saturating_sub(a.keep(rate, true))
    };
    let right = if a.leading {
        0
    } else {
        trailing.saturating_sub(a.keep(rate, false))
    };
    let remaining = total - left - right;
    if left + right == 0 {
        eprintln!("INFO: No removable silence found.");
    }
    if let Some(path) = output {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| Failure::io(e, true))?;
        reader
            .seek_to_frame(left as usize)
            .map_err(|e| Failure::wav(e, false))?;
        let mut writer = WavWriter::builder(reader.params().fmt.clone())
            .map_err(|e| Failure::wav(e, true))?
            .fact(Fact::Auto)
            .open(BufWriter::new(temp.as_file_mut()))
            .map_err(|e| Failure::wav(e, true))?;
        let mut written = 0u64;
        while written < remaining {
            let want = block.min((remaining - written) as usize);
            buf.clear();
            let got = reader
                .read_raw_interleaved(want, &mut buf)
                .map_err(|e| Failure::wav(e, false))?;
            if got != want || buf.len() != got * frame_bytes {
                return Err(corrupt("Input ended during output"));
            }
            writer
                .write_raw_interleaved(&buf)
                .map_err(|e| Failure::wav(e, true))?;
            written += got as u64;
        }
        writer
            .finalize()
            .map_err(|e| Failure::wav(e, true))?
            .flush()
            .map_err(|e| Failure::io(e, true))?;
        temp.as_file()
            .sync_all()
            .map_err(|e| Failure::io(e, true))?;
        temp.persist_noclobber(path)
            .map_err(|e| Failure::io(e.error, true))?;
        eprintln!("INFO: Saved {}", path.display());
    }
    let seconds = |n: u64| n as f64 / f64::from(rate);
    eprintln!(
        "INFO: {} {:.6}s leading and {:.6}s trailing silence.",
        if a.analyze_only {
            "Would remove"
        } else {
            "Removed"
        },
        seconds(left),
        seconds(right)
    );
    Ok(
        json!({"status":"success","input":input,"output":output,"analyze_only":a.analyze_only,"version":crate::VERSION,"sample_rate":rate,"channels":channels,"bits_per_sample":bits,"sample_format":if floating {"float"} else {"integer"},"threshold_db":a.threshold,"effective_threshold":threshold,"input_frames":total,"output_frames":remaining,"input_duration_seconds":seconds(total),"output_duration_seconds":seconds(remaining),"leading_silence_frames":first,"trailing_silence_frames":trailing,"removed_leading_frames":if a.analyze_only {0}else{left},"removed_trailing_frames":if a.analyze_only {0}else{right},"removed_frames":if a.analyze_only {0}else{left+right},"removed_duration_seconds":if a.analyze_only {0.0}else{seconds(left+right)},"planned_removed_frames":left+right,"processing_seconds":start.elapsed().as_secs_f64()}),
    )
}
