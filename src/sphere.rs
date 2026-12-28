use std::f32::consts::PI;

use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::material::Material;
use crate::vec3::Vec3;
use crate::{Point3, Ray};

pub struct Sphere {
    center: Ray,
    radius: f32,
    material: Material,
    bounding_box: Aabb,
}

impl Sphere {
    pub fn new(center: Point3, radius: f32, material: Material) -> Sphere {
        let rvec = Vec3::new(radius, radius, radius);
        Sphere {
            center: Ray::new0(center, Vec3::ZERO),
            radius: radius.max(0.0),
            material,
            bounding_box: Aabb::between(center - rvec, center + rvec),
        }
    }

    pub fn moving_sphere(
        center1: Point3,
        center2: Point3,
        radius: f32,
        material: Material,
    ) -> Sphere {
        let center = Ray::new0(center1, center2 - center1);
        let rvec = Vec3::new(radius, radius, radius);
        let box1 = Aabb::between(center.at(0.0) - rvec, center.at(0.0) + rvec);
        let box2 = Aabb::between(center.at(1.0) - rvec, center.at(1.0) + rvec);
        Sphere {
            center,
            radius: radius.max(0.0),
            material,
            bounding_box: Aabb::from(box1, box2),
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord<'_>> {
        let current_center = self.center.at(ray.time);
        let oc = current_center - ray.orig;
        let a = ray.dir.length_squared();
        let half_b = ray.dir.dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (half_b - sqrtd) / a;
        if !t.surrounds(root) {
            root = (half_b + sqrtd) / a;
            if !t.surrounds(root) {
                return None;
            }
        }

        let t = root;
        let p = ray.at(t);
        let outward_normal = (p - current_center) / self.radius;

        let (front_face, normal) = HitRecord::face_normal(ray, outward_normal);

        let (u, v) = uv(outward_normal);

        Some(HitRecord {
            t,
            p,
            material: &self.material,
            u,
            v,
            front_face,
            normal,
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box
    }
}

fn uv(p: Point3) -> (f32, f32) {
    // p: a given point on the sphere of radius one, centered at the origin.
    // u: returned value [0,1] of angle around the Y axis from X=-1.
    // v: returned value [0,1] of angle from Y=-1 to Y=+1.
    //     <1 0 0> yields <0.50 0.50>       <-1  0  0> yields <0.00 0.50>
    //     <0 1 0> yields <0.50 1.00>       < 0 -1  0> yields <0.50 0.00>
    //     <0 0 1> yields <0.25 0.50>       < 0  0 -1> yields <0.75 0.50>

    let theta = (-p.y()).acos();
    let phi = (-p.z()).atan2(p.x()) + PI;
    (phi / (2.0 * PI), theta / PI)
}
