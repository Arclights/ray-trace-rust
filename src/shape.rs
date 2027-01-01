use crate::{
    constant_medium::ConstantMedium,
    hittable::{HitRecord, Hittable},
    hittable_list::HittableList,
    interval::Interval,
    quad::Quad,
    ray::Ray,
    sphere::Sphere,
    translate::{RotateY, Translate},
};

pub enum Shape {
    List(HittableList<Shape>),
    Sphere(Sphere),
    Quad(Quad),
    Translate(Box<Translate>),
    RotateY(Box<RotateY>),
    ConstantMedium(Box<ConstantMedium<Shape>>),
}

impl Hittable for Shape {
    fn hit(&self, ray: &Ray, t: Interval) -> Option<HitRecord<'_>> {
        match self {
            Shape::List(h) => h.hit(ray, t),
            Shape::Sphere(s) => s.hit(ray, t),
            Shape::Quad(q) => q.hit(ray, t),
            Shape::Translate(tr) => tr.hit(ray, t),
            Shape::RotateY(r) => r.hit(ray, t),
            Shape::ConstantMedium(c) => c.hit(ray, t),
        }
    }

    fn bounding_box(&self) -> crate::aabb::Aabb {
        match self {
            Shape::List(h) => h.bounding_box(),
            Shape::Sphere(s) => s.bounding_box(),
            Shape::Quad(q) => q.bounding_box(),
            Shape::Translate(t) => t.bounding_box(),
            Shape::RotateY(r) => r.bounding_box(),
            Shape::ConstantMedium(c) => c.bounding_box(),
        }
    }
}

impl From<Sphere> for Shape {
    fn from(value: Sphere) -> Self {
        Shape::Sphere(value)
    }
}

impl From<Quad> for Shape {
    fn from(value: Quad) -> Self {
        Shape::Quad(value)
    }
}

impl From<RotateY> for Shape {
    fn from(value: RotateY) -> Self {
        Shape::RotateY(value.into())
    }
}

impl From<Translate> for Shape {
    fn from(value: Translate) -> Self {
        Shape::Translate(value.into())
    }
}

impl<H: Hittable> From<ConstantMedium<H>> for Shape
where
    Shape: From<H>,
{
    fn from(value: ConstantMedium<H>) -> Self {
        Shape::ConstantMedium(Box::new(ConstantMedium {
            boundary: value.boundary.into(),
            neg_inv_density: value.neg_inv_density,
            phase_function: value.phase_function,
        }))
    }
}

impl<H: Hittable> From<HittableList<H>> for Shape
where
    Shape: From<H>,
{
    fn from(value: HittableList<H>) -> Self {
        Shape::List(value.objects.into_iter().map(Into::into).collect())
    }
}

impl<H: Hittable> FromIterator<H> for HittableList<H> {
    fn from_iter<I: IntoIterator<Item = H>>(iter: I) -> Self {
        iter.into_iter()
            .fold(HittableList::new(), |list, h| list.add(h))
    }
}
