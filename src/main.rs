use image::{self, GenericImageView};
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let size: u32 = 250; // Side length of the square
    let images_dir = "images";
    let output_dir = "small";

    // Create output directory if it doesn't exist
    fs::create_dir_all(output_dir)?;

    // Process each image in the images directory
    for entry in fs::read_dir(images_dir)? {
        let entry = entry?;
        let path = entry.path();

        // Skip directories, process only files
        if path.is_file() {
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                // Process common image formats
                if matches!(ext_str.as_str(), "jpg" | "jpeg" | "png" | "bmp" | "gif") {
                    match process_image(&path, size, output_dir) {
                        Ok(filename) => println!("Processed: {}", filename),
                        Err(e) => eprintln!("Error processing {:?}: {}", path, e),
                    }
                }
            }
        }
    }

    Ok(())
}

fn process_image(path: &Path, size: u32, output_dir: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Load the image
    let img = image::open(path)?;

    // Get original dimensions
    let (width, height) = img.dimensions();

    // Calculate scaling factor based on the shorter side
    let shorter_side = width.min(height);
    let scale = size as f32 / shorter_side as f32;

    // Scale the image
    let scaled_width = (width as f32 * scale).round() as u32;
    let scaled_height = (height as f32 * scale).round() as u32;
    let scaled = img.resize_exact(scaled_width, scaled_height, image::imageops::FilterType::Lanczos3);

    // Crop to square
    let (crop_x, crop_y) = (
        (scaled_width - size) / 2,
        (scaled_height - size) / 2,
    );

    let cropped = image::imageops::crop(
        &mut scaled.clone(),
        crop_x,
        crop_y,
        size,
        size,
    ).to_image();

    // Save the result as JPG
    let file_stem = path.file_stem().unwrap().to_string_lossy().to_string();
    let filename = format!("{}.jpg", file_stem);
    let output_path = Path::new(output_dir).join(&filename);
    cropped.save_with_format(&output_path, image::ImageFormat::Jpeg)?;

    Ok(filename)
}
