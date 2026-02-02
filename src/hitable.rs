use std::sync::Arc;

use crate::{
    material::{self, Material},
    ray::Ray,
    vec3::{Point3, dot},
};

#[derive(Clone)]
pub struct HitRecord {
    pub t: f32,
    pub point: Point3,
    pub normal: Point3,
    pub material: Arc<dyn Material>,
}

pub trait Hitable: Send + Sync {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord>;
}

#[derive(Default)]
pub struct HitableList {
    pub list: Vec<Box<dyn Hitable>>,
}

impl HitableList {
    pub fn new() -> Self {
        Self { list: Vec::new() }
    }
    pub fn from_list(list: Vec<Box<dyn Hitable>>) -> Self {
        Self { list }
    }
    pub fn add<T: Hitable + 'static>(&mut self, obj: T) {
        self.list.push(Box::new(obj));
    }
}

impl Hitable for HitableList {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut closest_so_far = t_max;
        let mut hit_record: Option<HitRecord> = None;
        for obj in &self.list {
            if let Some(temp) = obj.hit(ray, t_min, closest_so_far) {
                closest_so_far = temp.t;
                hit_record = Some(temp);
            }
        }

        hit_record
    }
}
pub struct Sphere {
    pub center: Point3,
    pub radius: f32,
    pub material: Arc<dyn Material>,
}

impl Sphere {
    pub fn new(center: Point3, radius: f32, material: Arc<dyn Material>) -> Self {
        Self {
            center,
            radius,
            material,
        }
    }
}
impl Hitable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let oc = ray.origin() - self.center;
        let a = dot(ray.direction(), ray.direction());
        let half_b = dot(oc, ray.direction());
        let c = dot(oc, oc) - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();

        let t1 = (-half_b - sqrtd) / a;
        if t1 > t_min && t1 < t_max {
            let point = ray.point_at_parameter(t1);
            return Some(HitRecord {
                t: t1,
                point,
                normal: (point - self.center) / self.radius,
                material: Arc::clone(&self.material),
            });
        }

        let t2 = (-half_b + sqrtd) / a;
        if t2 > t_min && t2 < t_max {
            let point = ray.point_at_parameter(t2);
            return Some(HitRecord {
                t: t2,
                point,
                normal: (point - self.center) / self.radius,
                material: Arc::clone(&self.material),
            });
        }

        None
    }
}
