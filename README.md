# Faceted Gemstones

Arthur Nguyen, CS 116A final project.
  
Quick Note: I totally forgot about the github part of the rubric hence why my github repo is delayed and the entire project is committed at once. I've been working on the code since 12/2/26 but since I'm solo, it was easy for me to just work on the project and save it on my local machine not really needing to push code to a repo for a teamate to pick up on. However, I take 100% fault for not reading the rubric thoroughly enough and expect to be marked down for it. 

Narrated Demo: https://www.youtube.com/watch?v=1Hg2Ye3K_Vc 

This project extends the course Rust ray tracer with procedurally generated round brilliant gemstones. From left to right, the scene contains sapphire, pink diamond, and emerald. Each stone has 41 shared vertices and 78 triangles, for 234 triangles in total. The studio floor is an analytic plane.

The implementation builds on Refraction, Meshes, Mesh Rendering, and Sampling. It uses the existing camera, film, triangle intersection, scene traversal, and Blinn-Phong shading code.

## Build and run

Install a current stable Rust toolchain with Cargo and the native compiler tools required by Rust on your platform. The project uses Rust edition 2024. Development and validation used rustc 1.97.1 on Windows ARM64. The first build downloads the dependencies in Cargo.lock and needs internet access.

Run these commands from the folder containing Cargo.toml.

```powershell
cargo test --locked
cargo run --release --locked
```

The default command saves renders/hero.png at 960 by 600 pixels with four samples per pixel and a maximum of 24 surface interactions. The executable prints the output path and render time.

Generate all four final images with matching quality settings.

```powershell
cargo run --release --locked -- --mode all --width 1280 --height 800 --samples 16 --bounces 24
```

Use a small preview while changing the scene.

```powershell
cargo run --release --locked -- --mode hero --width 480 --height 300 --samples 1 --output preview
```

Show all supported arguments.

```powershell
cargo run --release --locked -- --help
```

| Argument | Meaning |
| --- | --- |
| --mode hero | Render all three refractive stones from the front |
| --mode baseline | Use the original opaque shading on the same geometry |
| --mode artifact | Reproduce the dark-interior artifact with only two interactions |
| --mode angle | Render the refractive scene from an angled camera |
| --mode all | Produce baseline, artifact, hero, and angle images |
| --width and --height | Set each image dimension between 32 and 4096 pixels |
| --samples | Use 1, 4, 9, 16, 25, 36, 49, or 64 samples per pixel |
| --bounces | Limit surface interactions to a value from 1 through 32 |
| --output | Choose the output folder |

Existing image filenames are overwritten when you render into the same folder. Measurements are appended to that folder's measurements.csv. Use another output folder when preserving an earlier run.

## Images

| File | What it demonstrates |
| --- | --- |
| renders/hero.png | The completed gemstone material |
| renders/baseline.png | The same camera, shapes, lights, sampling, and display transform with opaque Blinn-Phong shading |
| renders/artifact_low_bounces.png | Internal paths cut off after two interactions |
| renders/angle.png | A second view of the closed meshes and internal reflections |

The hero image also serves as the corrected version of the shallow-recursion artifact. The artifact deliberately uses two interactions, while the supplied final hero uses 24. The artifact image is a controlled reproduction of a failure mode.

All four supplied images are 1280 by 800 pixels with 16 samples per pixel. The artifact is deliberately limited to two interactions. The other supplied images use a limit of 24.

## How the renderer works

1. The cut generator makes an eight-corner table, a sixteen-corner upper girdle, a sixteen-corner lower girdle, and a bottom tip. Cut angles determine the crown and pavilion heights. The girdle has a small thickness.
2. Triangle winding and one normal per triangle keep the faces outward and flat. Each mesh is closed, allowing rays to enter and exit.
3. At a gemstone hit, the dot product with the outward normal identifies entry or exit. The current scene uses separate stones in air.
4. Snell's law computes the transmitted direction. An impossible transmitted direction produces total internal reflection.
5. Schlick's approximation divides the contribution between reflection and transmission. Reflected and transmitted rays start on opposite sides of the boundary to avoid hitting the same surface immediately.
6. Each segment traveled inside a stone is attenuated by the componentwise Beer-Lambert expression exp(-absorption * distance). Longer paths absorb more light.
7. Miss rays sample procedural bright ceiling panels and dark surroundings. The floor and baseline objects use the existing direct-light shading and shadow rays.
8. A regular grid of subpixel samples smooths edges. Averaging happens in linear light. Exposure, Reinhard tone mapping, and sRGB encoding prepare the final PNG.

The bounce limit and a branch contribution threshold of 0.001 bound the recursive work. Paths stopped by these limits return black, so finite depth and pruning introduce a small approximation.

## Materials and scene units

| Material | Scalar refractive index | Red absorption | Green absorption | Blue absorption |
| --- | --- | --- | --- | --- |
| Sapphire | 1.77 | 1.50 | 0.55 | 0.07 |
| Pink diamond | 2.42 | 0.07 | 0.60 | 0.24 |
| Emerald | 1.58 | 1.30 | 0.08 | 0.70 |

Absorption coefficients are artistic RGB values per scene unit. They are chosen to make the materials visibly different. Each stone has a radius of one scene unit. The geometry is a simplified brilliant-style cut with explicit proportions.

The scalar index approximates sapphire and emerald without modeling their birefringence. This renderer uses a recursive RGB Whitted model with Fresnel blending. It does not implement spectral dispersion, photon-mapped caustics, nested or touching dielectric objects, or full global illumination. Direct-light shadow rays treat gemstone blockers as opaque. Ceiling panels supply the reflected and refracted surroundings, while a separate point light illuminates the floor.

## Source map

| File | Responsibility |
| --- | --- |
| src/gemstone.rs | Generate closed cut geometry and flat normals |
| src/material.rs | Store opaque and optical properties and calculate absorption |
| src/optics.rs | Calculate reflection, refraction, and Fresnel weights |
| src/render.rs | Trace recursive rays, sample pixels, shade surfaces, and encode display colors |
| src/main.rs | Parse arguments, build the studio, position cameras, save images, and log timings |
| src/polymesh.rs | Intersect rays with the existing triangle meshes |
| src/scene.rs | Find the closest shape hit |
| src/shape.rs | Share the intersection record and shape interface |
| src/camera.rs | Generate camera rays |
| src/film.rs | Store pixels and write PNG files |
| src/plane.rs | Intersect the studio floor |
| src/sphere.rs | Retain earlier sphere intersection tests and test clear-solid transport |
| src/obj_loader.rs | Retain the earlier OBJ loader source, which the procedural scene does not require |

New geometry and optics include plain-English comments. The course mesh, camera, film, and intersection code supply the foundation.

## Verification and measurements

Run cargo test --locked to check the existing renderer and the new optical cases. Tests check mesh closure and winding, flat normals, entry and exit, known reflected and refracted directions, total internal reflection, Fresnel limits, distance-dependent absorption, and clear-solid transport through the recursive renderer.

Each render appends its mode, dimensions, samples, bounce limit, triangle count, render thread count, processor architecture, available processor label, build profile, and render time to measurements.csv. Timing surrounds the rendering call and excludes PNG writing. Each supplied measurement is one run.

The implementation uses one render thread. The supplied measurements were taken with an optimized release build on Windows ARM64. The available processor label was ARMv8 (64-bit) Family 8 Model 1 Revision 201, Qualcomm Technologies Inc. Timings depend on hardware and system load.

## Academic references

1. Turner Whitted. 1980. An Improved Illumination Model for Shaded Display. Communications of the ACM 23(6), 343-349. The recursive reflection and transmission tree follows this approach. Its implementation is in src/render.rs. https://doi.org/10.1145/358876.358882
2. Christophe Schlick. 1994. An Inexpensive BRDF Model for Physically-Based Rendering. Computer Graphics Forum 13(3), 233-246. The angle-dependent Fresnel approximation is implemented in src/optics.rs. https://doi.org/10.1111/1467-8659.1330233
3. Matt Pharr, Wenzel Jakob, and Greg Humphreys. 2023. Physically Based Rendering, fourth edition. Sections 9.3 and 11.2 support the refraction, critical-angle handling, and Beer-Lambert attenuation used in src/optics.rs, src/material.rs, and src/render.rs. https://www.pbr-book.org/4ed/contents

The scalar sapphire and diamond indices follow the table in section 9.3 of Physically Based Rendering. The emerald index approximates the range given by GIA. https://www.gia.edu/emerald

## Assets and responsibility

Arthur Nguyen is responsible for the solo project. All current gemstone geometry and studio surroundings are generated by the program. The scene requires no downloaded models, textures, or environment maps. The image and glam crates handle image output and vector mathematics.

The repository supplies the implementation, renders, and measurements. The course poster, narrated video, live presentation, and repository submission remain separate final-project deliverables.

