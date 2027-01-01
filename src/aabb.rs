use std::ops::Add;

use crate::{
    interval::Interval,
    ray::Ray,
    vec3::{Point3, Vec3},
};

#[derive(Debug, Clone, Copy)]
pub struct Aabb {
    pub x: Interval,
    pub y: Interval,
    pub z: Interval,
}

impl Aabb {
    pub const ZERO: Aabb = Aabb {
        x: Interval::EMPTY,
        y: Interval::EMPTY,
        z: Interval::EMPTY,
    };

    const DELTA: f32 = 0.0001;

    pub fn new(x: Interval, y: Interval, z: Interval) -> Aabb {
        Aabb {
            x: Self::ensure_delta(x),
            y: Self::ensure_delta(y),
            z: Self::ensure_delta(z),
        }
    }

    pub fn from(box0: Aabb, box1: Aabb) -> Aabb {
        Aabb {
            x: Self::ensure_delta(Interval::from(box0.x, box1.x)),
            y: Self::ensure_delta(Interval::from(box0.y, box1.y)),
            z: Self::ensure_delta(Interval::from(box0.z, box1.z)),
        }
    }

    pub fn between(a: Point3, b: Point3) -> Aabb {
        // Treat the two points a and b as extrema for the bounding box, so we don't require a
        // particular minimum/maximum coordinate order.
        Aabb::new(
            Self::ensure_delta(Interval {
                min: a.x().min(b.x()),
                max: a.x().max(b.x()),
            }),
            Self::ensure_delta(Interval {
                min: a.y().min(b.y()),
                max: a.y().max(b.y()),
            }),
            Self::ensure_delta(Interval {
                min: a.z().min(b.z()),
                max: a.z().max(b.z()),
            }),
        )
    }

    pub fn hit(&self, ray: &Ray, mut t: Interval) -> Option<Interval> {
        let ray_orig = ray.orig;
        let ray_dir = ray.dir;

        for axis in 0..3 {
            let ax = self.axis_interval(axis);
            let adinv = 1.0 / ray_dir[axis];

            let t0 = (ax.min - ray_orig[axis]) * adinv;
            let t1 = (ax.max - ray_orig[axis]) * adinv;

            if t0 < t1 {
                if t0 > t.min {
                    t.min = t0
                }
                if t1 < t.max {
                    t.max = t1
                }
            } else {
                if t1 > t.min {
                    t.min = t1
                }
                if t0 < t.max {
                    t.max = t0
                }
            }

            if t.max <= t.min {
                return None;
            }
        }

        Some(t)
    }

    pub fn axis_interval(&self, n: usize) -> Interval {
        if n == 1 {
            self.y
        } else if n == 2 {
            self.z
        } else {
            self.x
        }
    }

    pub fn longest_axis(&self) -> usize {
        // Returns the index of the longest axis of the bounding box.
        if self.x.size() > self.y.size() {
            if self.x.size() > self.z.size() {
                0
            } else {
                2
            }
        } else {
            if self.y.size() > self.z.size() {
                1
            } else {
                2
            }
        }
    }

    fn ensure_delta(i: Interval) -> Interval {
        if i.size() < Self::DELTA {
            i.pad(Self::DELTA)
        } else {
            i
        }
    }
}

impl Add<Vec3> for Aabb {
    type Output = Aabb;

    fn add(self, rhs: Vec3) -> Self::Output {
        Aabb::new(self.x + rhs.x(), self.y + rhs.y(), self.z + rhs.z())
    }
}
