//! # pixelart
//!
//! CLI for applying pixel-level transformations to an image and saving whatever
//! the result turns out to be.
mod cli;
mod error;

mod image;
pub use image::Image;

pub mod transform;
#[doc(inline)]
pub use transform::{Transform, Transformer};
