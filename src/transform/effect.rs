use std::sync::Arc;

use crate::image::Image;

/// A pre-processing global effect on the image.
pub trait Effect {
    /// Apply the effect.
    fn apply(&self, image: Image) -> Image;
}

/// A collection of `Effect`s.
pub struct Effects(Vec<Arc<dyn Effect>>);

impl Effects {
    /// New `Effects`.
    pub fn new(
        blur: Option<f32>,
        brighten: Option<i32>,
        huerotate: Option<i32>,
        kernel: Option<Vec<f32>>,
    ) -> Self {
        Self(vec![
            Arc::new(Blur(blur)),
            Arc::new(Brighten(brighten)),
            Arc::new(Huerotate(huerotate)),
            Arc::new(Kernel(kernel)),
        ])
    }
}

impl Effect for Effects {
    fn apply(&self, image: Image) -> Image {
        self.0.iter().fold(image, |acc, effect| effect.apply(acc))
    }
}

#[derive(Clone, Copy, Default)]
struct Blur(Option<f32>);

impl Effect for Blur {
    fn apply(&self, image: Image) -> Image {
        let Blur(Some(sigma)) = self else {
            return image;
        };
        image.blur(*sigma)
    }
}

#[derive(Clone, Copy, Default)]
struct Brighten(Option<i32>);

impl Effect for Brighten {
    fn apply(&self, image: Image) -> Image {
        let Brighten(Some(value)) = self else {
            return image;
        };
        image.brighten(*value)
    }
}

#[derive(Clone, Copy, Default)]
struct Huerotate(Option<i32>);

impl Effect for Huerotate {
    fn apply(&self, image: Image) -> Image {
        let Huerotate(Some(value)) = self else {
            return image;
        };
        image.huerotate(*value)
    }
}

#[derive(Clone, Default)]
struct Kernel(Option<Vec<f32>>);

impl Effect for Kernel {
    fn apply(&self, image: Image) -> Image {
        let Kernel(Some(kernel)) = self else {
            return image;
        };
        image.with_kernel(kernel)
    }
}
