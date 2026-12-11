use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

pub struct Camera {
    pub eye: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
    pub half_width: f32,
    pub half_height: f32,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction }
    }

    pub fn evaluate(&self, t: f32) -> Vec3 {
        self.origin + self.direction * t
    }
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, fov_y_degrees: f32, aspect: f32) -> Self {
        let theta = fov_y_degrees.to_radians();
        let half_height = (theta / 2.0).tan();
        let half_width = aspect * half_height;

        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        Self {
            eye,
            u,
            v,
            w,
            half_width,
            half_height,
        }
    }
    pub fn generate_ray(&self, s: f32, t: f32) -> Ray {
        // centering
        //s = 0 -> 2(0) -1 = -1 2d Left = 3d Left
        //d = 0 -> 1 - 2(0) = 1 2d Top = 3d Top
        let x = (2.0 * s - 1.0) * self.half_width;
        let y = (1.0 - 2.0 * t) * self.half_height;

        // u = right, v = up, w = behind
        // step into the screen with -w and then move
        // left right with u*x
        // up down with v*y
        let direction = (self.u * x + self.v * y - self.w).normalize();

        Ray {
            origin: self.eye,
            direction,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-5;

    // Helper to check floating-point vector equality within tolerance
    fn assert_vec3_approx_eq(a: Vec3, b: Vec3) {
        assert!(
            (a.x - b.x).abs() < EPSILON
                && (a.y - b.y).abs() < EPSILON
                && (a.z - b.z).abs() < EPSILON,
            "Vectors not equal:\n  left:  {:?}\n right: {:?}",
            a,
            b
        );
    }

    #[test]
    fn test_camera_basis_orthonormality() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let target = Vec3::new(0.0, 0.0, -1.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let fov_y = 90.0;
        let aspect = 1.0;

        let camera = Camera::new(eye, target, up, fov_y, aspect);

        // 1. Length checks (must be unit length)
        assert!((camera.u.length() - 1.0).abs() < EPSILON);
        assert!((camera.v.length() - 1.0).abs() < EPSILON);
        assert!((camera.w.length() - 1.0).abs() < EPSILON);

        // 2. Orthogonality checks (dot products must be ~0.0)
        assert!(camera.u.dot(camera.v).abs() < EPSILON);
        assert!(camera.u.dot(camera.w).abs() < EPSILON);
        assert!(camera.v.dot(camera.w).abs() < EPSILON);

        // 3. Direction expectations for standard setup
        // Looking down -Z: w should point along +Z, u along +X, v along +Y
        assert_vec3_approx_eq(camera.w, Vec3::new(0.0, 0.0, 1.0));
        assert_vec3_approx_eq(camera.u, Vec3::new(1.0, 0.0, 0.0));
        assert_vec3_approx_eq(camera.v, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_camera_ray_center() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let target = Vec3::new(0.0, 0.0, -1.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let fov_y = 90.0;
        let aspect = 1.0;

        let camera = Camera::new(eye, target, up, fov_y, aspect);

        // Center ray at (s=0.5, t=0.5) should fire directly straight down -Z
        let ray = camera.generate_ray(0.5, 0.5);

        assert_vec3_approx_eq(ray.origin, eye);
        assert_vec3_approx_eq(ray.direction, Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn test_camera_ray_corners() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let target = Vec3::new(0.0, 0.0, -1.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let fov_y = 90.0; // half_height = tan(45 deg) = 1.0
        let aspect = 1.0; // half_width = 1.0 * 1.0 = 1.0

        let camera = Camera::new(eye, target, up, fov_y, aspect);

        // Top-Left corner: s = 0.0, t = 0.0
        // Expected unnormalized target: x = -1.0, y = 1.0, z = -1.0
        let inv_sqrt3 = 1.0 / (3.0_f32).sqrt();
        let expected_tl = Vec3::new(-inv_sqrt3, inv_sqrt3, -inv_sqrt3);
        let ray_tl = camera.generate_ray(0.0, 0.0);
        assert_vec3_approx_eq(ray_tl.direction, expected_tl);

        // Bottom-Right corner: s = 1.0, t = 1.0
        // Expected unnormalized target: x = 1.0, y = -1.0, z = -1.0
        let expected_br = Vec3::new(inv_sqrt3, -inv_sqrt3, -inv_sqrt3);
        let ray_br = camera.generate_ray(1.0, 1.0);
        assert_vec3_approx_eq(ray_br.direction, expected_br);
    }
}
