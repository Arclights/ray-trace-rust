use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::{Ray};

pub struct HittableList<H: Hittable> {
    objects: Vec<H>,
}

impl<H: Hittable> HittableList<H> {
    pub fn new() -> HittableList<H> {
        HittableList { objects: vec![] }
    }

    pub fn add(mut self, hittable: H) -> HittableList<H> {
        self.objects.push(hittable);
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
}
