use std::fs;
use ron::ser::PrettyConfig;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    
    match format_directory(&dir) {
        Ok(count) => println!("✓ Formatted {} RON file(s)", count),
        Err(e) => eprintln!("✗ Error: {}", e),
    }
}

fn format_directory(dir: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let mut count = 0;

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // Recursively process subdirectories
            count += format_directory(path.to_str().unwrap())?;
        } else if path.extension().map_or(false, |ext| ext == "ron") {
            match format_ron_file(path.to_str().unwrap()) {
                Ok(_) => {
                    println!("✓ Formatted: {}", path.display());
                    count += 1;
                }
                Err(e) => eprintln!("✗ Error: {}: {}", path.display(), e),
            }
        }
    }
    Ok(count)
}

fn format_ron_file(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string(file_path)?;
    let value: ron::Value = ron::from_str(&content)?;
    let formatted = ron::ser::to_string_pretty(&value, PrettyConfig::default())?;
    fs::write(file_path, formatted)?;
    Ok(())
}