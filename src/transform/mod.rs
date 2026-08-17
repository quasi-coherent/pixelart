use crate::error::PixelError;
use crate::image::Image;

mod effect;
pub use effect::{Effect, Effects};

// mod for_each;
// pub use for_each::{ForEachPixel, ForEachRow, PixelTransform, RowTransform};

mod row_swap;
pub use row_swap::RowSwap;

/// Transform the image buffer in-place.
pub trait Transform {
    /// Apply the transformation, returning an error if unsuccessful.
    fn with_image(&mut self, image: Image) -> Result<Image, PixelError>;
}

/// An image transformer.
pub struct Transformer {
    inner: Box<dyn Transform + Send + Sync>,
}

impl Transformer {
    /// New image transformer.
    pub fn new<T: Transform + Send + Sync + 'static>(inner: T) -> Self {
        Self { inner: Box::new(inner) }
    }
}

impl Transform for Transformer {
    fn with_image(&mut self, image: Image) -> Result<Image, PixelError> {
        self.inner.with_image(image)
    }
}

/// Region to apply effects over.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub(crate) xmin: Option<u32>,
    pub(crate) xmax: Option<u32>,
    pub(crate) ymin: Option<u32>,
    pub(crate) ymax: Option<u32>,
}

impl Rect {
    /// Whether the given y-coordinate is in the rectangle.
    pub fn contains_row(&self, y: u32) -> bool {
        self.ymin.is_none_or(|yy| y >= yy) && self.ymax.is_none_or(|yy| y <= yy)
    }

    /// Whether the given (x, y)-coordinate is in the rectangle.
    pub fn contains_pixel(&self, x: u32, y: u32) -> bool {
        self.contains_row(y)
            && self.xmin.is_none_or(|xx| x >= xx)
            && self.xmax.is_none_or(|xx| x <= xx)
    }

    /// Min x-coordinate.
    pub fn xmin(self, x: u32) -> Self {
        Self { xmin: Some(x), ..self }
    }

    /// Max x-coordinate.
    pub fn xmax(self, x: u32) -> Self {
        Self { xmax: Some(x), ..self }
    }

    /// Min y-coordinate.
    pub fn ymin(self, y: u32) -> Self {
        Self { ymin: Some(y), ..self }
    }

    /// Max y-coordinate.
    pub fn ymax(self, y: u32) -> Self {
        Self { ymax: Some(y), ..self }
    }
}
