use crate::camera::Camera;
use crate::color::Color;
use crate::hittable::HitRecord;
use crate::hittable_list::HittableList;
use crate::material::{Dielectric, Lambertian, Metal};
use crate::ray::Ray;
use crate::sphere::Sphere;
use crate::utils::{random_float, random_float_range};
use crate::vec3::Vec3;

mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod sphere;
mod utils;
mod vec3;

type Point3 = Vec3;

fn main() {
    let (world, camera) = setup_final_scene();
    // let (world, camera) = setup_sample_scene();

    camera.render(&world);
}

fn setup_sample_scene() -> (HittableList<Sphere<'static>>, Camera) {
    let material_ground = Lambertian::new(Color::new(0.8, 0.8, 0.0));
    let material_center = Lambertian::new(Color::new(0.1, 0.2, 0.5));
    let material_left = Dielectric::new(1.5);
    let material_bubble = Dielectric::new(1.0 / 1.5);
    let material_right = Metal::new(Color::new(0.8, 0.6, 0.2), 1.0);
    let world: HittableList<Sphere> = HittableList::new()
        .add(Sphere::new(
            Point3::new(0.0, -100.5, -1.0),
            100.0,
            Box::new(material_ground),
        ))
        .add(Sphere::new(
            Point3::new(0.0, 0.0, -1.2),
            0.5,
            Box::new(material_center),
        ))
        .add(Sphere::new(
            Point3::new(-1.0, 0.0, -1.0),
            0.5,
            Box::new(material_left),
        ))
        .add(Sphere::new(
            Point3::new(-1.0, 0.0, -1.0),
            0.4,
            Box::new(material_bubble),
        ))
        .add(Sphere::new(
            Point3::new(1.0, 0.0, -1.0),
            0.5,
            Box::new(material_right),
        ));
    let camera = Camera::new(
        16.0 / 9.0,
        400,
        100,
        50,
        20.0,
        Point3::new(-2.0, 2.0, 1.0),
        Point3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 1.0, 0.0),
        10.0,
        3.4,
    );
    (world, camera)
}

fn setup_final_scene() -> (HittableList<Sphere<'static>>, Camera) {
    let ground_material = Lambertian::new(Color::new(0.5, 0.5, 0.5));
    let ground = Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        Box::new(ground_material),
    );

    let material_1 = Dielectric::new(1.5);
    let object_1 = Sphere::new(Point3::new(0.0, 1.0, 0.0), 1.0, Box::new(material_1));

    let material_2 = Lambertian::new(Color::new(0.4, 0.2, 0.1));
    let object_2 = Sphere::new(Point3::new(-4.0, 1.0, 0.0), 1.0, Box::new(material_2));

    let material_3 = Metal::new(Color::new(0.7, 0.6, 0.5), 0.0);
    let object_3 = Sphere::new(Point3::new(4.0, 1.0, 0.0), 1.0, Box::new(material_3));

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
                    let sphere_material = Lambertian::new(albedo);
                    world = world.add(Sphere::new(center, 0.2, Box::new(sphere_material)));
                } else if choose_material < 0.95 {
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = random_float_range(0.0, 0.5);
                    let sphere_material = Metal::new(albedo, fuzz);
                    world = world.add(Sphere::new(center, 0.2, Box::new(sphere_material)));
                } else {
                    // Glass
                    let sphere_material = Dielectric::new(1.5);
                    world = world.add(Sphere::new(center, 0.2, Box::new(sphere_material)));
                }
            }
        }
    }

    let camera = Camera::new(
        16.0 / 9.0,
        1200,
        500,
        50,
        20.0,
        Point3::new(13.0, 2.0, 3.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.6,
        10.0,
    );

    (world, camera)
}
