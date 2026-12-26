use crate::{Point3, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub orig: Point3,
    pub dir: Vec3,
    pub time: f32,
}

impl Ray {
    pub fn new(orig: Point3, dir: Vec3, time: f32) -> Ray {
        Ray { orig, dir, time }
    }

    pub fn new0(orig: Point3, dir: Vec3) -> Ray {
        Ray {
            orig,
            dir,
            time: 0.0,
        }
    }

    pub fn at(&self, t: f32) -> Point3 {
        self.orig + self.dir * t
    }
}
