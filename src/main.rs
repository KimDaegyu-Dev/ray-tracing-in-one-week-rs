mod camera;
mod hitable;
mod material;
mod ray;
mod vec3;
use rand::{Rng, rng};

use crate::camera::Camera;
use crate::hitable::{Hitable, HitableList, Sphere};
use crate::material::{Dielectric, Lambertian, Material, Metal};
use crate::vec3::{Point3, Vec3, dot};
use crate::{ray::Ray, vec3::Color};
use std::f32::INFINITY;
use std::f32::consts::PI;
use std::sync::Arc;
use std::{
    fs::File,
    io::{BufWriter, Write},
};

fn main() {
    //렌더링하는데 i9-13900K에서 사용률 13% 했을때 33분 30초 걸림
    write_ppm("random_scene", 1200, 800, 10);
}
fn color(r: &Ray, world: &HitableList, depth: u32) -> Color {
    // Shadow Acne 문제 해결을 위한 t_min = 0.001
    if let Some(temp) = world.hit(r, 0.001, INFINITY)
        && depth < 50
    {
        if let Some(scatter_record) = temp.material.scatter(r, &temp) {
            return scatter_record.attenuation * color(&scatter_record.scattered, world, depth + 1);
        }
        return Vec3::new(0.0, 0.0, 0.0);
    } else {
        // 배경 그리기
        let unit_direction = Vec3::unit_vector(r.direction());
        let t = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - t) * Vec3::new(1.0, 1.0, 1.0) + t * Vec3::new(0.5, 0.7, 1.0)
    }
}

fn random_in_unit_sphere() -> Vec3 {
    let mut rng = rng();
    loop {
        let p =
            2.0 * Vec3::new(
                rng.random::<f32>(),
                rng.random::<f32>(),
                rng.random::<f32>(),
            ) - Vec3::new(1.0, 1.0, 1.0);

        if dot(p, p) < 1.0 {
            return p;
        }
    }
}
fn write_ppm(file_name: &str, nx: u32, ny: u32, ns: u32) -> () {
    let dist_path = format!("./ppm_dist/{file_name}.ppm");
    let file = File::create(dist_path).unwrap();
    let mut out = BufWriter::new(file);

    writeln!(out, "P3").unwrap();
    writeln!(out, "{} {}", nx, ny).unwrap();
    writeln!(out, "255").unwrap();

    let lookfrom = Vec3::new(13.0, 2.0, 3.0);
    let lookat = Vec3::new(0.0, 0.0, 0.0);
    // let dist_to_focus = (lookfrom - lookat).length();
    let dist_to_focus = 10.0;
    let aperture = 0.1;
    let camera = Camera::new(
        lookfrom,
        lookat,
        Vec3::new(0.0, 1.0, 0.0),
        20.0,
        nx as f32 / ny as f32,
        aperture,
        dist_to_focus,
    );

    let world = random_scene();
    // let mut world = HitableList::default();

    // world.add(Sphere::new(
    //     Point3::new(0.0, 0.0, -1.0),
    //     0.5,
    //     Arc::new(Lambertian::new(Color::new(0.8, 0.3, 0.3))),
    // ));

    // world.add(Sphere::new(
    //     Point3::new(0.0, -100.5, -1.0),
    //     100.0,
    //     Arc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0))),
    // ));

    // world.add(Sphere::new(
    //     Point3::new(1.0, 0.0, -1.0),
    //     0.5,
    //     Arc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 1.0)),
    // ));

    // world.add(Sphere::new(
    //     Vec3::new(-1.0, 0.0, -1.0),
    //     -0.45,
    //     Arc::new(Dielectric::new(1.5)),
    // ));

    // let R = PI / 4.0;
    // world.add(Sphere::new(
    //     Point3::new(-R, 0.0, -1.0),
    //     R,
    //     Arc::new(Lambertian::new(Color::new(0.0, 0.0, 1.0))),
    // ));
    // world.add(Sphere::new(
    //     Point3::new(R, 0.0, -1.0),
    //     R,
    //     Arc::new(Lambertian::new(Color::new(1.0, 0.0, 0.0))),
    // ));
    let mut rng = rng();
    for j in (0..ny).rev() {
        for i in 0..nx {
            let mut col = Color::new(0.0, 0.0, 0.0);
            for _ in 0..ns {
                let u = (i as f32 + rng.random::<f32>()) / nx as f32;
                let v = (j as f32 + rng.random::<f32>()) / ny as f32;
                let r = camera.get_ray(u, v);
                col += color(&r, &world, 0);
            }
            col /= ns as f32;
            // 감마 보정(gamma correction), 1/감마 제곱 승을 해도 되는데, 간단히 1/2
            col = Vec3::new(col.x().sqrt(), col.y().sqrt(), col.z().sqrt());
            let ir = (255.99 * col[0]) as i32;
            let ig = (255.99 * col[1]) as i32;
            let ib = (255.99 * col[2]) as i32;
            writeln!(out, "{} {} {}", ir, ig, ib).unwrap();
        }
    }
}

pub fn random_scene() -> HitableList {
    let mut rng = rand::rng();

    let mut world = HitableList::default();

    // ground
    let ground_mat: Arc<dyn Material> = Arc::new(Lambertian::new(Vec3::new(0.5, 0.5, 0.5)));
    world.add(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_mat,
    ));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat: f32 = rng.random(); // [0, 1)
            let center = Point3::new(
                a as f32 + 0.9 * rng.random::<f32>(),
                0.2,
                b as f32 + 0.9 * rng.random::<f32>(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // diffuse
                    let albedo = Vec3::new(
                        rng.random::<f32>() * rng.random::<f32>(),
                        rng.random::<f32>() * rng.random::<f32>(),
                        rng.random::<f32>() * rng.random::<f32>(),
                    );
                    let mat: Arc<dyn Material> = Arc::new(Lambertian::new(albedo));
                    world.add(Sphere::new(center, 0.2, mat));
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo = Vec3::new(
                        0.5 * (1.0 + rng.random::<f32>()),
                        0.5 * (1.0 + rng.random::<f32>()),
                        0.5 * (1.0 + rng.random::<f32>()),
                    );
                    let fuzz = 0.5 * rng.random::<f32>();
                    let mat: Arc<dyn Material> = Arc::new(Metal::new(albedo, fuzz));
                    world.add(Sphere::new(center, 0.2, mat));
                } else {
                    // glass
                    let mat: Arc<dyn Material> = Arc::new(Dielectric::new(1.5));
                    world.add(Sphere::new(center, 0.2, mat));
                }
            }
        }
    }

    // 3 big spheres
    world.add(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        Arc::new(Dielectric::new(1.5)),
    ));
    world.add(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        Arc::new(Lambertian::new(Vec3::new(0.4, 0.2, 0.1))),
    ));
    world.add(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        Arc::new(Metal::new(Vec3::new(0.7, 0.6, 0.5), 0.0)),
    ));

    world
}
