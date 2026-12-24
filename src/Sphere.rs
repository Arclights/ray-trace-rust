use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::material::{Material};
use crate::{Point3, Ray};

pub struct Sphere {
    center: Point3,
    radius: f32,
    material: Material,
}

impl Sphere {
    pub fn new(center: Point3, radius: f32, material: Material) -> Sphere {
        Sphere {
            center,
            radius,
            material,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord> {
        let oc = self.center - ray.orig;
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
        let outward_normal = (p - self.center) / self.radius;

        let (front_face, normal) = HitRecord::get_face_normal(ray, outward_normal);

        Some(HitRecord {
            t,
            p,
            material: self.material,
            front_face,
            normal,
        })
    }
}
