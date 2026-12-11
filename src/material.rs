use glam::Vec3;

// store the properties that make a clear object bend and absorb light
#[derive(Debug, Clone, Copy)]
pub struct Dielectric {
    // controls how much the material bends light compared with air
    pub index_of_refraction: f32,
    // controls how quickly red green and blue light fade inside the material
    pub absorption: Vec3,
}

impl Dielectric {
    // calculate how much of each color is left after light travels through the material
    pub fn transmittance(self, distance: f32) -> Vec3 {
        // Beer's law makes each color fade more as the inside distance gets longer
        (-self.absorption * distance).exp()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Material {
    // base color used by the normal opaque lighting model
    pub diffuse_color: Vec3,
    pub specular_color: Vec3,
    // high number makes a small sharp highlight and low number makes a wide highlight
    pub shininess: f32,
    // no optical data means this object uses the normal opaque shading
    pub dielectric: Option<Dielectric>,
}

impl Material {
    // make a normal solid surface that uses the original lighting model
    pub fn opaque(diffuse_color: Vec3, specular_color: Vec3, shininess: f32) -> Self {
        Self {
            diffuse_color,
            specular_color,
            shininess,
            dielectric: None,
        }
    }

    // make a gemstone while keeping a base color for the opaque comparison render
    pub fn gemstone(color: Vec3, index_of_refraction: f32, absorption: Vec3) -> Self {
        // make sure the optical values are valid before tracing rays
        assert!(index_of_refraction.is_finite() && index_of_refraction > 0.0);
        assert!(absorption.is_finite() && absorption.min_element() >= 0.0);
        Self {
            diffuse_color: color,
            specular_color: Vec3::splat(0.4),
            shininess: 96.0,
            dielectric: Some(Dielectric {
                index_of_refraction,
                absorption,
            }),
        }
    }

    // calculate the direct diffuse and shiny light on a normal opaque surface
    pub fn shade_pixel(
        &self,
        hit_point: Vec3,
        normal: Vec3,
        view_dir: Vec3,
        light_pos: Vec3,
        light_color: Vec3,
        // use this color because textures can replace the material diffuse color
        surface_color: Vec3,
    ) -> Vec3 {
        // find the direction from the surface to the light
        let light_dir = (light_pos - hit_point).normalize();
        // 1 means the surface faces the light and is brightest while 0 means no direct light
        let diff = normal.dot(light_dir).max(0.0);
        let diffuse = surface_color * diff * light_color;

        // find the direction halfway between the light and the camera
        let half_dir = (light_dir + view_dir).normalize();
        let spec = normal.dot(half_dir).max(0.0).powf(self.shininess);
        let specular = self.specular_color * spec * light_color;

        // add the diffuse color and shiny highlight together
        diffuse + specular
    }
}

#[test]
fn test_diffuse_light_directly_above_surface() {
    let material = Material {
        diffuse_color: Vec3::new(1.0, 0.0, 0.0),
        specular_color: Vec3::ZERO,
        shininess: 32.0,
        dielectric: None,
    };


    let result = material.shade_pixel(
        Vec3::ZERO,
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 10.0, 0.0),
        Vec3::ONE,
        material.diffuse_color,
    );

    assert!((result - Vec3::new(1.0, 0.0, 0.0)).length() < 0.0001);
}
