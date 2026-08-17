use image_lib::buffer::EnumeratePixelsMut;
use image_lib::{Rgba, RgbaImage};
use std::collections::HashMap;

use crate::error::PixelError;
use crate::image::Image;
use crate::transform::{Rect, RowTransform};

pub struct RowSwap {
    image: Image,
    swap: HashMap<u32, u32>,
    xmin: u32,
    xmax: u32,
}

impl RowSwap {
    /// New `RowSwap` transform.
    pub fn new(image: Image, rect: Rect, p: f64) -> Self {
        let (width, height) = image.dim();
        let xmin = rect.xmin.unwrap_or_default();
        let xmax = rect.xmax.map(|x| x.max(width)).unwrap_or(width);
        let ymin = rect.ymin.unwrap_or_default();
        let ymax = rect.ymax.map(|y| y.max(height)).unwrap_or(height);
        let swap = (ymin..=ymax).fold(HashMap::new(), |mut acc, y| {
            if rand::random_bool(p) {
                let yy = rand::random_range(ymin..=ymax);
                acc.insert(y, yy);
            }
            acc
        });
        Self { image, swap, xmin, xmax }
    }
}

impl RowTransform for RowSwap<'_> {
    fn apply(
        &mut self,
        y: u32,
        row: EnumeratePixelsMut<'_, Rgba<u8>>,
    ) -> Result<(), PixelError> {
        let Some(y2) = self.swap.get(&y) else {
            return Ok(());
        };
        row.for_each(|(x, _, px1)| {
            if self.xmin <= x && x <= self.xmax {
                let px2 = self.buf.get_pixel_mut(x, *y2);
                std::mem::swap(px1, px2);
            }
        });
        Ok(())
    }
}
