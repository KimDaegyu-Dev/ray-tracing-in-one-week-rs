use rand::{Rng, rng};

use crate::{
    ray::Ray,
    vec3::{Point3, Vec3, cross, dot},
};

pub struct Camera {
    lower_left_corner: Point3,
    horizontal: Vec3,
    vertical: Vec3,
    origin: Point3,
    lens_radius: f32,
    u: Vec3,
    v: Vec3,
    w: Vec3,
}
impl Camera {
    pub fn new(
        lookfrom: Point3,
        lookat: Point3,
        view_up: Vec3,
        vfov: f32,
        aspect: f32,
        aperture: f32,
        focus_dist: f32,
    ) -> Self {
        //vertical filed of view는 위에서 아래까지의 degree
        let theta = vfov.to_radians();
        let half_height = (theta / 2.0).tan();
        let half_width = aspect * half_height;

        let origin = lookfrom;

        let w = Vec3::unit_vector(origin - lookat);
        let u = Vec3::unit_vector(cross(view_up, w));
        let v = cross(w, u);

        let lower_left_corner =
            origin - half_width * focus_dist * u - half_height * focus_dist * v - focus_dist * w;
        let horizontal = 2.0 * half_width * focus_dist * u;
        let vertical = 2.0 * half_height * focus_dist * v;
        Self {
            lower_left_corner,
            horizontal,
            vertical,
            origin,
            u,
            v,
            w,
            lens_radius: aperture / 2.0,
        }
    }
    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        // Irish, Lens 역할
        let rd = self.lens_radius * random_in_unit_disk();
        let offset = self.u * rd.x() + self.v * rd.y();
        Ray::new(
            self.origin + offset,
            self.lower_left_corner + s * self.horizontal + t * self.vertical - self.origin - offset,
        )
    }
}

impl Default for Camera {
    fn default() -> Self {
        Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            2.0,
            2.0,
            (Vec3::new(0.0, 0.0, 0.0) - Vec3::new(0.0, 0.0, -1.0)).length(),
        )
    }
}

fn random_in_unit_disk() -> Vec3 {
    let mut p = Vec3::default();
    let mut rng = rng();
    loop {
        p = 2.0 * Vec3::new(rng.random::<f32>(), rng.random::<f32>(), 0.0)
            - Vec3::new(1.0, 1.0, 0.0);
        if dot(p, p) < 1.0 {
            return p;
        }
    }
}
