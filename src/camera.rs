use std::time::Instant;

use crate::color::Color;
use crate::hittable::Hittable;
use crate::image::Image;
use crate::interval::Interval;
use crate::utils::random_float;
use crate::{Point3, Ray, Vec3};

pub struct Camera {
    image_height: usize,
    image_width: usize,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    samples_per_pixel: usize,
    pixel_sample_scale: f32,
    max_depth: i32,
    defocus_angle: f32,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
    background: Color,
}

pub struct CameraParams {
    pub aspect_ratio: f32,
    pub image_width: usize,
    pub samples_per_pixel: usize,
    pub max_depth: i32,
    pub vertical_fov: f32,
    pub look_from: Point3,
    pub look_at: Point3,
    pub view_up: Vec3,
    pub defocus_angle: f32,
    pub focus_dist: f32,
    pub background: Color,
}

impl Camera {
    pub fn new(
        CameraParams {
            aspect_ratio,
            image_width,
            samples_per_pixel,
            max_depth,
            vertical_fov,
            look_from,
            look_at,
            view_up,
            defocus_angle,
            focus_dist,
            background,
        }: CameraParams,
    ) -> Camera {
        let image_height = ((image_width as f32) / aspect_ratio).max(1.0) as usize;

        let pixel_sample_scale = 1.0 / samples_per_pixel as f32;

        let center = look_from;

        // Determine viewport dimensions.
        let theta = vertical_fov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * focus_dist;
        let viewport_width = viewport_height * aspect_ratio;

        // Calculate the u,v,w unit basis vectors for the camera coordinate frame.
        let w = (look_from - look_at).unit_vector();
        let u = view_up.cross(w).unit_vector();
        let v = w.cross(u);

        // Calculate the vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = u * viewport_width;
        let viewport_v = -v * viewport_height;

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        let pixel_delta_u = viewport_u / (image_width as f32);
        let pixel_delta_v = viewport_v / (image_height as f32);

        // Calculate the location of the upper left pixel.
        let viewport_upper_left = center - (w * focus_dist) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + (pixel_delta_u + pixel_delta_v) * 0.5;

        // Calculate the camera defocus disk basis vectors.
        let defocus_radius = focus_dist * (defocus_angle / 2.0).to_radians().tan();
        let defocus_disk_u = u * defocus_radius;
        let defocus_disk_v = v * defocus_radius;

        Camera {
            image_height,
            image_width,
            center,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
            samples_per_pixel,
            pixel_sample_scale,
            max_depth,
            defocus_angle,
            defocus_disk_u,
            defocus_disk_v,
            background,
        }
    }

    pub fn render<H: Hittable>(&self, world: &H) -> Image {
        let start = Instant::now();

        let pixels = (0..self.image_height)
            .flat_map(|j| {
                eprint!("\rScanlines remaining: {} ", self.image_height - j);
                (0..self.image_width).map(move |i| {
                    let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                    for _ in 0..self.samples_per_pixel {
                        let r = self.ray_for_pixel(i, j);
                        pixel_color += self.ray_color(&r, self.max_depth, world);
                    }

                    pixel_color *= self.pixel_sample_scale;
                    pixel_color
                })
            })
            .collect();

        let elapsed_time = start.elapsed();

        eprintln!("\nDone!");
        eprintln!("Took {:.2?}s", elapsed_time);

        Image {
            width: self.image_width,
            height: self.image_height,
            pixels,
        }
    }

    fn defocus_disk_sample(&self) -> Point3 {
        let p = Vec3::random_in_unit_disc();
        self.center + (self.defocus_disk_u * p.x()) + (self.defocus_disk_v * p.y())
    }

    fn ray_color<H: Hittable>(&self, ray: &Ray, depth: i32, world: &H) -> Color {
        if depth <= 0 {
            return Color::ZERO;
        }

        let Some(rec) = world.hit(ray, Interval::new(0.001, f32::INFINITY)) else {
            return self.background;
        };

        let color_from_emission = rec.material.emitted(rec.u, rec.v, rec.p);

        match rec.material.scatter(ray, &rec) {
            Some((scattered, attenuation)) => {
                let color_from_scatter = self.ray_color(&scattered, depth - 1, world) * attenuation;
                color_from_emission + color_from_scatter
            }
            None => color_from_emission,
        }
    }

    fn sky_color(ray: &Ray) -> Color {
        let unit_direction = ray.dir.unit_vector();
        let a = (unit_direction.y() + 1.0) * 0.5;
        Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
    }

    fn ray_for_pixel(&self, i: usize, j: usize) -> Ray {
        // Construct a camera ray originating from the defocus disk and directed at a randomly
        // sampled point around the pixel location i, j.

        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + self.pixel_delta_u * (i as f32 + offset.x())
            + self.pixel_delta_v * (j as f32 + offset.y());

        let ray_origin = if self.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;
        let ray_time = random_float();

        Ray::new(ray_origin, ray_direction, ray_time)
    }

    fn sample_square(&self) -> Vec3 {
        Vec3::new(random_float() - 0.5, random_float() - 0.5, 0.0)
    }
}
