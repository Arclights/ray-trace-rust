use crate::{interval::Interval, ray::Ray, vec3::Point3};

#[derive(Debug, Clone, Copy)]
pub struct AABB {
    pub x: Interval,
    pub y: Interval,
    pub z: Interval,
}

impl AABB {
    pub const ZERO: AABB = AABB {
        x: Interval::EMPTY,
        y: Interval::EMPTY,
        z: Interval::EMPTY,
    };
    pub fn from(box0: AABB, box1: AABB) -> AABB {
        AABB {
            x: Interval::from(box0.x, box1.x),
            y: Interval::from(box0.y, box1.y),
            z: Interval::from(box0.z, box1.z),
        }
    }

    pub fn between(a: Point3, b: Point3) -> AABB {
        // Treat the two points a and b as extrema for the bounding box, so we don't require a
        // particular minimum/maximum coordinate order.
        AABB {
            x: if a.x() <= b.x() {
                Interval {
                    min: a.x(),
                    max: b.x(),
                }
            } else {
                Interval {
                    min: b.x(),
                    max: a.x(),
                }
            },
            y: if a.y() <= b.y() {
                Interval {
                    min: a.y(),
                    max: b.y(),
                }
            } else {
                Interval {
                    min: b.y(),
                    max: a.y(),
                }
            },
            z: if a.z() <= b.z() {
                Interval {
                    min: a.z(),
                    max: b.z(),
                }
            } else {
                Interval {
                    min: b.z(),
                    max: a.z(),
                }
            },
        }
    }

    pub fn hit(&self, ray: &Ray, mut t: Interval) -> Option<Interval> {
        let ray_orig = ray.orig;
        let ray_dir = ray.dir;

        for axis in 0..3 as usize {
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

        return Some(t);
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
}
