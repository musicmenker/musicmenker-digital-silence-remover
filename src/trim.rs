use crate::{
    cli::Args,
    error::{Failure, Result},
};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::{BufReader, BufWriter},
    path::Path,
    time::Instant,
};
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
    let file = File::open(input).map_err(|e| Failure::io(e, false))?;
    let mut reader =
        hound::WavReader::new(BufReader::new(file)).map_err(|e| Failure::wav(e, false))?;
    let spec = reader.spec();
    if spec.sample_format != hound::SampleFormat::Int {
        return Err(Failure::new(
            "UNSUPPORTED_SAMPLE_FORMAT",
            "Floating-point PCM is unsupported",
            format!("Detected {}-bit float", spec.bits_per_sample),
            "Export integer PCM WAV.",
        ));
    }
    if !matches!(spec.bits_per_sample, 8 | 16 | 24 | 32)
        || spec.channels == 0
        || spec.sample_rate == 0
    {
        return Err(Failure::new(
            "UNSUPPORTED_BIT_DEPTH",
            "Unsupported WAV specification",
            format!(
                "{} bits, {} channels, {} Hz",
                spec.bits_per_sample, spec.channels, spec.sample_rate
            ),
            "Export 8/16/24/32-bit integer PCM with valid channels and rate.",
        ));
    }
    let full = 1u64 << (spec.bits_per_sample - 1);
    let threshold = a
        .threshold
        .map_or(0, |db| (full as f64 * 10f64.powf(db / 20.0)).floor() as u64);
    if a.threshold.is_some() && threshold == 0 {
        eprintln!("WARNING: Threshold resolves to zero; equivalent to exact silence removal.");
    }
    let channels = u64::from(spec.channels);
    let mut first = None;
    let mut last = 0;
    let mut count = 0u64;
    let mut frame_peak = 0u64;
    let mut peak = 0u64;
    for sample in reader.samples::<i32>() {
        let s = sample.map_err(|e| Failure::wav(e, false))?;
        frame_peak = frame_peak.max(u64::from(s.unsigned_abs()));
        count += 1;
        if count.is_multiple_of(channels) {
            let index = count / channels - 1;
            peak = peak.max(frame_peak);
            if frame_peak > threshold {
                first.get_or_insert(index);
                last = index;
            }
            frame_peak = 0;
        }
    }
    if !count.is_multiple_of(channels) || count / channels != u64::from(reader.duration()) {
        return Err(Failure::new(
            "CORRUPTED_PCM",
            "Incomplete PCM data",
            "Sample count does not match WAV header",
            "Restore or export the audio again.",
        ));
    }
    let total = count / channels;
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
            if peak == 0 {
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
        first.saturating_sub(a.keep(spec.sample_rate, true))
    };
    let right = if a.leading {
        0
    } else {
        trailing.saturating_sub(a.keep(spec.sample_rate, false))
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
            .seek(left as u32)
            .map_err(|e| Failure::io(e, false))?;
        let mut writer = hound::WavWriter::new(BufWriter::new(temp.as_file_mut()), spec)
            .map_err(|e| Failure::wav(e, true))?;
        let mut written = 0;
        for s in reader
            .samples::<i32>()
            .take((remaining * channels) as usize)
        {
            writer
                .write_sample(s.map_err(|e| Failure::wav(e, false))?)
                .map_err(|e| Failure::wav(e, true))?;
            written += 1;
        }
        if written != remaining * channels {
            return Err(Failure::new(
                "CORRUPTED_PCM",
                "Input ended during output",
                "PCM length changed",
                "Check the input and retry.",
            ));
        }
        writer.finalize().map_err(|e| Failure::wav(e, true))?;
        temp.as_file()
            .sync_all()
            .map_err(|e| Failure::io(e, true))?;
        temp.persist_noclobber(path)
            .map_err(|e| Failure::io(e.error, true))?;
        eprintln!("INFO: Saved {}", path.display());
    }
    let seconds = |n: u64| n as f64 / f64::from(spec.sample_rate);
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
        json!({"status":"success","input":input,"output":output,"analyze_only":a.analyze_only,"version":crate::VERSION,"sample_rate":spec.sample_rate,"channels":spec.channels,"bits_per_sample":spec.bits_per_sample,"sample_format":"integer","threshold_db":a.threshold,"effective_threshold":threshold,"input_frames":total,"output_frames":remaining,"input_duration_seconds":seconds(total),"output_duration_seconds":seconds(remaining),"leading_silence_frames":first,"trailing_silence_frames":trailing,"removed_leading_frames":if a.analyze_only {0}else{left},"removed_trailing_frames":if a.analyze_only {0}else{right},"removed_frames":if a.analyze_only {0}else{left+right},"removed_duration_seconds":if a.analyze_only {0.0}else{seconds(left+right)},"planned_removed_frames":left+right,"processing_seconds":start.elapsed().as_secs_f64()}),
    )
}
