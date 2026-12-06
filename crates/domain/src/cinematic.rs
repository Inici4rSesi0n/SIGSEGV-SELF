// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy_asset::Asset;
use bevy_reflect::TypePath;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, Asset, TypePath)]
pub enum CinematicStep {
    LogLine { text: String },
    Prompt { text: String },
    Command { text: String },
    InlineCommand { text: String },
    Subtitle { text: String },
    Wait { seconds: f32 },
}
#[derive(Debug, Clone, Serialize, Deserialize, Asset, TypePath)]
pub struct CinematicSequence {
    pub steps: Vec<CinematicStep>,
}
