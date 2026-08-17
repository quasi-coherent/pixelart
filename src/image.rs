use image_lib::{RgbaImage, Rgba};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::error::PixelError;

// pub struct ImageBuf {
//     buf: RgbaImage,
// }

// impl ImageBuf {
//     fn asdf<F>(&self, f: F) -> RgbaImage
//     where
//         F: Fn(u32, u32, &Rgba<u8>) -> Rgba<u8> + Send + Sync,
//     {
//         let (width, height) = self.buf.dimensions();
//         image_lib::ImageBuffer::from_par_fn(width, height, |x, y| {
//             let px = self.buf.get_pixel(x, y);
//             f(x, y, px)
//         })
//     }
// }

/// An image.
pub struct Image {
    buf: image_lib::DynamicImage,
    prop: ImageProps,
}

impl Image {
    /// Read an `Image` from a filepath.
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, PixelError> {
        let loc = ImageLoc::new(&path)?;
        let reader = image_lib::ImageReader::open(path)?;
        let format = reader.format().ok_or(PixelError::io("image format"))?;

        let mut decoder = reader.into_decoder()?;
        let prop = ImageProps::new(&mut decoder, format, loc)?;
        let mut buf = image_lib::DynamicImage::from_decoder(decoder)?;
        buf.apply_orientation(prop.orientation);

        Ok(Self { buf, prop })
    }

    /// Write the image to a file at the given path.
    pub fn write_to<P: AsRef<Path>>(&self, path: P) -> Result<(), PixelError> {
        self.buf.save(path).map_err(PixelError::from)
    }

    /// Write the image to the default name and location.
    pub fn write(&self) -> Result<(), PixelError> {
        let path = self.prop.loc.default_outpath();
        self.write_to(path)
    }

    /// Return a mutable buffer of the image's pixels.
    pub fn as_buf_mut(&mut self) -> Option<&mut RgbaImage> {
        self.buf.as_mut_rgba8()
    }

    /// Get the (width, height) of the input image.
    pub fn dim(&self) -> (u32, u32) {
        (self.prop.width, self.prop.height)
    }

    pub(crate) fn blur(self, sigma: f32) -> Self {
        Self { buf: self.buf.blur(sigma), ..self }
    }

    pub(crate) fn brighten(self, value: i32) -> Self {
        Self { buf: self.buf.brighten(value), ..self }
    }

    pub(crate) fn huerotate(self, value: i32) -> Self {
        Self { buf: self.buf.huerotate(value), ..self }
    }

    pub(crate) fn with_kernel(self, kernel: &[f32]) -> Self {
        Self { buf: self.buf.filter3x3(kernel), ..self }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ImageProps {
    color_type: image_lib::ColorType,
    width: u32,
    height: u32,
    orientation: image_lib::metadata::Orientation,
    format: image_lib::ImageFormat,
    loc: ImageLoc,
}

impl ImageProps {
    fn new<I: image_lib::ImageDecoder>(
        decoder: &mut I,
        format: image_lib::ImageFormat,
        loc: ImageLoc,
    ) -> Result<Self, PixelError> {
        let color_type = decoder.color_type();
        let (width, height) = decoder.dimensions();
        let orientation = decoder.orientation()?;
        Ok(Self { color_type, width, height, orientation, format, loc })
    }
}

#[derive(Clone, Debug)]
struct ImageLoc {
    parent: PathBuf,
    filestem: String,
    extension: String,
}

impl ImageLoc {
    fn new<P: AsRef<Path>>(path: &P) -> Result<Self, PixelError> {
        let p = path.as_ref();
        p.parent().ok_or_else(|| PixelError::io("parent directory")).and_then(
            |parent| {
                let s = p
                    .file_stem()
                    .and_then(OsStr::to_str)
                    .ok_or(PixelError::io("stem"))?;
                let x = p
                    .extension()
                    .and_then(OsStr::to_str)
                    .ok_or(PixelError::io("extension"))?;
                Ok(Self {
                    parent: parent.to_path_buf(),
                    filestem: s.into(),
                    extension: x.into(),
                })
            },
        )
    }

    fn default_outpath(&self) -> PathBuf {
        let filename = format!("{}.out", &self.filestem);
        self.parent.with_file_name(&filename).with_extension(&self.extension)
    }
}
