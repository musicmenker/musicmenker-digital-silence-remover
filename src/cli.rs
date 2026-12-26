use clap::Parser;
use std::path::PathBuf;
#[derive(Parser, Debug)]
#[command(
    version = "1.0.0.0",
    about = "Trim only leading/trailing WAV silence. General metadata is not preserved."
)]
pub struct Args {
    #[arg(required = true)]
    pub inputs: Vec<PathBuf>,
    #[arg(short, long, conflicts_with = "analyze_only")]
    pub output: Option<PathBuf>,
    #[arg(short='t', long, allow_negative_numbers=true, value_parser=parse_db)]
    pub threshold: Option<f64>,
    #[arg(long, conflicts_with = "trailing")]
    pub leading: bool,
    #[arg(long)]
    pub trailing: bool,
    #[arg(long, conflicts_with_all=["keep_frames","keep_leading_ms","keep_trailing_ms","keep_leading_frames","keep_trailing_frames"])]
    pub keep_ms: Option<u64>,
    #[arg(long, conflicts_with_all=["keep_leading_ms","keep_trailing_ms","keep_leading_frames","keep_trailing_frames"])]
    pub keep_frames: Option<u64>,
    #[arg(long, conflicts_with = "keep_leading_frames")]
    pub keep_leading_ms: Option<u64>,
    #[arg(long, conflicts_with = "keep_trailing_frames")]
    pub keep_trailing_ms: Option<u64>,
    #[arg(long)]
    pub keep_leading_frames: Option<u64>,
    #[arg(long)]
    pub keep_trailing_frames: Option<u64>,
    #[arg(long)]
    pub analyze_only: bool,
    #[arg(long)]
    pub report: Option<PathBuf>,
}
fn parse_db(s: &str) -> Result<f64, String> {
    let v: f64 = s
        .parse()
        .map_err(|_| "Specify a finite dBFS number, e.g. -80")?;
    if v.is_finite() && v <= 0.0 {
        Ok(v)
    } else {
        Err("Threshold must be finite and <= 0 dBFS; use e.g. -80".into())
    }
}
impl Args {
    pub fn keep(&self, rate: u32, leading: bool) -> u64 {
        let frames = self.keep_frames.or(if leading {
            self.keep_leading_frames
        } else {
            self.keep_trailing_frames
        });
        let ms = self
            .keep_ms
            .or(if leading {
                self.keep_leading_ms
            } else {
                self.keep_trailing_ms
            })
            .unwrap_or(0);
        frames.unwrap_or_else(|| {
            ((u128::from(ms) * u128::from(rate)).div_ceil(1000)).min(u128::from(u64::MAX)) as u64
        })
    }
}
