use image::{self, GenericImageView};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Select operation:");
    println!("1. Convert images");
    println!("2. Rotate images");
    print!("Enter choice (1 or 2): ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let choice = input.trim();

    match choice {
        "1" => convert_images()?,
        "2" => rotate_images()?,
        _ => println!("Invalid choice"),
    }

    Ok(())
}

fn convert_images() -> Result<(), Box<dyn std::error::Error>> {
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

fn rotate_images() -> Result<(), Box<dyn std::error::Error>> {
    let dir = "small";

    // Process each image in the small directory
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        // Skip directories, process only files
        if path.is_file() {
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                // Process common image formats
                if matches!(ext_str.as_str(), "jpg" | "jpeg" | "png" | "bmp" | "gif") {
                    let file_stem = path.file_stem().unwrap().to_string_lossy().to_string();
                    
                    // Check for rotation suffixes
                    let (should_rotate, degrees, new_stem) = if file_stem.ends_with("_RR") {
                        (true, 90, file_stem.trim_end_matches("_RR").to_string())
                    } else if file_stem.ends_with("_RL") {
                        (true, 270, file_stem.trim_end_matches("_RL").to_string())
                    } else if file_stem.ends_with("_RU") {
                        (true, 180, file_stem.trim_end_matches("_RU").to_string())
                    } else {
                        (false, 0, file_stem.clone())
                    };
                    
                    if should_rotate {
                        let new_filename = format!("{}.jpg", new_stem);
                        let new_path = Path::new(dir).join(&new_filename);
                        
                        match rotate_and_save(&path, &new_path, degrees) {
                            Ok(_) => {
                                println!("Rotated {}° and saved as: {}", degrees, new_filename);
                                // Delete the old file with suffix
                                let _ = fs::remove_file(&path);
                            }
                            Err(e) => eprintln!("Error rotating {:?}: {}", path, e),
                        }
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

fn rotate_and_save(old_path: &Path, new_path: &Path, degrees: u32) -> Result<(), Box<dyn std::error::Error>> {
    let img = image::open(old_path)?;
    
    let rotated = match degrees {
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        _ => img,
    };
    
    rotated.save_with_format(new_path, image::ImageFormat::Jpeg)?;
    Ok(())
}
