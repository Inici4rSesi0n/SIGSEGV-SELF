// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use bevy::ecs::system::SystemParam;
use domain::Inventory;
use rand::Rng;
use crate::{GameState, Player};
#[derive(Resource)]
pub struct PlayerInventory(pub Inventory);
#[derive(Resource)]
struct GatherTimer(Timer);
#[derive(Component)]
struct InventoryHudText;
#[derive(Component)]
pub struct FloatingText(pub Timer);
#[derive(SystemParam)]
struct GatherQueries<'w, 's> {
    player: Query<'w, 's, &'static Transform, With<Player>>,
}
pub struct InventoryPlugin;
impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InGame), setup_inventory)
            .add_systems(Update, (manual_gather, update_inventory_hud, update_floating_text).chain().run_if(in_state(GameState::InGame)));
    }
}
fn setup_inventory(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/RedHatMono-Regular.ttf");
    commands.insert_resource(PlayerInventory(Inventory::new(100)));
    commands.insert_resource(GatherTimer(Timer::from_seconds(0.25, TimerMode::Repeating)));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(20.0),
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.0, 0.9, 1.0)),
        BackgroundColor(Color::srgba(0.04, 0.04, 0.12, 0.8)),
        Text::new(""),
        TextFont { font, font_size: 16.0, ..default() },
        TextColor(Color::WHITE),
        InventoryHudText,
    ));
}
fn manual_gather(
    time: Res<Time>,
    mut timer: ResMut<GatherTimer>,
    keys: Res<ButtonInput<KeyCode>>,
    asset_server: Res<AssetServer>,
    mut inventory: ResMut<PlayerInventory>,
    q: GatherQueries,
    mut commands: Commands,
) {
    if !keys.just_pressed(KeyCode::KeyE) && !(keys.pressed(KeyCode::KeyE) && timer.0.is_finished()) { return; }
    timer.0.tick(time.delta());
    if !keys.just_pressed(KeyCode::KeyE) && !timer.0.is_finished() { return; }
    let Ok(player_transform) = q.player.single() else { return; };
    timer.0.reset();
    let mut rng = rand::thread_rng();
    let scrap_amt = rng.gen_range(2..=5);
    let silicon_amt = rng.gen_range(1..=3);
    let prev_scrap = inventory.0.scrap;
    let prev_silicon = inventory.0.silicon;
    let _ = inventory.0.add_resource(scrap_amt, silicon_amt);
    let added_scrap = inventory.0.scrap - prev_scrap;
    let added_silicon = inventory.0.silicon - prev_silicon;
    if added_scrap > 0 || added_silicon > 0 {
        let font = asset_server.load("fonts/RedHatMono-Regular.ttf");
        let text = format!("+{} Scrap\n+{} Silicon", added_scrap, added_silicon);
        commands.spawn((
            Text2d::new(text),
            TextFont { font, font_size: 16.0, ..default() },
            TextColor(Color::srgb(1.0, 0.8, 0.2)),
            Transform::from_xyz(player_transform.translation.x, player_transform.translation.y + 2.0, player_transform.translation.z),
            FloatingText(Timer::from_seconds(1.0, TimerMode::Once)),
        ));
    }
}
fn update_inventory_hud(
    inventory: Res<PlayerInventory>,
    mut query: Query<&mut Text, With<InventoryHudText>>,
) {
    if !inventory.is_changed() { return; }
    for mut text in &mut query {
        text.0 = format!(
            "INVENTORY\nCapacity: {}/{}\nScrap: {}\nSilicon: {}\nCopper: {}\nEnergy: {}",
            inventory.0.current_load(),
            inventory.0.max_capacity,
            inventory.0.scrap,
            inventory.0.silicon,
            inventory.0.copper,
            inventory.0.energy_cells
        );
    }
}
fn update_floating_text(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &mut TextColor, &mut FloatingText)>,
) {
    for (entity, mut transform, mut color, mut timer) in &mut query {
        timer.0.tick(time.delta());
        transform.translation.y += 1.0 * time.delta_secs();
        color.0.set_alpha(timer.0.fraction_remaining());
        if timer.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
