// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
mod cinematic;
mod main_menu;
pub use cinematic::*;
pub use main_menu::*;
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Cinematic,
    MainMenu,
    InGame,
}
pub struct GameplayPlugin;
impl Plugin for GameplayPlugin {
    fn build(&self, _app: &mut App) {}
}
