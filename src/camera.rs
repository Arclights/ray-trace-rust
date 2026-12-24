use std::time::Instant;

use crate::color::Color;
use crate::hittable::Hittable;
use crate::interval::Interval;
use crate::utils::{degrees_to_radians, random_float};
use crate::{Point3, Ray, Vec3};

pub struct Camera {
    image_height: i32,
    image_width: i32,
    center: Point3,
    pixel100_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    samples_per_pixel: i32,
    pixel_sample_scale: f32,
    max_depth: i32,
    defocus_angle: f32,
    defocus_dist_u: Vec3,
    defocus_dist_v: Vec3,
}

pub struct CameraParams {
    pub aspect_ratio: f32,
    pub image_width: i32,
    pub samples_per_pixel: i32,
    pub max_depth: i32,
    pub vertical_fov: f32,
    pub look_from: Point3,
    pub look_at: Point3,
    pub view_up: Vec3,
    pub defocus_angle: f32,
    pub focus_dist: f32,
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
        }: CameraParams,
    ) -> Camera {
        let image_height_tmp = ((image_width as f32) / aspect_ratio) as i32;
        let image_height = if image_height_tmp < 1 {
            1
        } else {
            image_height_tmp
        };

        let pixel_sample_scale = 1.0 / samples_per_pixel as f32;

        let center = look_from;

        // Determine viewport dimensions.
        let theta = degrees_to_radians(vertical_fov);
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * focus_dist;
        let viewport_width = viewport_height * aspect_ratio;

        // Calculate the u,v,w unit basis vectors for the camera coordinate frame.
        let w = (look_from - look_at).unit_vector();
        let u = view_up.cross(&w).unit_vector();
        let v = w.cross(&u);

        // Calculate the vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = -u * viewport_width;
        let viewport_v = -v * viewport_height;

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        let pixel_delta_u = viewport_u / (image_width as f32);
        let pixel_delta_v = viewport_v / (image_height as f32);

        // Calculate the location of the upper left pixel.
        let viewport_upper_left = center - (w * focus_dist) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel100_loc = viewport_upper_left + (pixel_delta_u + pixel_delta_v) * 0.5;

        // Calculate the camera defocus disk basis vectors.
        let defocus_radius = focus_dist * degrees_to_radians(defocus_angle / 2.0).tan();
        let defocus_disk_u = u * defocus_radius;
        let defocus_disk_v = v * defocus_radius;

        Camera {
            image_height: image_height,
            image_width: image_width,
            center: center,
            pixel100_loc: pixel100_loc,
            pixel_delta_u: pixel_delta_u,
            pixel_delta_v: pixel_delta_v,
            samples_per_pixel: samples_per_pixel,
            pixel_sample_scale: pixel_sample_scale,
            max_depth: max_depth,
            defocus_angle: defocus_angle,
            defocus_dist_u: defocus_disk_u,
            defocus_dist_v: defocus_disk_v,
        }
    }

    pub fn render<H: Hittable>(&self, world: &H) {
        println!("P3");
        println!("{} {}", self.image_width, self.image_height);
        println!("255");

        let start = Instant::now();

        for j in 0..self.image_height {
            eprint!("\rScanlines remaining: {} ", self.image_height - j);
            for i in 0..self.image_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                for _ in 0..self.samples_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += self.ray_color(&r, self.max_depth, world);
                }

                pixel_color = pixel_color * self.pixel_sample_scale;
                pixel_color.write_color();
            }
        }

        let elapsed_time = start.elapsed();

        eprintln!("\nDone!");
        eprintln!("Took {}s", elapsed_time.as_secs())
    }

    fn defocus_disk_sample(&self) -> Point3 {
        let p = Vec3::random_in_unit_disc();
        self.center + (self.defocus_dist_u * p.x()) + (self.defocus_dist_v * p.y())
    }

    fn ray_color<H: Hittable>(&self, ray: &Ray, depth: i32, world: &H) -> Color {
        if depth <= 0 {
            return Color::origin();
        }

        world
            .hit(ray, Interval::new(0.001, f32::MAX))
            .map(|rec| {
                rec.material
                    .scatter(ray, &rec)
                    .map(|(scattered, attenuation)| {
                        self.ray_color(&scattered, depth - 1, world) * attenuation
                    })
                    .unwrap_or(Color::origin())
            })
            .unwrap_or_else(|| {
                let unit_direction = ray.dir.unit_vector();
                let a = (unit_direction.y() + 1.0) * 0.5;
                Color::new(1.0, 1.0, 1.0) * (1.0 - a) + Color::new(0.5, 0.7, 1.0) * a
            })
    }

    fn get_ray(&self, i: i32, j: i32) -> Ray {
        // Construct a camera ray originating from the defocus disk and directed at a randomly
        // sampled point around the pixel location i, j.

        let offset = self.sample_square();
        let pixel_sample = self.pixel100_loc
            + self.pixel_delta_u * (i as f32 + offset.x())
            + self.pixel_delta_v * (j as f32 + offset.y());

        let ray_origin = if self.defocus_angle <= 0.0 {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    fn sample_square(&self) -> Vec3 {
        Vec3::new(random_float() - 0.5, random_float() - 0.5, 0.0)
    }
}
