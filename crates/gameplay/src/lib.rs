// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
mod cinematic;
mod main_menu;
mod inventory;
mod world_3d;
mod player_3d;
mod units_3d;
mod interaction_3d;
pub use cinematic::*;
pub use main_menu::*;
pub use inventory::*;
pub use world_3d::*;
pub use player_3d::*;
pub use units_3d::*;
pub use interaction_3d::*;
#[derive(Component)]
pub struct Player;
#[derive(Component, Clone)]
pub struct CharacterAnimations {
    pub graph: Handle<AnimationGraph>,
    pub walk_node: AnimationNodeIndex,
    pub idle_node: AnimationNodeIndex,
    pub static_node: AnimationNodeIndex,
}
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
