use crate::interval::Interval;
use crate::Vec3;

pub type Color = Vec3;

impl Color {
    pub fn to_string(self) -> String {
        let mut r = self.x();
        let mut g = self.y();
        let mut b = self.z();

        r = linear_to_gamma(r);
        g = linear_to_gamma(g);
        b = linear_to_gamma(b);

        let intensity = Interval::new(0.0, 0.999);
        r = 256.0 * intensity.clamp(r);
        g = 256.0 * intensity.clamp(g);
        b = 256.0 * intensity.clamp(b);

        format!("{} {} {}", r as i32, g as i32, b as i32)
    }
}

fn linear_to_gamma(linear_component: f32) -> f32 {
    if linear_component > 0.0 {
        linear_component.sqrt()
    } else {
        0.0
    }
}
