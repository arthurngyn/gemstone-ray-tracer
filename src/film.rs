use image::{Rgb, RgbImage};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

pub struct Film {
    pub width: u32,
    pub height: u32,
    pixels: Vec<Color>,
}

impl Film {
    //create a new blank film
    pub fn new(width: u32, height: u32) -> Self {
        let default_color = Color::new(0, 0, 0);
        Self {
            width,
            height,
            pixels: vec![default_color; (width * height) as usize],
        }
    }

    // y * width + x
    // skips past the rows and then steps across to the pixel
    // make sure its in bound otherwise it'll crash
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x < self.width && y < self.height {
            self.pixels[(y * self.width + x) as usize] = color;
        }
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        self.pixels[(y * self.width + x) as usize]
    }

    // copy all the pixels to the image and then save it
    pub fn write_png(&self, path: &str) -> Result<(), image::ImageError> {
        let mut img = RgbImage::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.get_pixel(x, y);
                img.put_pixel(x, y, Rgb([c.r, c.g, c.b]));
            }
        }
        img.save(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_film_initialization() {
        let film = Film::new(10, 5);

        assert_eq!(film.width, 10);
        assert_eq!(film.height, 5);

        // Verify default color is black (0, 0, 0) across all entries
        let black = Color::new(0, 0, 0);
        for y in 0..film.height {
            for x in 0..film.width {
                assert_eq!(film.get_pixel(x, y), black);
            }
        }
    }

    #[test]
    fn test_film_set_get_corners() {
        let mut film = Film::new(4, 3);
        let red = Color::new(255, 0, 0);
        let green = Color::new(0, 255, 0);
        let blue = Color::new(0, 0, 255);
        let white = Color::new(255, 255, 255);

        // Set the 4 extreme boundaries
        film.set_pixel(0, 0, red); // Top-left
        film.set_pixel(film.width - 1, 0, green); // Top-right
        film.set_pixel(0, film.height - 1, blue); // Bottom-left
        film.set_pixel(film.width - 1, film.height - 1, white); // Bottom-right

        assert_eq!(film.get_pixel(0, 0), red);
        assert_eq!(film.get_pixel(film.width - 1, 0), green);
        assert_eq!(film.get_pixel(0, film.height - 1), blue);
        assert_eq!(film.get_pixel(film.width - 1, film.height - 1), white);

        // Ensure an untouched neighbor remains black
        assert_eq!(film.get_pixel(1, 1), Color::new(0, 0, 0));
    }

    #[test]
    fn test_film_out_of_bounds_set_does_not_panic() {
        let mut film = Film::new(4, 4);
        let red = Color::new(255, 0, 0);

        // These should be safely ignored by the guard condition
        film.set_pixel(4, 0, red); // x == width (out of bounds)
        film.set_pixel(0, 4, red); // y == height (out of bounds)
        film.set_pixel(100, 100, red);

        // Confirm buffer contents were unaffected
        assert_eq!(film.get_pixel(0, 0), Color::new(0, 0, 0));
        assert_eq!(film.get_pixel(3, 3), Color::new(0, 0, 0));
    }

    #[test]
    fn test_film_write_png_roundtrip() {
        let mut film = Film::new(2, 2);
        let test_color = Color::new(128, 64, 32);
        film.set_pixel(0, 0, test_color);

        let test_path = "test_film_output.png";

        // Save image to disk
        let result = film.write_png(test_path);
        assert!(result.is_ok(), "Failed to save PNG: {:?}", result.err());

        // Read it back with the image crate to verify contents
        let loaded_img = image::open(test_path)
            .expect("Failed to open saved test PNG")
            .to_rgb8();

        assert_eq!(loaded_img.width(), 2);
        assert_eq!(loaded_img.height(), 2);

        let pixel = loaded_img.get_pixel(0, 0);
        assert_eq!(pixel.0, [128, 64, 32]);

        let default_pixel = loaded_img.get_pixel(1, 1);
        assert_eq!(default_pixel.0, [0, 0, 0]);

        // Clean up test file artifact
        let _ = fs::remove_file(test_path);
    }
}
