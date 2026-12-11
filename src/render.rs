use crate::camera::{Camera, Ray};
use crate::film::{Color, Film};
use crate::optics::{fresnel, reflect, refract};
use crate::scene::Scene;
use glam::Vec3;

// settings that control the quality and look of the render
#[derive(Clone, Copy)]
pub struct RenderSettings {
    // number of rays across and down each pixel
    pub samples_per_axis: u32,
    // maximum number of times a ray can reflect or refract
    pub max_bounces: u32,
    // turn the gemstone reflection and refraction on or off
    pub enable_optics: bool,
    // convert ray tracer colors into colors a normal screen can display
    pub display_transform: bool,
    // make the finished image brighter or darker
    pub exposure: f32,
}

impl Default for RenderSettings {
    // use these settings when no custom settings are given
    fn default() -> Self {
        Self {
            samples_per_axis: 1,
            max_bounces: 16,
            enable_optics: true,
            display_transform: false,
            exposure: 1.0,
        }
    }
}

// simple render function that uses the default settings
#[allow(dead_code)]
pub fn render(camera: &Camera, scene: &Scene, film: &mut Film) {
    render_with_settings(camera, scene, film, &RenderSettings::default());
}

// main render function
pub fn render_with_settings(
    camera: &Camera,
    scene: &Scene,
    film: &mut Film,
    settings: &RenderSettings,
) {
    // make sure the settings are valid before rendering
    assert!(settings.samples_per_axis > 0 && settings.max_bounces > 0);
    assert!(settings.exposure.is_finite() && settings.exposure > 0.0);

    // shorter name for the number of samples across each pixel
    let axis = settings.samples_per_axis;

    // loop through every pixel position
    for y in 0..film.height {
        for x in 0..film.width {
            // default = black
            let mut total = Vec3::ZERO;

            // shoot evenly spaced rays inside the current pixel
            for sample_y in 0..axis {
                for sample_x in 0..axis {
                    // place the ray in the center of its small sample cell
                    let offset_x = (sample_x as f32 + 0.5) / axis as f32;
                    let offset_y = (sample_y as f32 + 0.5) / axis as f32;
                    // change the pixel position into camera coordinates from 0 to 1
                    let u = (x as f32 + offset_x) / film.width as f32;
                    let v = (y as f32 + offset_y) / film.height as f32;
                    // make one ray from the camera through this sample point
                    let ray = camera.generate_ray(u, v);
                    // add up the colors
                    total += trace(&ray, scene, settings, settings.max_bounces, 1.0, (x, y));
                }
            }
            // get the average color from all the rays in this pixel
            let mut color = total / (axis * axis) as f32;

            if settings.display_transform {
                // scale the brightness
                color *= settings.exposure;
                // tone down bright values into a range the screen can show
                color = color / (Vec3::ONE + color);
                // convert each red green and blue value for a normal screen
                color = Vec3::new(
                    linear_to_srgb(color.x),
                    linear_to_srgb(color.y),
                    linear_to_srgb(color.z),
                );
            }
            // force colors between 0 and 1
            color = color.clamp(Vec3::ZERO, Vec3::ONE);
            // store finished pixel in the image
            film.set_pixel(
                x,
                y,
                Color::new(
                    (color.x * 255.0) as u8,
                    (color.y * 255.0) as u8,
                    (color.z * 255.0) as u8,
                ),
            );
        }
    }
}

// convert one linear light value into the color format used by normal screens
fn linear_to_srgb(value: f32) -> f32 {
    // very dark colors use this small straight line section
    if value <= 0.0031308 {
        12.92 * value
    } else {
        // all other colors use the main sRGB curve
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

// move new rays a tiny amount away from a surface so they do not hit the same face again
const RAY_OFFSET: f32 = 0.0001;

// follow one ray through the scene and return the color it sees
fn trace(
    ray: &Ray,
    scene: &Scene,
    settings: &RenderSettings,
    remaining: u32,
    weight: f32,
    pixel: (u32, u32),
) -> Vec3 {
    // if path uses all bounces or is too small to visibly matter stop
    if remaining == 0 || weight < 0.001 {
        return Vec3::ZERO;
    }
    // if ray hits store its information in hit else return the background color
    let Some(hit) = scene.hit(ray, RAY_OFFSET * 0.25, f32::MAX) else {
        return background(ray.direction, scene, pixel);
    };

    // make the ray direction one unit long for the reflection and refraction math
    let direction = ray.direction.normalize();

    // check whether the ray is entering or leaving the gemstone
    let entering = direction.dot(hit.normal) < 0.0;
    // make sure normal is pointing towards the side of the surface the current ray came from
    let normal = if entering { hit.normal } else { -hit.normal };

    // only use the following section when the render and material both support optics
    if settings.enable_optics {
        if let Some(optical) = hit.material.dielectric {
            // if ray enters gemstone incident = air (1.0) and transmitted = gemstone IOR
            // if ray leaves gemstone incident = gemstone IOR and transmitted = air (1.0)
            let (incident, transmitted) = if entering {
                (1.0, optical.index_of_refraction)
            } else {
                (optical.index_of_refraction, 1.0)
            };

            // calculate the bent direction that crosses the surface
            // incident / transmitted is the ratio needed by Snell's law
            // 1.0 / 1.77 = 0.565 ; light moves from less optically dense air to denser gemstone material so ray bends
            let transmitted_direction = refract(direction, normal, incident / transmitted);
            // if refraction works use Fresnel to find the reflected amount
            // if it does not work all light reflects because of total internal reflection
            let reflection = match transmitted_direction {
                Some(_) => fresnel((-direction).dot(normal), incident, transmitted),
                None => 1.0,
            };
            // start a new reflected ray a tiny amount outside the surface
            let reflected_ray =
                Ray::new(hit.point + normal * RAY_OFFSET, reflect(direction, normal));
            // trace the reflected ray and keep only its reflection fraction of color
            let mut color = reflection
                * trace(
                    &reflected_ray,
                    scene,
                    settings,
                    remaining - 1,
                    weight * reflection,
                    pixel,
                );
            if let Some(refracted_direction) = transmitted_direction {
                // start a new refracted ray a tiny amount inside the surface
                let refracted_ray = Ray::new(hit.point - normal * RAY_OFFSET, refracted_direction);
                // trace the refracted ray and add the part that did not reflect
                color += (1.0 - reflection)
                    * trace(
                        &refracted_ray,
                        scene,
                        settings,
                        remaining - 1,
                        weight * (1.0 - reflection),
                        pixel,
                    );
            }
            // if the ray is exiting it traveled through the gemstone so absorb some color
            if !entering {
                color *= optical.transmittance(hit.t * ray.direction.length());
            }
            return color;
        }
    }

    // use a texture color when there is one otherwise use the material color
    let surface_color = match hit.texture_sample {
        Some((texture, uv)) => {
            // change the texture coordinates into whole pixel positions in the texture image
            let texture_x = ((uv.x * texture.width() as f32) as u32).min(texture.width() - 1);
            let texture_y = ((uv.y * texture.height() as f32) as u32).min(texture.height() - 1);
            let [red, green, blue] = texture.get_pixel(texture_x, texture_y).0;
            Vec3::new(red as f32, green as f32, blue as f32) / 255.0
        }
        None => hit.material.diffuse_color,
    };
    // begin with the soft ambient light that reaches every surface
    let mut color = surface_color * scene.ambient_light;
    // add the direct light from every point light in the scene
    for light in &scene.lights {
        let to_light = light.position - hit.point;
        let distance = to_light.length();
        // skip a light sitting directly on the surface to avoid dividing by zero
        if distance <= RAY_OFFSET {
            continue;
        }
        let shadow_ray = Ray::new(hit.point + normal * RAY_OFFSET, to_light / distance);
        // only add this light when another object is not blocking it
        if scene
            .hit(&shadow_ray, RAY_OFFSET * 0.25, distance - RAY_OFFSET)
            .is_none()
        {
            color += hit.material.shade_pixel(
                hit.point,
                normal,
                -direction,
                light.position,
                light.color,
                surface_color,
            );
        }
    }
    // return the finished opaque surface color
    color
}

// choose the background color for rays that miss every object
fn background(direction: Vec3, scene: &Scene, pixel: (u32, u32)) -> Vec3 {
    if scene.studio {
        // make bright ceiling panels so the gemstone facets have something to reflect
        let direction = direction.normalize();
        let mut color = Vec3::splat(0.025 + 0.12 * direction.y.max(0.0));
        if direction.y > 0.0 {
            let ceiling_x = direction.x / direction.y;
            let ceiling_z = direction.z / direction.y;
            // use different panels so different facets reflect different bright shapes
            if ceiling_x.abs() < 0.38 && ceiling_z.abs() < 1.7 {
                color += Vec3::new(4.0, 3.8, 3.6);
            }
            if (ceiling_x + 1.4).abs() < 0.28 && ceiling_z.abs() < 1.0 {
                color += Vec3::new(2.6, 2.8, 3.2);
            }
            if (ceiling_x - 1.1).abs() < 0.45 && (ceiling_z + 0.7).abs() < 0.5 {
                color += Vec3::splat(3.0);
            }
        }
        return color;
    }
    if scene.starfield {
        // use the old pixel based star pattern for the earlier scenes
        let mut hash = pixel.0.wrapping_mul(0x9E37_79B1) ^ pixel.1.wrapping_mul(0x85EB_CA77);
        hash ^= hash >> 16;
        hash = hash.wrapping_mul(0x7FEB_352D);
        hash ^= hash >> 15;
        return if hash % 2_500 == 0 {
            Vec3::splat(0.45 + 0.55 * ((hash >> 24) as f32 / 255.0))
        } else {
            Vec3::ZERO
        };
    }
    Vec3::new(0.1, 0.1, 0.15)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;
    use crate::sphere::Sphere;

    #[test]
    fn test_render_empty_scene_background() {
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 90.0, 1.0);
        let mut film = Film::new(3, 3);
        render(&camera, &Scene::new(), &mut film);
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(film.get_pixel(x, y), Color::new(25, 25, 38));
            }
        }
    }

    #[test]
    fn clear_solid_preserves_constant_background_and_absorption_darkens_it() {
        let settings = RenderSettings {
            max_bounces: 24,
            ..RenderSettings::default()
        };
        let ray = Ray::new(Vec3::new(0.0, 0.0, 3.0), -Vec3::Z);
        let make_scene = |absorption| {
            let mut scene = Scene::new();
            scene.shapes.push(Box::new(Sphere {
                center: Vec3::ZERO,
                radius: 1.0,
                texture: None,
                material: Material::gemstone(Vec3::ONE, 1.5, absorption),
            }));
            scene
        };
        let clear = make_scene(Vec3::ZERO);
        let clear_color = trace(&ray, &clear, &settings, 24, 1.0, (0, 0));
        assert!((clear_color - Vec3::new(0.1, 0.1, 0.15)).length() < 0.001);
        let tinted = make_scene(Vec3::new(1.0, 0.0, 0.0));
        let tinted_color = trace(&ray, &tinted, &settings, 24, 1.0, (0, 0));
        assert!(tinted_color.x < clear_color.x * 0.3);
        assert!((tinted_color.y - clear_color.y).abs() < 0.001);
        let shallow = trace(&ray, &clear, &settings, 1, 1.0, (0, 0));
        assert_eq!(shallow, Vec3::ZERO);
    }
}
