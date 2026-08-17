use image_lib::buffer::EnumeratePixelsMut;
use image_lib::{Rgba, RgbaImage};
use rayon::prelude::*;

use crate::error::PixelError;
use crate::transform::{Rect, Transform};

/// A [`Transform`] of each pixel of an image.
pub trait PixelTransform {
    /// Apply the function on pixel `px` at coordinate (x, y).
    fn apply(
        &self,
        x: u32,
        y: u32,
        px: &mut Rgba<u8>,
    ) -> Result<(), PixelError>;
}

/// A [`Transform`] of each row of an image.
pub trait RowTransform {
    /// Apply the function on the `y`th row `row`.
    fn apply(
        &mut self,
        y: u32,
        row: EnumeratePixelsMut<'_, Rgba<u8>>,
    ) -> Result<(), PixelError>;
}

/// Transformer that operates on each pixel.
pub struct ForEachPixel<F> {
    f: Box<F>,
    rect: Rect,
}

impl<F: PixelTransform> ForEachPixel<F> {
    /// Create a new `ForEachPixel` transformer.
    pub fn new(f: F) -> Self {
        Self { f: Box::new(f), rect: Rect::default() }
    }

    /// Set boundaries for the transformation.
    pub fn with_rect(self, rect: Rect) -> Self {
        Self { rect, ..self }
    }
}

impl<F: PixelTransform + Send + Sync> Transform for ForEachPixel<F> {
    fn with_image(&mut self, image: Image) -> Result<Image, PixelError> {
        buf.par_enumerate_pixels_mut()
            .filter(|(x, y, _)| self.rect.contains_pixel(*x, *y))
            .try_for_each(|(x, y, px)| self.f.apply(x, y, px))
    }
}

/// Transformer that operates on each row.
pub struct ForEachRow<F> {
    f: F,
    rect: Rect,
}

impl<F: RowTransform> ForEachRow<F> {
    /// Create a new `ForEachRow` transformer.
    pub fn new(f: F) -> Self {
        Self { f, rect: Rect::default() }
    }

    /// Set boundaries for the transformation.
    pub fn with_rect(self, rect: Rect) -> Self {
        Self { rect, ..self }
    }
}

impl<F: RowTransform> Transform for ForEachRow<F> {
    fn with_buf(&mut self, buf: &mut RgbaImage) -> Result<(), PixelError> {
        buf.enumerate_rows_mut()
            .filter(|(y, _)| self.rect.contains_row(*y))
            .try_for_each(|(y, rx)| self.f.apply(y, rx))
    }
}
