use crate::{
    hittable::HitRecord, texture::Texture, utils::random_float, vec3::Point3, Color, Ray, Vec3,
};

#[derive(Debug, Clone)]
pub enum Material {
    Lambertian { texture: Box<Texture> },
    Metal { albedo: Color, fuzz: f32 },
    Dielectric { refraction_index: f32 },
    DiffuseLight { texture: Box<Texture> },
    Isotropic { texture: Box<Texture> },
}

impl Material {
    pub fn lambertian_from_color(color: Color) -> Self {
        Self::Lambertian {
            texture: Box::new(Texture::SolidColor { albedo: color }),
        }
    }

    pub fn diffuse_light_from_color(color: Color) -> Self {
        Self::DiffuseLight {
            texture: Box::new(Texture::SolidColor { albedo: color }),
        }
    }

    pub fn isotropic_from_color(color: Color) -> Self {
        Material::Isotropic {
            texture: Box::new(Texture::SolidColor { albedo: color }),
        }
    }

    pub fn scatter(&self, ray_in: &Ray, rec: &HitRecord) -> Option<(Ray, Color)> {
        match self {
            Material::Lambertian { texture } => {
                let scatter_direction = scatter_direction(rec);
                Some((
                    Ray::new(rec.p, scatter_direction, ray_in.time),
                    texture.value(rec.u, rec.v, rec.p),
                ))
            }
            Material::Metal { albedo, fuzz } => {
                let reflected = ray_in.dir.unit_vector().reflect(rec.normal);
                let scattered = Ray::new(
                    rec.p,
                    reflected + Vec3::random_in_unit_sphere() * *fuzz,
                    ray_in.time,
                );
                if scattered.dir.dot(rec.normal) > 0.0 {
                    Some((scattered, *albedo))
                } else {
                    None
                }
            }
            Material::Dielectric { refraction_index } => {
                let attenuation = Color::new(1.0, 1.0, 1.0);
                let ri = if rec.front_face {
                    1.0 / refraction_index
                } else {
                    *refraction_index
                };

                let direction = refract_or_reflect(ray_in, rec.normal, ri);

                let scattered = Ray::new(rec.p, direction, ray_in.time);

                Some((scattered, attenuation))
            }
            Material::DiffuseLight { texture: _ } => None,
            Material::Isotropic { texture } => Some((
                Ray::new(rec.p, Vec3::random_unit_vector(), ray_in.time),
                texture.value(rec.u, rec.v, rec.p),
            )),
        }
    }

    pub fn emitted(&self, u: f32, v: f32, p: Point3) -> Color {
        match self {
            Material::DiffuseLight { texture } => texture.value(u, v, p),
            _ => Color::ZERO,
        }
    }
}

fn refract_or_reflect(ray_in: &Ray, normal: Vec3, ri: f32) -> Vec3 {
    let unit_direction = ray_in.dir.unit_vector();
    let cos_theta = (-unit_direction).dot(normal).min(1.0);
    let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

    let cannot_refract = ri * sin_theta > 1.0;
    if cannot_refract || reflectance(cos_theta, ri) > random_float() {
        unit_direction.reflect(normal)
    } else {
        unit_direction.refract(normal, ri)
    }
}

fn reflectance(cosine: f32, refraction_index: f32) -> f32 {
    let mut r0 = (1.0 - refraction_index) / (1.0 + refraction_index);
    r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

fn scatter_direction(rec: &HitRecord) -> Vec3 {
    let scatter_direction = rec.normal + Vec3::random_unit_vector();

    if scatter_direction.near_zero() {
        return rec.normal;
    }

    scatter_direction
}
