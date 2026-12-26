use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub cause: String,
    pub solution: String,
}
pub type Result<T> = std::result::Result<T, Failure>;
impl Failure {
    pub fn new(
        code: &'static str,
        message: impl Into<String>,
        cause: impl Into<String>,
        solution: impl Into<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            cause: cause.into(),
            solution: solution.into(),
        }
    }
    pub fn io(e: std::io::Error, writing: bool) -> Self {
        use std::io::ErrorKind::*;
        let (code, solution) = match e.kind() {
            NotFound if writing => (
                "OUTPUT_DIRECTORY_NOT_FOUND",
                "Create the destination directory or select an existing directory.",
            ),
            NotFound => ("INPUT_NOT_FOUND", "Check the input filename and path."),
            PermissionDenied => (
                if writing {
                    "OUTPUT_PERMISSION_DENIED"
                } else {
                    "INPUT_PERMISSION_DENIED"
                },
                "Check permissions or select an accessible path.",
            ),
            AlreadyExists => (
                "OUTPUT_EXISTS",
                "Choose a different output or report path; existing files are protected.",
            ),
            StorageFull => (
                "DISK_FULL",
                "Free disk space or select another destination.",
            ),
            ReadOnlyFilesystem => ("READ_ONLY_FILESYSTEM", "Select a writable filesystem."),
            _ => (
                if writing {
                    "WRITE_FAILED"
                } else {
                    "READ_FAILED"
                },
                "Check the storage device, path and permissions, then retry.",
            ),
        };
        Self::new(
            code,
            if writing {
                "Cannot write file"
            } else {
                "Cannot read file"
            },
            e.to_string(),
            solution,
        )
    }
    pub fn wav(e: hound::Error, writing: bool) -> Self {
        match e {
            hound::Error::IoError(e) => Self::io(e, writing),
            other => Self::new(
                if writing {
                    "WRITE_FAILED"
                } else {
                    "INVALID_WAV"
                },
                "WAV processing failed",
                other.to_string(),
                "Check the file or export it again as 8/16/24/32-bit integer PCM WAV.",
            ),
        }
    }
}
