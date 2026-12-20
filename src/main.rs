use std::ops::{Add, Sub, Mul, Neg};
use std::{thread, time};

const RAMP: &[char] = &['$','@','B','%','8','&','W','M','#','*','o','a','h','k','b','d','p','q','w','m','Z','O','0','Q','L','C','J','U','Y','X','z','c','v','u','n','x','r','j','f','t','/','\\','|','(',')','1','{','}','[',']','?','-','_','+','~','<','>','i','!','l','I',';', ',', ':', '"','^','`','\'','.',];

const PI: f64 =3.1415926535897;

const HEIGHT: usize = 60;
const WIDTH: usize = 60;

#[derive(Debug, Copy, Clone)]
struct V3 {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Debug, Copy, Clone)]
struct Poly {
    p1: V3,
    p2: V3,
    p3: V3
}
// Vector implementation
impl V3 {
    fn new(x: f64, y: f64, z:f64) -> V3 {
        V3 {
            x:x,
            y:y,
            z:z,
        }
    }

    fn set(&mut self, x: f64, y: f64, z:f64) {
        self.x = x;
        self.y = y;
        self.z = z
    }

    // Returns the normal of two vectors via cross product
    fn normal(&self, other:V3) -> V3 {
        V3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    // Returns dot product of two vectors
    fn dot(&self, other:V3) -> f64 {
        self.x * other.x +  self.y * other.y + self.z * other.z
    }

    // Returns absolute value of vector
    fn abs(&self) -> f64 {
        (self.x.powf(2.0) + self.y.powf(2.0) + self.z.powf(2.0)).sqrt()
    }

    // Returns cosine similarity of two vectors, range of -1 to 1
    fn cos_sim(&self, other:V3) -> f64 {
        (self.dot(other)/(self.abs() * other.abs()))
    }

    // Rotates vector by angle radians around x axis
    fn rot_x(&mut self, angle: f64) {
        let y = self.y;
        let z = self.z;
        self.y = y * angle.cos() - z * angle.sin();
        self.z = y * angle.sin() + z * angle.cos();
    }


    // Rotates vector by angle radians around y axis
    fn rot_y(&mut self, angle: f64) {
        let x = self.x;
        let z = self.z;
        self.x = z * angle.sin() + x * angle.cos();
        self.z = z * angle.cos() - x * angle.sin();
    }

    // Rotates vector by angle radians around z axis
    fn rot_z(&mut self, angle: f64) {
        let x = self.x;
        let y = self.y;
        self.x = x * angle.cos() - y * angle.sin();
        self.y = x * angle.sin() + y * angle.cos();
    }

    fn screen_x(&self, k: f64, cam_d: f64) -> i64 {
        let z_from_cam = self.z + cam_d;
        (((self.x * k) / z_from_cam) + WIDTH as f64 / 2.0).round() as i64
    }

    fn screen_y(&self, k: f64, cam_d: f64) -> i64 {
        let z_from_cam = self.z + cam_d;
        (((self.y * k) / z_from_cam) + HEIGHT as f64 / 2.0).round() as i64
    }

}

impl Add for V3 {
    type Output = V3;
    fn add(self, other: V3) -> V3 {
        V3 {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, other: V3) -> V3 {
        V3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl Mul for V3 {
    type Output = V3;
    fn mul(self, other: V3) -> V3 {
        V3 {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}


impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        V3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl Poly {
    fn new(p1: V3, p2: V3, p3: V3) -> Poly{
        Poly{
            p1: p1,
            p2: p2,
            p3: p3,
        }
    }


    fn normal(&self) -> V3 {
        let e1 = self.p1 - self.p2;
        let e2 = self.p1 - self.p3;
        e1.normal(e2)
    }

    fn shade(&self, lighting: &V3) -> char {
        let cross = self.normal();
        let mut sim = contrast(cross.cos_sim(*lighting), 1.0);
        let idx = ((sim + 1.0) / 2.0 * RAMP.len() as f64 - 1.0 ) as usize;
        RAMP[idx]
    }

    fn rot_x(&mut self, angle: f64) {
        self.p1.rot_x(angle);
        self.p2.rot_x(angle);
        self.p3.rot_x(angle);
    }

    fn rot_y(&mut self, angle: f64) {
        self.p1.rot_y(angle);
        self.p2.rot_y(angle);
        self.p3.rot_y(angle);
    }

    fn rot_z(&mut self, angle: f64) {
        self.p1.rot_z(angle);
        self.p2.rot_z(angle);
        self.p3.rot_z(angle);
    }


}

fn contrast( base: f64, exp: f64) -> f64 {
     base.powf(exp) / (base.powf(exp) + (1.0-base).powf(exp))
}

fn cube(size: usize) -> Vec<V3> {
    let normed = size as i64 / 2;
    let mut vecs = vec![V3::new(0.0,0.0,0.0);size * size * size];
    for x in -normed..normed{
        for y in -normed..normed{
            for z in -normed..normed{
                println!("{} {} {} ", x, y, z);
            }
        }
    }
    vecs
}


fn edge_fn(a: (i64, i64), b: (i64, i64), p: (i64, i64)) -> i64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn point_in_triangle(e1: i64, e2: i64, e3: i64) -> bool {
    (e1 >= 0 && e2 >= 0 && e3 >= 0) || (e1 <= 0 && e2 <= 0 && e3 <= 0)
}

fn screen_area(p1: (i64, i64), p2: (i64, i64), p3: (i64, i64)) -> i64 {
    (p2.0 - p1.0) * (p3.1 - p1.1) - (p2.1 - p1.1) * (p3.0 - p1.0)
}



fn print_polys(polys: &mut [Poly], fps: u64, k: f64, cam_d: f64, lighting: V3,
               b_height: usize, b_width: usize, rotxps: f64, rotyps: f64, rotzps: f64) {
    let mut i: f64 = 0.0;
    let milis = 1000 / fps;
    let rotx=2.0*rotxps/fps as f64;
    let roty=2.0*rotyps/fps as f64;
    let rotz=2.0*rotzps/fps as f64;
    loop {
        i += 1.0 / fps as f64;
        let mut buffer = vec![vec![' '; b_width]; b_height];
        let mut z_buffer = vec![vec![f64::MAX; b_width]; b_height];

        for poly in polys.iter_mut() {
            let shade = poly.shade(&lighting);

            let p1 = poly.p1;
            let p2 = poly.p2;
            let p3 = poly.p3;

            /*
            let p1x = p1.screen_x(k, cam_d + cam_d/4.0 * i.sin());
            let p1y = p1.screen_y(k, cam_d + cam_d/4.0 * i.sin());
            let p2x = p2.screen_x(k, cam_d + cam_d/4.0 * i.sin());
            let p2y = p2.screen_y(k, cam_d + cam_d/4.0 * i.sin());
            let p3x = p3.screen_x(k, cam_d + cam_d/4.0 * i.sin());
            let p3y = p3.screen_y(k, cam_d + cam_d/4.0 * i.sin());
            */


            let p1x = p1.screen_x(k, cam_d);
            let p1y = p1.screen_y(k, cam_d);
            let p2x = p2.screen_x(k, cam_d);
            let p2y = p2.screen_y(k, cam_d);
            let p3x = p3.screen_x(k, cam_d);
            let p3y = p3.screen_y(k, cam_d);

            let s_area = screen_area((p1x, p1y), (p2x, p2y), (p3x, p3y));

            // clamp bounding box to the buffer so we never index out of range
            let min_x = p1x.min(p2x).min(p3x).max(0);
            let max_x = p1x.max(p2x).max(p3x).min(b_width as i64 - 1);
            let min_y = p1y.min(p2y).min(p3y).max(0);
            let max_y = p1y.max(p2y).max(p3y).min(b_height as i64 - 1);

            for x in min_x..=max_x {
                for y in min_y..=max_y {
                    let e1 = edge_fn((p1x, p1y), (p2x, p2y), (x, y));
                    let e2 = edge_fn((p2x, p2y), (p3x, p3y), (x, y));
                    let e3 = edge_fn((p3x, p3y), (p1x, p1y), (x, y));

                    if !point_in_triangle(e1, e2, e3) { continue; }

                    // weights + depth MUST be f64 — integer division would zero them
                    let w1 = e2 as f64 / s_area as f64; // weight for p1
                    let w2 = e3 as f64 / s_area as f64; // weight for p2
                    let w3 = e1 as f64 / s_area as f64; // weight for p3

                    let z_at_pixel = w1 * p1.z + w2 * p2.z + w3 * p3.z;

                    if z_at_pixel < z_buffer[y as usize][x as usize] {
                        buffer[y as usize][x as usize] = shade;
                        z_buffer[y as usize][x as usize] = z_at_pixel;
                    }
                }
            }

            poly.rot_x(PI * rotx * i.sin());
            poly.rot_y(PI * roty * i.cos());
            poly.rot_z(PI * rotz * i.sin());
        }

        print!("\x1B[2J\x1B[3J\x1B[H");
        for row in &buffer {
            let line: String = row.iter().collect();
            println!("{}", line);
        }
        thread::sleep(time::Duration::from_millis(milis));
    }
}


fn main() {
    

    
    let p_cube: &mut [Poly] = &mut [
        Poly::new(V3::new(1.0,1.0,1.0),   V3::new(1.0,-1.0,1.0),  V3::new(-1.0,1.0,1.0)),
        Poly::new(V3::new(-1.0,1.0,1.0),  V3::new(1.0,-1.0,1.0), V3::new(-1.0,-1.0,1.0)),

        Poly::new(V3::new(1.0,1.0,-1.0),   V3::new(-1.0,1.0,-1.0),  V3::new(1.0,-1.0,-1.0)),
        Poly::new(V3::new(-1.0,1.0,-1.0),  V3::new(-1.0,-1.0,-1.0), V3::new(1.0,-1.0,-1.0)),

        Poly::new(V3::new(1.0,1.0,1.0),   V3::new(-1.0,1.0,1.0),  V3::new(1.0,1.0,-1.0)),
        Poly::new(V3::new(-1.0,1.0,1.0),  V3::new(-1.0,1.0,-1.0), V3::new(1.0,1.0,-1.0)),

        Poly::new(V3::new(1.0,-1.0,1.0),   V3::new(1.0,-1.0,-1.0),  V3::new(-1.0,-1.0,1.0)),
        Poly::new(V3::new(-1.0,-1.0,1.0),  V3::new(1.0,-1.0,-1.0), V3::new(-1.0,-1.0,-1.0)),

        Poly::new(V3::new(1.0,1.0,1.0),   V3::new(1.0,1.0,-1.0),  V3::new(1.0,-1.0,1.0)),
        Poly::new(V3::new(1.0,-1.0,1.0),  V3::new(1.0,1.0,-1.0), V3::new(1.0,-1.0,-1.0)),

        Poly::new(V3::new(-1.0,1.0,1.0),   V3::new(-1.0,-1.0,1.0),  V3::new(-1.0,1.0,-1.0)),
        Poly::new(V3::new(-1.0,-1.0,1.0),  V3::new(-1.0,-1.0,-1.0), V3::new(-1.0,1.0,-1.0)),
    ];

    let test: &mut [Poly] = &mut [
        Poly::new(V3::new(1.0,1.0,1.0), V3::new(-1.0,-1.0,1.0), V3::new(1.0,1.0,-1.0)),
        Poly::new(V3::new(1.0,1.0,1.0), V3::new(-1.0,-1.0,1.0), V3::new(-1.0,-1.0,1.0)),
    ];
    
    let k: f64 = 120.0;
    let cam_d: f64 = 16.0;
    let lighting = V3::new(3.0,-2.0,1.0);
    let fps = 100;
    let rotx = 0.01;
    let roty = 0.5;
    let rotz = 0.1;
    
    print_polys(p_cube, fps, k, cam_d, lighting, HEIGHT, WIDTH, rotx, roty, rotz);
    
}


