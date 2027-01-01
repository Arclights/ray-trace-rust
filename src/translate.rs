use crate::{
    aabb::Aabb,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    ray::Ray,
    shape::Shape,
    vec3::{Point3, Vec3},
};

pub struct Translate {
    object: Shape,
    offset: Vec3,
    bounding_box: Aabb,
}

impl Translate {
    pub fn new(object: Shape, offset: Vec3) -> Translate {
        let bounding_box = object.bounding_box() + offset;
        Translate {
            object,
            offset,
            bounding_box,
        }
    }
}

impl Hittable for Translate {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord<'_>> {
        // Move the ray backwards by the offset
        let offset_ray = Ray::new(ray.orig - self.offset, ray.dir, ray.time);

        // Determine whether an intersection exists along the offset ray (and if so, where)
        match self.object.hit(&offset_ray, t) {
            None => None,
            Some(mut rec) => {
                rec.p += self.offset;
                Some(rec)
            }
        }
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box
    }
}

pub struct RotateY {
    object: Shape,
    sin_theta: f32,
    cos_theta: f32,
    bounding_box: Aabb,
}

impl RotateY {
    pub fn new(object: Shape, angle: f32) -> RotateY {
        let radians = angle.to_radians();
        let sin_theta = radians.sin();
        let cos_theta = radians.cos();

        let (min, max) = (0..2).fold(
            (
                Point3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
                Point3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
            ),
            |min_max, i| {
                (0..2).fold(min_max, |min_max, j| {
                    (0..2).fold(min_max, |(min, max), k| {
                        let x = i as f32 * object.bounding_box().x.max
                            + (1 - i) as f32 * object.bounding_box().x.min;
                        let y = j as f32 * object.bounding_box().y.max
                            + (1 - j) as f32 * object.bounding_box().y.min;
                        let z = k as f32 * object.bounding_box().z.max
                            + (1 - k) as f32 * object.bounding_box().z.min;

                        let new_x = cos_theta * x + sin_theta * z;
                        let new_z = -sin_theta * x + cos_theta * z;

                        let tester = Vec3::new(new_x, y, new_z);

                        (
                            Point3::new(
                                min.x().min(tester.x()),
                                min.y().min(tester.y()),
                                min.y().min(tester.y()),
                            ),
                            Point3::new(
                                max.x().max(tester.x()),
                                max.y().min(tester.y()),
                                max.y().min(tester.y()),
                            ),
                        )
                    })
                })
            },
        );

        RotateY {
            object,
            sin_theta,
            cos_theta,
            bounding_box: Aabb::between(min, max),
        }
    }

    fn to_object_space(&self, v: Vec3) -> Vec3 {
        Vec3::new(
            (self.cos_theta * v.x()) - (self.sin_theta * v.z()),
            v.y(),
            (self.sin_theta * v.x()) + (self.cos_theta * v.z()),
        )
    }

    fn to_world_space(&self, v: Vec3) -> Vec3 {
        Vec3::new(
            (self.cos_theta * v.x()) + (self.sin_theta * v.z()),
            v.y(),
            (-self.sin_theta * v.x()) + (self.cos_theta * v.z()),
        )
    }
}

impl Hittable for RotateY {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord<'_>> {
        // Transform the ray from world space to object space.
        let origin = self.to_object_space(ray.orig);
        let direction = self.to_object_space(ray.dir);

        let rotated_ray = Ray::new(origin, direction, ray.time);

        // Determine whether an intersection exists in object space (and if so, where).
        match self.object.hit(&rotated_ray, t) {
            None => None,
            Some(mut rec) => {
                // Transform the intersection from object space back to world space.
                rec.p = self.to_world_space(rec.p);
                rec.normal = self.to_world_space(rec.normal);
                Some(rec)
            }
        }
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box
    }
}
