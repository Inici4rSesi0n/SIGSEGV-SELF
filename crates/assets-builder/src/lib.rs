// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use spritebox::{png, AtlasOptions, Document};
use std::fs;
use std::path::Path;
pub fn build_all(source_dir: &Path, output_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(output_dir)?;
    for entry in fs::read_dir(source_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("spritebox") {
            continue;
        }
        let source = fs::read_to_string(&path)?;
        let document: Document = source.parse()?;
        let atlas = document.atlas(&AtlasOptions::default())?;
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("atlas");
        let png_path = output_dir.join(format!("{}.png", stem));
        let json_path = output_dir.join(format!("{}.json", stem));
        png::write_file(&png_path, &atlas.image)?;
        fs::write(&json_path, atlas.to_json(&png_path.to_string_lossy()))?;
        println!(
            "Generated {} and {}",
            png_path.display(),
            json_path.display()
        );
    }
    Ok(())
}
