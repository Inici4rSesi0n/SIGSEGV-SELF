// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    script_builder::build_cinematic(
        Path::new("assets/source/cinematics/intro.script"),
        Path::new("assets/cinematics/intro.cinematic.ron"),
    )?;
    Ok(())
}
