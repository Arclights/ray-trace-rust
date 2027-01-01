use crate::{
    aabb::Aabb,
    hittable::{HitRecord, Hittable},
    hittable_list::HittableList,
    interval::Interval,
    material::Material,
    ray::Ray,
    vec3::{Point3, Vec3},
};

pub struct Quad {
    q: Point3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    material: Material,
    bounding_box: Aabb,
    normal: Vec3,
    d: f32,
}

impl Quad {
    pub fn new(q: Point3, u: Vec3, v: Vec3, material: Material) -> Quad {
        let n = u.cross(v);
        Quad {
            q,
            u,
            v,
            material,
            bounding_box: Self::calculate_bounding_box(q, u, v),
            normal: n.unit_vector(),
            d: n.unit_vector().dot(q),
            w: n / n.dot(n),
        }
    }

    pub fn quad_box(a: Point3, b: Point3, material: Material) -> HittableList<Quad> {
        let min = Point3::new(a.x().min(b.x()), a.y().min(b.y()), a.z().min(b.z()));
        let max = Point3::new(a.x().max(b.x()), a.y().max(b.y()), a.z().max(b.z()));

        let dx = Vec3::new(max.x() - min.x(), 0.0, 0.0);
        let dy = Vec3::new(0.0, max.y() - min.y(), 0.0);
        let dz = Vec3::new(0.0, 0.0, max.z() - min.z());

        HittableList::new()
            .add(Quad::new(
                Point3::new(min.x(), min.y(), max.z()),
                dx,
                dy,
                material.clone(),
            ))
            .add(Quad::new(
                Point3::new(max.x(), min.y(), max.z()),
                -dz,
                dy,
                material.clone(),
            ))
            .add(Quad::new(
                Point3::new(max.x(), min.y(), min.z()),
                -dx,
                dy,
                material.clone(),
            ))
            .add(Quad::new(
                Point3::new(min.x(), min.y(), min.z()),
                dz,
                dy,
                material.clone(),
            ))
            .add(Quad::new(
                Point3::new(min.x(), max.y(), max.z()),
                dx,
                -dz,
                material.clone(),
            ))
            .add(Quad::new(
                Point3::new(min.x(), min.y(), min.z()),
                dx,
                dz,
                material.clone(),
            ))
    }

    fn calculate_bounding_box(q: Point3, u: Vec3, v: Vec3) -> Aabb {
        let bounding_box_diagonal1 = Aabb::between(q, q + u + v);
        let bounding_box_diagonal2 = Aabb::between(q + u, q + v);
        Aabb::from(bounding_box_diagonal1, bounding_box_diagonal2)
    }

    fn is_interior(alpha: f32, beta: f32) -> bool {
        let unit_interval = Interval::new(0.0, 1.0);
        unit_interval.contains(alpha) && unit_interval.contains(beta)
    }
}

impl Hittable for Quad {
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord<'_>> {
        let denom = self.normal.dot(ray.dir);

        // No hit if the ray is parallel to the plane.
        if denom.abs() < 1e-8 {
            return None;
        }

        // Return false if the hit point parameter t is outside the ray interval.
        let t = (self.d - self.normal.dot(ray.orig)) / denom;
        if !ray_t.contains(t) {
            return None;
        }

        // Determine if the hit point lies within the planar shape using its plane coordinates.
        let intersection = ray.at(t);
        let planar_hit_pt_vector = intersection - self.q;
        let alpha = self.w.dot(planar_hit_pt_vector.cross(self.v));
        let beta = self.w.dot(self.u.cross(planar_hit_pt_vector));

        if !Self::is_interior(alpha, beta) {
            return None;
        }

        // Ray hits the 2D shape; set the rest of the hit record and return true.
        let (front_face, normal) = HitRecord::face_normal(ray, self.normal);

        Some(HitRecord {
            t,
            p: intersection,
            material: &self.material,
            front_face,
            normal,
            u: alpha,
            v: beta,
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box
    }
}
