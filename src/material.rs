use crate::{
    hitable::HitRecord,
    random_in_unit_sphere,
    ray::Ray,
    vec3::{Color, Vec3, dot},
};

pub struct ScatterRecord {
    pub scattered: Ray,
    pub attenuation: Color,
}

pub trait Material: Send + Sync {
    fn scatter(&self, ray_in: &Ray, hit_record: &HitRecord) -> Option<ScatterRecord>;
}

pub struct Lambertian {
    pub albedo: Color,
}

impl Lambertian {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }
}

impl Material for Lambertian {
    fn scatter(&self, ray_in: &Ray, hit_record: &HitRecord) -> Option<ScatterRecord> {
        // temp.point + temp.normal = hitpoint와 맞다은 단위원의 중점
        let target = hit_record.point + hit_record.normal + random_in_unit_sphere();
        Some(ScatterRecord {
            scattered: Ray::new(hit_record.point, target - hit_record.point),
            attenuation: self.albedo,
        })
    }
}

pub struct Metal {
    pub albedo: Color,
    pub fuzziness: f32,
}

impl Metal {
    pub fn new(albedo: Color, fuzziness: f32) -> Self {
        if fuzziness < 1.0 {
            return Self { albedo, fuzziness };
        } else {
            return Self {
                albedo,
                fuzziness: 1.0,
            };
        }
    }
}

impl Material for Metal {
    fn scatter(&self, ray_in: &Ray, hit_record: &HitRecord) -> Option<ScatterRecord> {
        let reflected = reflect(Vec3::unit_vector(ray_in.direction()), hit_record.normal);
        let scattered = Ray::new(
            hit_record.point,
            reflected + self.fuzziness * random_in_unit_sphere(),
        );
        if scattered.direction().dot(hit_record.normal) > 0.0 {
            Some(ScatterRecord {
                scattered,
                attenuation: self.albedo,
            })
        } else {
            None
        }
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    return v - 2.0 * dot(v, n) * n;
}

fn refract(v: Vec3, n: Vec3, ni_over_nt: f32) -> Option<Vec3> {
    let uv = Vec3::unit_vector(v);
    let dt = dot(uv, n);
    let discriminant = 1.0 - ni_over_nt * ni_over_nt * (1.0 - dt * dt);
    if discriminant > 0.0 {
        let refracted = ni_over_nt * (uv - n * dt) - n * discriminant.sqrt();
        Some(refracted)
    } else {
        None
    }
}

pub fn schlick(cosine: f32, ref_idx: f32) -> f32 {
    let mut r0 = (1.0 - ref_idx) / (1.0 + ref_idx);
    r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

pub struct Dielectric {
    pub ref_idx: f32,
}

impl Dielectric {
    pub fn new(ref_idx: f32) -> Self {
        Self { ref_idx }
    }
}

impl Material for Dielectric {
    fn scatter(&self, ray_in: &Ray, hit_record: &HitRecord) -> Option<ScatterRecord> {
        let attenuation = Color::new(1.0, 1.0, 1.0);
        let reflected = reflect(ray_in.direction(), hit_record.normal);

        let (outward_normal, ni_over_nt, cosine) =
            if dot(ray_in.direction(), hit_record.normal) > 0.0 {
                (
                    -hit_record.normal,
                    self.ref_idx,
                    self.ref_idx * dot(ray_in.direction(), hit_record.normal)
                        / ray_in.direction().length(),
                )
            } else {
                (
                    hit_record.normal,
                    1.0 / self.ref_idx,
                    -dot(ray_in.direction(), hit_record.normal) / ray_in.direction().length(),
                )
            };

        let reflect_prob;
        let scattered;

        if let Some(refracted) = refract(ray_in.direction(), outward_normal, ni_over_nt) {
            reflect_prob = schlick(cosine, self.ref_idx);
            if rand::random::<f32>() < reflect_prob {
                scattered = Ray::new(hit_record.point, reflected);
            } else {
                scattered = Ray::new(hit_record.point, refracted);
            }
        } else {
            scattered = Ray::new(hit_record.point, reflected);
        }

        Some(ScatterRecord {
            scattered,
            attenuation,
        })
    }
}
