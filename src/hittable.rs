use crate::aabb::AABB;
use crate::interval::Interval;
use crate::material::Material;
use crate::{Point3, Ray, Vec3};

#[derive(Debug, Clone)]
pub struct HitRecord<'a> {
    pub p: Point3,
    pub normal: Vec3,
    pub material: &'a Material,
    pub t: f32,
    pub u: f32,
    pub v: f32,
    pub front_face: bool,
}

impl HitRecord<'_> {
    pub fn face_normal(ray: &Ray, outward_normal: Vec3) -> (bool, Vec3) {
        let front_face = ray.dir.dot(outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };

        (front_face, normal)
    }
}

pub trait Hittable {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord<'_>>;
    fn bounding_box(&self) -> AABB;
}
