// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use std::fs;
use std::path::Path;
use spritebox::{AtlasOptions, Document, png};
use walkdir::WalkDir;
pub fn build_all(source_dir: &Path, output_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(output_dir)?;
    for entry in WalkDir::new(source_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("spritebox") {
            let source = fs::read_to_string(path)?;
            let document: Document = source.parse()?;
            let atlas = document.atlas(&AtlasOptions::default())?;
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("atlas");
            let png_path = output_dir.join(format!("{}.png", stem));
            let json_path = output_dir.join(format!("{}.json", stem));
            png::write_file(&png_path, &atlas.image)?;
            fs::write(&json_path, atlas.to_json(&png_path.to_string_lossy()))?;
            println!("Generated {} and {}", png_path.display(), json_path.display());
        }
    }
    Ok(())
}
