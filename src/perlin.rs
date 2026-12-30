use std::{array, ops::Add};

use rand::seq::SliceRandom;

use crate::vec3::{Point3, Vec3};

static POINT_COUNT: usize = 256;

#[derive(Debug, Clone)]
pub struct Perlin {
    rand_vec: [Vec3; POINT_COUNT],
    perm_x: [i32; POINT_COUNT],
    perm_y: [i32; POINT_COUNT],
    perm_z: [i32; POINT_COUNT],
}

impl Perlin {
    pub fn new() -> Perlin {
        Perlin {
            rand_vec: array::from_fn(|_| Vec3::random_range(-1.0, 1.0).unit_vector()),
            perm_x: Self::perlin_generate_perm(),
            perm_y: Self::perlin_generate_perm(),
            perm_z: Self::perlin_generate_perm(),
        }
    }

    pub fn noise(&self, p: Point3) -> f32 {
        let i = p.x().floor() as i32;
        let j = p.y().floor() as i32;
        let k = p.z().floor() as i32;

        let u = p.x() - p.x().floor();
        let v = p.y() - p.y().floor();
        let w = p.z() - p.z().floor();

        let c: [[[Vec3; 2]; 2]; 2] = array::from_fn(|di| {
            array::from_fn(|dj| {
                array::from_fn(|dk| {
                    self.rand_vec[(self.perm_x[((i + di as i32) & 255) as usize]
                        ^ self.perm_y[((j + dj as i32) & 255) as usize]
                        ^ self.perm_z[((k + dk as i32) & 255) as usize])
                        as usize]
                })
            })
        });

        Self::perlin_interp(c, u, v, w)
    }

    pub fn turb(&self, p: Point3, depth: i32) -> f32 {
        let (accum, ..) = (0..depth).fold((0.0, p, 1.0), |(accum, temp_p, weight), _| {
            (
                accum + weight * self.noise(temp_p),
                temp_p * 2.0,
                weight * 0.5,
            )
        });
        accum.abs()
    }

    fn perlin_generate_perm() -> [i32; POINT_COUNT] {
        let mut perm: [i32; POINT_COUNT] = array::from_fn(|i| i as i32);
        perm.shuffle(&mut rand::thread_rng());
        perm
    }

    fn perlin_interp(c: [[[Vec3; 2]; 2]; 2], u: f32, v: f32, w: f32) -> f32 {
        let uu = u * u * (3.0 - 2.0 * u);
        let vv = v * v * (3.0 - 2.0 * v);
        let ww = w * w * (3.0 - 2.0 * w);

        (0..2)
            .flat_map(|i| {
                (0..2).flat_map(move |j| {
                    (0..2).map(move |k| {
                        let weight_v = Vec3::new(u - i as f32, v - j as f32, w - k as f32);
                        (i as f32 * uu + (1 - i) as f32 * (1.0 - uu))
                            * (j as f32 * vv + (1 - j) as f32 * (1.0 - vv))
                            * (k as f32 * ww + (1 - k) as f32 * (1.0 - ww))
                            * c[i][j][k].dot(weight_v)
                    })
                })
            })
            .fold(0.0, Add::add)
    }
}
