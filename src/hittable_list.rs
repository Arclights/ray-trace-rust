use crate::aabb::AABB;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::Ray;

pub struct HittableList<H: Hittable> {
    pub objects: Vec<H>,
    bounding_box: AABB,
}

impl<H: Hittable> HittableList<H> {
    pub fn new() -> HittableList<H> {
        HittableList {
            objects: vec![],
            bounding_box: AABB::ZERO,
        }
    }

    pub fn add(mut self, object: H) -> HittableList<H> {
        let object_bounding_box = object.bounding_box();
        self.objects.push(object);
        self.bounding_box = AABB::from(self.bounding_box, object_bounding_box);
        self
    }
}

impl<H: Hittable> Hittable for HittableList<H> {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord> {
        self.objects.iter().fold(None, |closest, object| {
            let closest_so_far = closest.as_ref().map_or(t.max, |rec| rec.t);
            object
                .hit(ray, Interval::new(t.min, closest_so_far))
                .or(closest)
        })
    }

    fn bounding_box(&self) -> AABB {
        self.bounding_box
    }
}
