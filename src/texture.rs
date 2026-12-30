use image::{ImageResult, RgbImage};

use crate::{color::Color, perlin::Perlin, vec3::Point3};

#[derive(Debug, Clone)]
pub enum Texture {
    SolidColor {
        albedo: Color,
    },
    Checker {
        inv_scale: f32,
        even: Box<Texture>,
        odd: Box<Texture>,
    },
    Image {
        image: RgbImage,
    },
    Noise {
        noise: Box<Perlin>,
        scale: f32,
    },
}

impl Texture {
    pub fn checker_texture_color(scale: f32, color1: Color, color2: Color) -> Self {
        Self::checker_texture(
            scale,
            Box::new(Self::SolidColor { albedo: color1 }),
            Box::new(Self::SolidColor { albedo: color2 }),
        )
    }

    pub fn checker_texture(scale: f32, even: Box<Texture>, odd: Box<Texture>) -> Self {
        Self::Checker {
            inv_scale: 1.0 / scale,
            even,
            odd,
        }
    }

    pub fn image_texture(path: &str) -> ImageResult<Self> {
        Ok(Self::Image {
            image: image::open(path)?.to_rgb8(),
        })
    }

    pub fn perline_texture(scale: f32) -> Self {
        Self::Noise {
            noise: Perlin::new().into(),
            scale,
        }
    }

    pub fn value(&self, u: f32, v: f32, p: Point3) -> Color {
        match self {
            Self::SolidColor { albedo } => *albedo,
            Self::Checker {
                inv_scale,
                even,
                odd,
            } => {
                let x = (inv_scale * p.x()).floor() as i32;
                let y = (inv_scale * p.y()).floor() as i32;
                let z = (inv_scale * p.z()).floor() as i32;

                let is_even = (x + y + z) % 2 == 0;

                if is_even {
                    even.value(u, v, p)
                } else {
                    odd.value(u, v, p)
                }
            }
            Self::Image { image } => {
                let (w, h) = image.dimensions();

                let u_ = u.clamp(0.0, 1.0);
                let v_ = 1.0 - v.clamp(0.0, 1.0);

                let i = ((u_ * w as f32) as u32).min(w - 1);
                let j = ((v_ * h as f32) as u32).min(h - 1);

                let [r, g, b] = image
                    .get_pixel(i, j)
                    .0
                    .map(|pixel| ((pixel as f32) / 255.0).powf(2.2));

                Color::new(r, g, b)
            }
            Self::Noise { noise, scale } => {
                Color::new(0.5, 0.5, 0.5) * (1.0 + (noise.turb(p, 7) * 10.0 + p.z() * scale).sin())
            }
        }
    }
}
