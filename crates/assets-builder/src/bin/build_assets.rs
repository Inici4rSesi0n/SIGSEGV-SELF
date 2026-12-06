// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    assets_builder::build_all(Path::new("assets/source"), Path::new("assets/sprites"))?;
    Ok(())
}
