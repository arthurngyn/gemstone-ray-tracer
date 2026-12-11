// include the files that make up the ray tracer
mod camera;
mod film;
mod gemstone;
mod material;
mod optics;
mod plane;
mod polymesh;
mod render;
mod scene;
mod shape;
// keep the older sphere module available for its existing tests
#[cfg(test)]
mod sphere;

// bring the types and tools used to build and save the gemstone scene into this file
use camera::Camera;
use film::Film;
use gemstone::BrilliantCut;
use glam::Vec3;
use material::Material;
use plane::Plane;
use render::{RenderSettings, render_with_settings};
use scene::{PointLight, Scene};
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

// store the command line choices that control a render
struct Options {
    mode: String,
    width: u32,
    height: u32,
    samples_per_axis: u32,
    bounces: u32,
    output: PathBuf,
}

impl Options {
    // read command line choices and report mistakes before rendering
    fn parse() -> Result<Option<Self>, Box<dyn Error>> {
        let mut options = Self {
            mode: "hero".to_owned(),
            width: 960,
            height: 600,
            samples_per_axis: 2,
            bounces: 24,
            output: PathBuf::from("renders"),
        };
        // skip the program name and read the remaining command line words
        let mut arguments = std::env::args().skip(1);
        while let Some(argument) = arguments.next() {
            if argument == "--help" || argument == "-h" {
                println!(
                    "Gemstone renderer\n\
                    --mode hero|baseline|artifact|angle|all\n\
                    --width 32..4096 --height 32..4096\n\
                    --samples 1|4|9|16|25|36|49|64\n\
                    --bounces 1..32 --output DIRECTORY\n\
                    Defaults: hero, 960x600, 4 samples, 24 bounces, renders/"
                );
                return Ok(None);
            }
            // each setting name needs a value after it
            let value = arguments
                .next()
                .ok_or_else(|| format!("Missing value after {argument}"))?;
            match argument.as_str() {
                "--mode" => options.mode = value,
                "--width" => options.width = value.parse()?,
                "--height" => options.height = value.parse()?,
                "--samples" => {
                    // read total samples then turn it into samples across one axis
                    let samples: u32 = value.parse()?;
                    let axis = (samples as f64).sqrt() as u32;
                    if !(1..=8).contains(&axis) || axis * axis != samples {
                        return Err("Samples must be 1, 4, 9, 16, 25, 36, 49, or 64".into());
                    }
                    options.samples_per_axis = axis;
                }
                "--bounces" => options.bounces = value.parse()?,
                "--output" => options.output = PathBuf::from(value),
                _ => return Err(format!("Unknown option: {argument}").into()),
            }
        }
        // only allow the render modes created for this project
        if !["hero", "baseline", "artifact", "angle", "all"].contains(&options.mode.as_str()) {
            return Err("Choose hero, baseline, artifact, angle, or all".into());
        }
        if !(32..=4096).contains(&options.width) || !(32..=4096).contains(&options.height) {
            return Err("Image dimensions must be between 32 and 4096".into());
        }
        if !(1..=32).contains(&options.bounces) {
            return Err("The bounce limit must be between 1 and 32".into());
        }
        Ok(Some(options))
    }
}

// build the three stones and the studio floor for the final project scene
fn gemstone_scene() -> (Scene, usize) {
    let mut scene = Scene::new();
    // use ceiling panels in the background for gemstone reflections
    scene.studio = true;
    scene.ambient_light = Vec3::splat(0.12);
    scene.shapes.push(Box::new(Plane {
        center: Vec3::ZERO,
        normal: Vec3::Y,
        material: Material::opaque(Vec3::new(0.075, 0.09, 0.12), Vec3::splat(0.04), 48.0),
    }));
    // each entry gives one stone its position cut settings and optical material
    // absorption values control which red green and blue colors fade inside a stone
    // sapphire and emerald use one approximate IOR even though real stones are more complex
    let stones = [
        (
            Vec3::new(-2.25, 0.03, 0.0),
            BrilliantCut {
                radius: 1.0,
                table_ratio: 0.55,
                crown_angle_degrees: 36.0,
                pavilion_angle_degrees: 42.5,
                rotation_degrees: 12.0,
            },
            Material::gemstone(
                Vec3::new(0.08, 0.25, 0.75),
                1.77,
                Vec3::new(1.5, 0.55, 0.07),
            ),
        ),
        (
            Vec3::new(0.0, 0.03, 0.0),
            BrilliantCut {
                radius: 1.0,
                table_ratio: 0.56,
                crown_angle_degrees: 34.5,
                pavilion_angle_degrees: 40.75,
                rotation_degrees: 28.0,
            },
            Material::gemstone(Vec3::new(0.8, 0.3, 0.5), 2.42, Vec3::new(0.07, 0.6, 0.24)),
        ),
        (
            Vec3::new(2.25, 0.03, 0.0),
            BrilliantCut {
                radius: 1.0,
                table_ratio: 0.60,
                crown_angle_degrees: 32.0,
                pavilion_angle_degrees: 42.0,
                rotation_degrees: -8.0,
            },
            Material::gemstone(Vec3::new(0.08, 0.65, 0.3), 1.58, Vec3::new(1.3, 0.08, 0.7)),
        ),
    ];
    // build each stone mesh and count its triangles for the measurements file
    let mut triangle_count = 0;
    for (bottom, cut, material) in stones {
        let mesh = cut.mesh(bottom, material);
        triangle_count += mesh.triangles.len();
        scene.shapes.push(Box::new(mesh));
    }
    // this main light illuminates the floor and the opaque comparison render
    scene.lights.push(PointLight {
        position: Vec3::new(-3.0, 7.0, 4.0),
        color: Vec3::new(1.2, 1.15, 1.1),
    });
    (scene, triangle_count)
}

// render one image and save information about the render time
fn save_render(
    scene: &Scene,
    triangles: usize,
    options: &Options,
    mode: &str,
) -> Result<(), Box<dyn Error>> {
    // start with the command line quality settings for a normal gemstone render
    let mut settings = RenderSettings {
        samples_per_axis: options.samples_per_axis,
        max_bounces: options.bounces,
        enable_optics: true,
        display_transform: true,
        exposure: 1.0,
    };
    if mode == "baseline" {
        settings.enable_optics = false;
    }
    // stop too early on purpose to show the dark unfinished bounce artifact
    if mode == "artifact" {
        settings.max_bounces = 2;
    }
    // use a side camera only for the alternate angle image
    let eye = if mode == "angle" {
        Vec3::new(5.4, 4.6, 8.5)
    } else {
        Vec3::new(0.0, 5.7, 8.2)
    };
    // create a camera that looks toward the middle of the three stones
    let camera = Camera::new(
        eye,
        Vec3::new(0.0, 0.65, 0.0),
        Vec3::Y,
        34.0,
        options.width as f32 / options.height as f32,
    );
    let mut film = Film::new(options.width, options.height);
    // give the low bounce image a more descriptive filename
    let filename = if mode == "artifact" {
        "artifact_low_bounces.png".to_owned()
    } else {
        format!("{mode}.png")
    };
    let path = options.output.join(filename);
    println!(
        "Rendering {} at {}x{} with {} samples and {} bounces...",
        path.display(),
        options.width,
        options.height,
        settings.samples_per_axis.pow(2),
        settings.max_bounces
    );
    // start the timer then render the image into the film
    let started = Instant::now();
    render_with_settings(&camera, scene, &mut film, &settings);
    // stop the timer before saving so it measures rendering only
    let seconds = started.elapsed().as_secs_f64();
    film.write_png(
        path.to_str()
            .ok_or("Output path contains unsupported characters")?,
    )?;
    println!("Saved {} in {:.3} render seconds.", path.display(), seconds);
    // open the measurements file and add a header if this is the first result
    let log_path = options.output.join("measurements.csv");
    let needs_header = !log_path.exists() || log_path.metadata()?.len() == 0;
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;
    // get the processor name when Windows provides one
    let hardware = std::env::var("PROCESSOR_IDENTIFIER")
        .unwrap_or_else(|_| "processor model unavailable".to_owned())
        .replace(',', " ");
    // record whether this run used the slower debug build or faster release build
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    if needs_header {
        writeln!(
            log,
            "mode,width,height,samples_per_pixel,max_bounces,triangles,threads,architecture,hardware,profile,render_seconds"
        )?;
    }
    writeln!(
        log,
        "{mode},{},{},{},{},{triangles},1,{},{hardware},{profile},{seconds:.6}",
        options.width,
        options.height,
        settings.samples_per_axis.pow(2),
        settings.max_bounces,
        std::env::consts::ARCH
    )?;
    Ok(())
}

// start the program and pass any file or argument errors back to Rust
fn main() -> Result<(), Box<dyn Error>> {
    let Some(options) = Options::parse()? else {
        return Ok(());
    };
    // make the output folder when it does not already exist
    fs::create_dir_all(&options.output)?;
    let (scene, triangles) = gemstone_scene();
    println!("Scene contains three stones, {triangles} triangles, and one floor.");
    // render all four comparison images or only the one mode requested
    if options.mode == "all" {
        for mode in ["baseline", "artifact", "hero", "angle"] {
            save_render(&scene, triangles, &options, mode)?;
        }
    } else {
        save_render(&scene, triangles, &options, &options.mode)?;
    }
    Ok(())
}
