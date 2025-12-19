use image::{self, GenericImageView, RgbaImage};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Select operation:");
    println!("1. Convert images");
    println!("2. Rotate images");
    println!("3. Compute average hue");
    println!("4. Generate mosaic image");
    print!("Enter choice (1, 2, 3, or 4): ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let choice = input.trim();

    match choice {
        "1" => convert_images()?,
        "2" => rotate_images()?,
        "3" => compute_color()?,
        "4" => generate_image()?,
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

fn compute_color() -> Result<(), Box<dyn std::error::Error>> {
    let dir = "small";
    let mut rows: Vec<(String, f32)> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                if matches!(ext_str.as_str(), "jpg" | "jpeg" | "png" | "bmp" | "gif") {
                    let filename = path.file_name().unwrap().to_string_lossy().to_string();
                    match average_hue(&path) {
                        Ok(h) => rows.push((filename, h)),
                        Err(e) => eprintln!("Error computing hue for {:?}: {}", path, e),
                    }
                }
            }
        }
    }

    write_hues_csv("hues.csv", &rows)?;
    println!("Saved hues.csv ({} entries)", rows.len());
    Ok(())
}

fn average_hue(path: &Path) -> Result<f32, Box<dyn std::error::Error>> {
    let img = image::open(path)?.to_rgba8();

    let mut weighted_sum = 0.0f32;
    let mut weight_total = 0.0f32;

    for p in img.pixels() {
        let r = p[0] as f32 / 255.0;
        let g = p[1] as f32 / 255.0;
        let b = p[2] as f32 / 255.0;
        let a = p[3] as f32 / 255.0;

        if a == 0.0 {
            continue;
        }

        let (h, s, v) = rgb_to_hsv(r, g, b);
        let weight = s * v;
        weighted_sum += h * weight;
        weight_total += weight;
    }

    let hue = if weight_total > 0.0 {
        weighted_sum / weight_total
    } else {
        0.0
    };

    Ok(hue)
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / delta % 6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };

    let h = if h < 0.0 { h + 360.0 } else { h };
    let s = if max == 0.0 { 0.0 } else { delta / max };
    let v = max;

    (h, s, v)
}

fn write_hues_csv(path: &str, rows: &[(String, f32)]) -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = String::from("filename,hue\n");
    for (name, hue) in rows {
        buf.push_str(&format!("{},{}\n", name, hue));
    }
    fs::write(path, buf)?;
    Ok(())
}

fn generate_image() -> Result<(), Box<dyn std::error::Error>> {
    const TILE: u32 = 250;
    const GRID: u32 = 45; // 45 x 45 = 2025 tiles

    // Read and sort hues
    let csv = fs::read_to_string("hues.csv")?;
    let mut entries: Vec<(String, f32)> = csv
        .lines()
        .skip(1) // skip header
        .filter_map(|line| {
            let mut parts = line.splitn(2, ',');
            let name = parts.next()?.to_string();
            let hue: f32 = parts.next()?.parse().ok()?;
            Some((name, hue))
        })
        .collect();

    entries.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    let max_tiles = (GRID * GRID) as usize;
    let count = entries.len().min(max_tiles);

    let mut canvas: RgbaImage = RgbaImage::new(GRID * TILE, GRID * TILE);

    for (idx, (name, _hue)) in entries.into_iter().take(count).enumerate() {
        let row = (idx as u32) / GRID;
        let col = (idx as u32) % GRID;
        let x = col * TILE;
        let y = row * TILE;

        let path = Path::new("small").join(&name);
        let img = image::open(&path)?;
        let tile = img.resize_exact(TILE, TILE, image::imageops::FilterType::Lanczos3);

        image::imageops::replace(&mut canvas, &tile, x.into(), y.into());
    }

    canvas.save("output.jpg")?;
    println!("Generated output.jpg");
    Ok(())
}
