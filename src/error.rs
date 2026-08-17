use image_lib::error::ImageError;
use std::io::{Error as IoError, ErrorKind};

#[derive(Debug, thiserror::Error)]
pub enum PixelError {
    #[error("image error {0}")]
    Image(#[from] ImageError),
    #[error("file {0} could not be extracted")]
    Io(#[from] IoError),
    #[error("could not obtain image buffer")]
    BufFail,
}

impl PixelError {
    pub(crate) fn io(part: &'static str) -> Self {
        Self::Io(IoError::new(ErrorKind::InvalidFilename, part))
    }

    pub(crate) fn buf() -> Self {
        Self::BufFail
    }
}
