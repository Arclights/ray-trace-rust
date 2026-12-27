use rand::Rng;

use crate::{
    aabb::AABB,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    ray::Ray,
};

pub enum BVHNode<H: Hittable> {
    Leaf(H),
    Branch {
        left: Box<BVHNode<H>>,
        right: Box<BVHNode<H>>,
        bounding_box: AABB,
    },
}

impl<H: Hittable> BVHNode<H> {
    pub fn new(mut objects: Vec<H>) -> BVHNode<H> {
        assert!(!objects.is_empty(), "BVH needs at least one object");
        if objects.len() == 1 {
            return BVHNode::Leaf(objects.pop().unwrap());
        }

        let axis = objects
            .iter()
            .fold(AABB::ZERO, |bounding_box, object| {
                AABB::from(bounding_box, object.bounding_box())
            })
            .longest_axis();

        // let axis = rand::thread_rng().gen_range(0..3);
        objects.sort_by(|a, b| {
            let a_axis_interval = a.bounding_box().axis_interval(axis);
            let b_axis_interval = b.bounding_box().axis_interval(axis);
            a_axis_interval.min.total_cmp(&b_axis_interval.min)
        });

        let right_half = objects.split_off(objects.len() / 2);
        let left = Box::new(BVHNode::new(objects));
        let right = Box::new(BVHNode::new(right_half));
        let bounding_box = AABB::from(left.bounding_box(), right.bounding_box());
        BVHNode::Branch {
            left,
            right,
            bounding_box,
        }
    }
}

impl<H: Hittable> Hittable for BVHNode<H> {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord> {
        if self.bounding_box().hit(ray, t).is_none() {
            return None;
        }
        match self {
            BVHNode::Leaf(object) => object.hit(ray, t),
            BVHNode::Branch { left, right, .. } => {
                let left_hit = left.hit(ray, t);
                let right_interval_max = left_hit.as_ref().map_or(t.max, |hit| hit.t);
                let right_hit = right.hit(
                    ray,
                    Interval {
                        min: t.min,
                        max: right_interval_max,
                    },
                );
                right_hit.or(left_hit)
            }
        }
    }

    fn bounding_box(&self) -> AABB {
        match self {
            BVHNode::Leaf(object) => object.bounding_box(),
            BVHNode::Branch { bounding_box, .. } => *bounding_box,
        }
    }
}
