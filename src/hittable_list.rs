use crate::aabb::Aabb;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::Ray;

pub struct HittableList<H> {
    pub objects: Vec<H>,
    bounding_box: Aabb,
}

impl<H: Hittable> HittableList<H> {
    pub fn new() -> HittableList<H> {
        HittableList {
            objects: vec![],
            bounding_box: Aabb::ZERO,
        }
    }

    pub fn add(mut self, object: impl Into<H>) -> HittableList<H> {
        let o = object.into();
        let object_bounding_box = o.bounding_box();
        self.objects.push(o);
        self.bounding_box = Aabb::from(self.bounding_box, object_bounding_box);
        self
    }
}

impl<H: Hittable> Hittable for HittableList<H> {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord<'_>> {
        self.objects.iter().fold(None, |closest, object| {
            let closest_so_far = closest.as_ref().map_or(t.max, |rec| rec.t);
            object
                .hit(ray, Interval::new(t.min, closest_so_far))
                .or(closest)
        })
    }

    fn bounding_box(&self) -> Aabb {
        self.bounding_box
    }
}
