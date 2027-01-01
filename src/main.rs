use std::fs::File;
use std::io::{BufWriter, Write};

use ::image::ImageResult;

use crate::bvh_node::BVHNode;
use crate::camera::{Camera, CameraParams};
use crate::color::Color;
use crate::constant_medium::ConstantMedium;
use crate::hittable::Hittable;
use crate::hittable_list::HittableList;
use crate::image::Image;
use crate::material::Material::{self, Dielectric, Metal};
use crate::quad::Quad;
use crate::ray::Ray;
use crate::shape::Shape;
use crate::sphere::Sphere;
use crate::texture::Texture::{self};
use crate::translate::{RotateY, Translate};
use crate::utils::{random_float, random_float_range};
use crate::vec3::{Point3, Vec3};

mod aabb;
mod bvh_node;
mod camera;
mod color;
mod constant_medium;
mod hittable;
mod hittable_list;
mod image;
mod interval;
mod material;
mod perlin;
mod quad;
mod ray;
mod shape;
mod sphere;
mod texture;
mod translate;
mod utils;
mod vec3;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = match std::env::args().nth(1).as_deref() {
        Some("sample") => render(setup_sample_scene()),
        Some("bouncing") => render(bouncing_spheres()),
        Some("checkered") => render(checkered_spheres()),
        Some("earth") => render(earth()?),
        Some("perlin") => render(perlin_spheres()),
        Some("quad") => render(quads()),
        Some("light") => render(simple_light()),
        Some("cornell") => render(cornell_box()),
        Some("smoke") => render(cornell_smoke()),
        other => return Err(format!("unknown scene {other:?}").into()),
    };

    write_to_ppm_file(image)?;
    Ok(())
}

fn render<H: Hittable>((world, camera): (H, Camera)) -> Image {
    camera.render(&world)
}

fn write_to_ppm_file(
    Image {
        width,
        height,
        pixels,
    }: Image,
) -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create("image.ppm")?);
    writeln!(out, "P3\n{width} {height}\n255")?;

    for pixel in pixels {
        writeln!(out, "{}", pixel.to_ppm())?
    }
    out.flush()
}

fn setup_sample_scene() -> (HittableList<Sphere>, Camera) {
    let material_ground = Material::lambertian_from_color(Color::new(0.8, 0.8, 0.0));
    let material_center = Material::lambertian_from_color(Color::new(0.1, 0.2, 0.5));
    let material_left = Dielectric {
        refraction_index: 1.5,
    };
    let material_bubble = Dielectric {
        refraction_index: 1.0 / 1.5,
    };
    let material_right = Metal {
        albedo: Color::new(0.8, 0.6, 0.2),
        fuzz: 1.0,
    };
    let world: HittableList<Sphere> = HittableList::new()
        .add(Sphere::new(
            Point3::new(0.0, -100.5, -1.0),
            100.0,
            material_ground,
        ))
        .add(Sphere::new(
            Point3::new(0.0, 0.0, -1.2),
            0.5,
            material_center,
        ))
        .add(Sphere::new(
            Point3::new(-1.0, 0.0, -1.0),
            0.5,
            material_left,
        ))
        .add(Sphere::new(
            Point3::new(-1.0, 0.0, -1.0),
            0.4,
            material_bubble,
        ))
        .add(Sphere::new(
            Point3::new(1.0, 0.0, -1.0),
            0.5,
            material_right,
        ));
    let camera = Camera::new(CameraParams {
        aspect_ratio: 16.0 / 9.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 20.0,
        look_from: Point3::new(-2.0, 2.0, 1.0),
        look_at: Point3::new(0.0, 0.0, -1.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 10.0,
        focus_dist: 3.4,
        background: Color::new(0.7, 0.8, 1.0),
    });
    (world, camera)
}

fn bouncing_spheres() -> (HittableList<BVHNode<Sphere>>, Camera) {
    let ground_material = Material::Lambertian {
        texture: Box::new(Texture::checker_texture_color(
            0.32,
            Color::new(0.2, 0.3, 0.1),
            Color::new(0.9, 0.9, 0.9),
        )),
    };

    let ground = Sphere::new(Point3::new(0.0, -1000.0, 0.0), 1000.0, ground_material);

    let material_1 = Dielectric {
        refraction_index: 1.5,
    };
    let object_1 = Sphere::new(Point3::new(0.0, 1.0, 0.0), 1.0, material_1);

    let material_2 = Material::lambertian_from_color(Color::new(0.4, 0.2, 0.1));

    let object_2 = Sphere::new(Point3::new(-4.0, 1.0, 0.0), 1.0, material_2);

    let material_3 = Metal {
        albedo: Color::new(0.7, 0.6, 0.5),
        fuzz: 0.0,
    };
    let object_3 = Sphere::new(Point3::new(4.0, 1.0, 0.0), 1.0, material_3);

    let mut world = HittableList::new()
        .add(ground)
        .add(object_1)
        .add(object_2)
        .add(object_3);

    for a in -11..11 {
        for b in -11..11 {
            let choose_material = random_float();
            let center = Point3::new(
                a as f32 + 0.9 * random_float(),
                0.2,
                b as f32 + 0.9 * random_float(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_material < 0.8 {
                    // Diffuse
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Material::lambertian_from_color(albedo);
                    let center2 = center + Vec3::new(0.0, random_float_range(0.0, 0.5), 0.0);
                    world = world.add(Sphere::moving_sphere(center, center2, 0.2, sphere_material));
                } else if choose_material < 0.95 {
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = random_float_range(0.0, 0.5);
                    let sphere_material = Metal { albedo, fuzz };
                    world = world.add(Sphere::new(center, 0.2, sphere_material));
                } else {
                    // Glass
                    let sphere_material = Dielectric {
                        refraction_index: 1.5,
                    };
                    world = world.add(Sphere::new(center, 0.2, sphere_material));
                }
            }
        }
    }

    let camera = Camera::new(CameraParams {
        aspect_ratio: 16.0 / 9.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 20.0,
        look_from: Point3::new(13.0, 2.0, 3.0),
        look_at: Point3::new(0.0, 0.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.6,
        focus_dist: 10.0,
        background: Color::new(0.7, 0.8, 1.0),
    });

    (HittableList::new().add(BVHNode::new(world.objects)), camera)
}

fn checkered_spheres() -> (HittableList<Sphere>, Camera) {
    let checker =
        Texture::checker_texture_color(0.32, Color::new(0.2, 0.3, 0.1), Color::new(0.9, 0.9, 0.9));

    let world = HittableList::new()
        .add(Sphere::new(
            Point3::new(0.0, -10.0, 0.0),
            10.0,
            Material::Lambertian {
                texture: Box::new(checker.clone()),
            },
        ))
        .add(Sphere::new(
            Point3::new(0.0, 10.0, 0.0),
            10.0,
            Material::Lambertian {
                texture: Box::new(checker.clone()),
            },
        ));

    let camera = Camera::new(CameraParams {
        aspect_ratio: 16.0 / 9.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 20.0,
        look_from: Point3::new(13.0, 2.0, 3.0),
        look_at: Point3::new(0.0, 0.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.7, 0.8, 1.0),
    });

    (world, camera)
}

fn earth() -> ImageResult<(HittableList<Sphere>, Camera)> {
    let earth_texture = Texture::image_texture("earthmap.jpg")?;
    let earth_surface = Material::Lambertian {
        texture: Box::new(earth_texture),
    };
    let globe = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0, earth_surface);
    let world = HittableList::new().add(globe);

    let camera = Camera::new(CameraParams {
        aspect_ratio: 16.0 / 9.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 20.0,
        look_from: Point3::new(0.0, 0.0, 12.0),
        look_at: Point3::new(0.0, 0.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.7, 0.8, 1.0),
    });

    Ok((world, camera))
}

fn perlin_spheres() -> (HittableList<Sphere>, Camera) {
    let perlin_texture = Texture::perline_texture(4.0);

    let world = HittableList::new()
        .add(Sphere::new(
            Point3::new(0.0, -1000.0, 0.0),
            1000.0,
            Material::Lambertian {
                texture: perlin_texture.clone().into(),
            },
        ))
        .add(Sphere::new(
            Point3::new(0.0, 2.0, 0.0),
            2.0,
            Material::Lambertian {
                texture: perlin_texture.clone().into(),
            },
        ));

    let camera = Camera::new(CameraParams {
        aspect_ratio: 16.0 / 9.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 20.0,
        look_from: Point3::new(13.0, 2.0, 3.0),
        look_at: Point3::new(0.0, 0.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.7, 0.8, 1.0),
    });

    (world, camera)
}

fn quads() -> (HittableList<Quad>, Camera) {
    let left_red = Material::lambertian_from_color(Color::new(1.0, 0.2, 0.2));
    let back_green = Material::lambertian_from_color(Color::new(0.2, 1.0, 0.2));
    let right_blue = Material::lambertian_from_color(Color::new(0.2, 0.2, 1.0));
    let upper_orange = Material::lambertian_from_color(Color::new(1.0, 0.5, 0.0));
    let lower_teal = Material::lambertian_from_color(Color::new(0.2, 0.8, 0.8));

    let world = HittableList::new()
        .add(Quad::new(
            Point3::new(-3.0, -2.0, 5.0),
            Vec3::new(0.0, 0.0, -4.0),
            Vec3::new(0.0, 4.0, 0.0),
            left_red,
        ))
        .add(Quad::new(
            Point3::new(-2.0, -2.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 4.0, 0.0),
            back_green,
        ))
        .add(Quad::new(
            Point3::new(3.0, -2.0, 1.0),
            Vec3::new(0.0, 0.0, 4.0),
            Vec3::new(0.0, 4.0, 0.0),
            right_blue,
        ))
        .add(Quad::new(
            Point3::new(-2.0, 3.0, 1.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 4.0),
            upper_orange,
        ))
        .add(Quad::new(
            Point3::new(-2.0, -3.0, 5.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -4.0),
            lower_teal,
        ));

    let camera = Camera::new(CameraParams {
        aspect_ratio: 1.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 80.0,
        look_from: Point3::new(0.0, 0.0, 9.0),
        look_at: Point3::new(0.0, 0.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.7, 0.8, 1.0),
    });

    (world, camera)
}

fn simple_light() -> (HittableList<Shape>, Camera) {
    let pertext = Texture::perline_texture(4.0);
    let permat = Material::Lambertian {
        texture: pertext.into(),
    };
    let difflight = Material::diffuse_light_from_color(Color::new(4.0, 4.0, 4.0));

    let world = HittableList::new()
        .add(Sphere::new(
            Point3::new(0.0, -1000.0, 0.0),
            1000.0,
            permat.clone(),
        ))
        .add(Sphere::new(Point3::new(0.0, 2.0, 0.0), 2.0, permat.clone()))
        .add(Sphere::new(
            Point3::new(0.0, 7.0, 0.0),
            2.0,
            difflight.clone(),
        ))
        .add(Quad::new(
            Point3::new(3.0, 1.0, -2.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            difflight.clone(),
        ));

    let camera = Camera::new(CameraParams {
        aspect_ratio: 16.0 / 9.0,
        image_width: 400,
        samples_per_pixel: 100,
        max_depth: 50,
        vertical_fov: 20.0,
        look_from: Point3::new(26.0, 3.0, 6.0),
        look_at: Point3::new(0.0, 2.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.0, 0.0, 0.0),
    });

    (world, camera)
}

fn cornell_box() -> (HittableList<Shape>, Camera) {
    let red = Material::lambertian_from_color(Color::new(0.65, 0.05, 0.05));
    let white = Material::lambertian_from_color(Color::new(0.73, 0.73, 0.73));
    let green = Material::lambertian_from_color(Color::new(0.12, 0.45, 0.15));
    let light = Material::diffuse_light_from_color(Color::new(15.0, 15.0, 15.0));

    let world = HittableList::new()
        .add(Quad::new(
            Point3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            green,
        ))
        .add(Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            red,
        ))
        .add(Quad::new(
            Point3::new(343.0, 554.0, 332.0),
            Vec3::new(-130.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -105.0),
            light,
        ))
        .add(Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            white.clone(),
        ))
        .add(Quad::new(
            Point3::new(555.0, 555.0, 555.0),
            Vec3::new(-555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -555.0),
            white.clone(),
        ))
        .add(Quad::new(
            Point3::new(0.0, 0.0, 555.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            white.clone(),
        ))
        .add(Translate::new(
            RotateY::new(
                Quad::quad_box(
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(165.0, 330.0, 165.0),
                    white.clone(),
                )
                .into(),
                15.0,
            )
            .into(),
            Vec3::new(265.0, 0.0, 295.0),
        ))
        .add(Translate::new(
            RotateY::new(
                Quad::quad_box(
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(165.0, 165.0, 165.0),
                    white.clone(),
                )
                .into(),
                -18.0,
            )
            .into(),
            Vec3::new(130.0, 0.0, 65.0),
        ));

    let camera = Camera::new(CameraParams {
        aspect_ratio: 1.0,
        image_width: 600,
        samples_per_pixel: 200,
        max_depth: 50,
        vertical_fov: 40.0,
        look_from: Point3::new(278.0, 278.0, -800.0),
        look_at: Point3::new(278.0, 278.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.0, 0.0, 0.0),
    });

    (world, camera)
}

fn cornell_smoke() -> (HittableList<Shape>, Camera) {
    let red = Material::lambertian_from_color(Color::new(0.65, 0.05, 0.05));
    let white = Material::lambertian_from_color(Color::new(0.73, 0.73, 0.73));
    let green = Material::lambertian_from_color(Color::new(0.12, 0.45, 0.15));
    let light = Material::diffuse_light_from_color(Color::new(7.0, 7.0, 7.0));

    let world = HittableList::new()
        .add(Quad::new(
            Point3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            green,
        ))
        .add(Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            red,
        ))
        .add(Quad::new(
            Point3::new(113.0, 554.0, 127.0),
            Vec3::new(330.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 305.0),
            light,
        ))
        .add(Quad::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 555.0),
            white.clone(),
        ))
        .add(Quad::new(
            Point3::new(555.0, 555.0, 555.0),
            Vec3::new(-555.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -555.0),
            white.clone(),
        ))
        .add(Quad::new(
            Point3::new(0.0, 0.0, 555.0),
            Vec3::new(555.0, 0.0, 0.0),
            Vec3::new(0.0, 555.0, 0.0),
            white.clone(),
        ))
        .add(ConstantMedium::new(
            Translate::new(
                RotateY::new(
                    Quad::quad_box(
                        Point3::new(0.0, 0.0, 0.0),
                        Point3::new(165.0, 330.0, 165.0),
                        white.clone(),
                    )
                    .into(),
                    15.0,
                )
                .into(),
                Vec3::new(265.0, 0.0, 295.0),
            ),
            0.01,
            Color::new(0.0, 0.0, 0.0),
        ))
        .add(ConstantMedium::new(
            Translate::new(
                RotateY::new(
                    Quad::quad_box(
                        Point3::new(0.0, 0.0, 0.0),
                        Point3::new(165.0, 165.0, 165.0),
                        white.clone(),
                    )
                    .into(),
                    -18.0,
                )
                .into(),
                Vec3::new(130.0, 0.0, 65.0),
            ),
            0.01,
            Color::new(1.0, 1.0, 1.0),
        ));

    let camera = Camera::new(CameraParams {
        aspect_ratio: 1.0,
        image_width: 600,
        samples_per_pixel: 200,
        max_depth: 50,
        vertical_fov: 40.0,
        look_from: Point3::new(278.0, 278.0, -800.0),
        look_at: Point3::new(278.0, 278.0, 0.0),
        view_up: Vec3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.0,
        focus_dist: 10.0,
        background: Color::new(0.0, 0.0, 0.0),
    });

    (world, camera)
}
