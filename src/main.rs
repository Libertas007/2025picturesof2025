use image::{self, GenericImageView, Rgba, RgbaImage};
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Select operation:");
    println!("1. Convert images");
    println!("2. Rotate images");
    println!("3. Compute average hue");
    println!("4. Generate mosaic image");
    println!("5. Generate color mosaic");
    print!("Enter choice (1, 2, 3, 4, or 5): ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let choice = input.trim();

    match choice {
        "1" => convert_images()?,
        "2" => rotate_images()?,
        "3" => compute_color()?,
        "4" => generate_image()?,
        "5" => generate_color_mosaic()?,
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

fn generate_color_mosaic() -> Result<(), Box<dyn std::error::Error>> {
    const TILE: u32 = 250;
    const GRID: u32 = 45;
    const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);

    // 5x7 font for digits '2025', width = 5*4 + 3 spaces = 23, height = 7
    const TEXT_ROWS: &[&str] = &[
        "##### ##### ##### #####",
        "....# #...# ....# #...",
        "....# #...# ....# #...",
        "##### #...# ##### #####",
        "#.... #...# #.... ....#",
        "#.... #...# #.... ....#",
        "##### ##### ##### #####",
    ];

    let text_h = TEXT_ROWS.len() as u32;
    let text_w = TEXT_ROWS.first().map(|s| s.len()).unwrap_or(0) as u32;
    let start_row = (GRID.saturating_sub(text_h)) / 2;
    let start_col = (GRID.saturating_sub(text_w)) / 2;

    let mut text_positions: HashSet<(u32, u32)> = HashSet::new();
    for (r, row_str) in TEXT_ROWS.iter().enumerate() {
        for (c, ch) in row_str.chars().enumerate() {
            if ch == '#' {
                text_positions.insert((start_row + r as u32, start_col + c as u32));
            }
        }
    }

    let contents = fs::read_to_string("colors.txt")?;
    let mut palette: Vec<Rgba<u8>> = contents
        .lines()
        .filter_map(|line| parse_hex_color(line.trim()))
        .collect();

    if palette.is_empty() {
        return Err("colors.txt is empty or invalid".into());
    }
    if palette.len() == 1 && GRID > 1 {
        return Err("Need at least 2 distinct colors to avoid adjacent duplicates".into());
    }

    let mut rng = thread_rng();
    palette.shuffle(&mut rng);

    let mut canvas: RgbaImage = RgbaImage::new(GRID * TILE, GRID * TILE);
    let mut chosen: Vec<Vec<Rgba<u8>>> = vec![vec![Rgba([0, 0, 0, 0]); GRID as usize]; GRID as usize];
    let mut tile_cache: HashMap<[u8; 4], RgbaImage> = HashMap::new();

    for row in 0..GRID {
        for col in 0..GRID {
            // If this tile is part of the text, force black and skip adjacency checks
            if text_positions.contains(&(row, col)) {
                chosen[row as usize][col as usize] = BLACK;
                let tile = tile_cache.entry(BLACK.0).or_insert_with(|| {
                    image::ImageBuffer::from_pixel(TILE, TILE, BLACK)
                });
                let x = col * TILE;
                let y = row * TILE;
                image::imageops::replace(&mut canvas, tile, x.into(), y.into());
                continue;
            }

            let mut candidates: Vec<Rgba<u8>> = palette
                .iter()
                .cloned()
                .filter(|c| {
                    let left_ok = if col == 0 {
                        true
                    } else {
                        *c != chosen[row as usize][(col - 1) as usize]
                    };
                    let up_ok = if row == 0 {
                        true
                    } else {
                        *c != chosen[(row - 1) as usize][col as usize]
                    };
                    // Also avoid matching forced black neighbors
                    let left_black = col > 0 && chosen[row as usize][(col - 1) as usize] == BLACK;
                    let up_black = row > 0 && chosen[(row - 1) as usize][col as usize] == BLACK;
                    let not_black_neighbor = !(left_black && *c == BLACK) && !(up_black && *c == BLACK);
                    left_ok && up_ok && not_black_neighbor
                })
                .collect();

            if candidates.is_empty() {
                return Err("Palette too small to place colors without adjacency".into());
            }

            candidates.shuffle(&mut rng);
            let color = candidates[0];
            chosen[row as usize][col as usize] = color;

            let tile = tile_cache.entry(color.0).or_insert_with(|| {
                image::ImageBuffer::from_pixel(TILE, TILE, color)
            });

            let x = col * TILE;
            let y = row * TILE;
            image::imageops::replace(&mut canvas, tile, x.into(), y.into());
        }
    }

    canvas.save("mosaic.jpg")?;
    println!("Generated mosaic.jpg");
    Ok(())
}

fn parse_hex_color(s: &str) -> Option<Rgba<u8>> {
    if s.is_empty() {
        return None;
    }
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Rgba([r, g, b, 255]))
}
