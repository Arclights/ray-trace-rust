use crate::{
    color::Color,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    material::Material,
    utils::random_float,
    vec3::Vec3,
};

pub struct ConstantMedium<H> {
    pub boundary: H,
    pub neg_inv_density: f32,
    pub phase_function: Material,
}

impl<H: Hittable> ConstantMedium<H> {
    pub fn new(boundary: H, density: f32, albedo: Color) -> ConstantMedium<H> {
        ConstantMedium {
            boundary,
            neg_inv_density: -1.0 / density,
            phase_function: Material::isotropic_from_color(albedo),
        }
    }
}

impl<H: Hittable> Hittable for ConstantMedium<H> {
    fn hit(
        &self,
        ray: &crate::ray::Ray,
        t: crate::interval::Interval,
    ) -> Option<crate::hittable::HitRecord<'_>> {
        let mut rec1 = self.boundary.hit(ray, Interval::UNIVERSE)?;
        let mut rec2 = self
            .boundary
            .hit(ray, Interval::new(rec1.t + 0.0001, f32::INFINITY))?;

        rec1.t = rec1.t.max(t.min);
        rec2.t = rec2.t.min(t.max);

        if rec1.t >= rec2.t {
            return None;
        }

        rec1.t = rec1.t.max(0.0);

        let ray_length = ray.dir.length();
        let distance_inside_boundary = (rec2.t - rec1.t) * ray_length;
        let hit_distance = self.neg_inv_density * random_float().ln();

        if hit_distance > distance_inside_boundary {
            return None;
        }

        let hit_t = rec1.t + hit_distance / ray_length;
        Some(HitRecord {
            t: hit_t,
            p: ray.at(hit_t),
            normal: Vec3::new(1.0, 0.0, 0.0), // arbitrary
            front_face: true,                 // also arbitrary
            material: &self.phase_function,
            u: 0.0,
            v: 0.0,
        })
    }

    fn bounding_box(&self) -> crate::aabb::Aabb {
        self.boundary.bounding_box()
    }
}
