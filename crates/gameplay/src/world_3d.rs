// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use crate::{GameState, Player, CharacterAnimations, Unit, ScrapUnitType, BuildUnitType, ScrapState, ScrapPhase, HarvestRoutine};
use domain::Inventory;
#[derive(Component)]
pub struct ScrapNode;
pub struct World3DPlugin;
impl Plugin for World3DPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InGame), setup_3d_world)
            .add_systems(Update, draw_grid.run_if(in_state(GameState::InGame)));
    }
}
fn setup_3d_world(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    commands.spawn((
        Camera3d::default(),
        Camera { order: 1, ..default() },
        Transform::from_xyz(0.0, 10.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(100.0, 100.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.1, 0.1, 0.15))),
        Transform::from_xyz(0.0, -0.01, 0.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 2.0, 2.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.9, 0.4, 0.1))),
        Transform::from_xyz(8.0, 1.0, 8.0),
        ScrapNode,
    ));
    spawn_character(&mut commands, &asset_server, &mut graphs, "sprites/pid404.glb", Vec3::ZERO, true);
    spawn_character(&mut commands, &asset_server, &mut graphs, "sprites/build_01.glb", Vec3::new(3.0, 0.0, 0.0), false);
    spawn_character(&mut commands, &asset_server, &mut graphs, "sprites/scrap_d.glb", Vec3::new(-3.0, 0.0, 0.0), false);
}
fn spawn_character(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    graphs: &mut ResMut<Assets<AnimationGraph>>,
    path: &'static str,
    position: Vec3,
    is_player: bool,
) {
    let walk_clip = asset_server.load(GltfAssetLabel::Animation(0).from_asset(path));
    let idle_clip = asset_server.load(GltfAssetLabel::Animation(1).from_asset(path));
    let static_clip = asset_server.load(GltfAssetLabel::Animation(2).from_asset(path));
    let (graph, indices) = AnimationGraph::from_clips([walk_clip, idle_clip, static_clip]);
    let graph_handle = graphs.add(graph);
    let mut entity = commands.spawn((
        SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
        Transform::from_translation(position),
        CharacterAnimations {
            graph: graph_handle,
            walk_node: indices[0],
            idle_node: indices[1],
            static_node: indices[2],
        },
    ));
    if is_player {
        entity.insert(Player);
    } else if path.contains("build") {
        entity.insert((Unit { is_active: true }, BuildUnitType));
    } else if path.contains("scrap") {
        entity.insert((Unit { is_active: true }, ScrapUnitType, ScrapState { phase: ScrapPhase::Idle, timer: Timer::from_seconds(0.0, TimerMode::Once), target_node: None, routine: HarvestRoutine::Nearest, inventory: Inventory::new(50) }));
    }
}
fn draw_grid(mut gizmos: Gizmos) {
    let grid_color = Color::srgba(0.0, 0.9, 1.0, 0.2);
    for i in -10..=10 {
        gizmos.line(Vec3::new(i as f32, 0.0, -10.0), Vec3::new(i as f32, 0.0, 10.0), grid_color);
        gizmos.line(Vec3::new(-10.0, 0.0, i as f32), Vec3::new(10.0, 0.0, i as f32), grid_color);
    }
}
