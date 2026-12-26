use crate::interval::Interval;
use crate::Vec3;

pub type Color = Vec3;

impl Color {
    pub fn to_ppm(self) -> String {
        let intensity = Interval::new(0.0, 0.999);
        let [r, g, b] = [self.x(), self.y(), self.z()]
            .map(|c| (256.0 * intensity.clamp(linear_to_gamma(c))) as u8);
        format!("{r} {g} {b}")
    }
}

fn linear_to_gamma(linear_component: f32) -> f32 {
    if linear_component > 0.0 {
        linear_component.sqrt()
    } else {
        0.0
    }
}
