// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use bevy::window::WindowResolution;
use domain::CinematicSequence;
use tracing::info;
#[derive(Resource)]
struct DbPool(persistence::PgPool);
fn check_db(pool: Res<DbPool>) {
    info!("Database pool size: {}", pool.0.size());
}
#[derive(Component)]
struct Menu2DCamera;
fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera { order: 0, ..default() },
        Menu2DCamera,
    ));
}
fn despawn_2d_camera_on_ingame(mut commands: Commands, q: Query<Entity, With<Menu2DCamera>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}
fn debug_cinematic(sequences: Res<Assets<CinematicSequence>>) {
    if !sequences.is_empty() {
        info!("Cinematic assets loaded: {}", sequences.len());
    }
}
fn main() {
    info!("Starting SIGSEGV: SELF");
    let rt = tokio::runtime::Runtime::new().unwrap();
    let pool = rt.block_on(async {
        let pool = persistence::connect().await.expect("DB connection failed");
        persistence::migrate(&pool).await.expect("Migrations failed");
        pool
    });
    info!("Database ready");
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: "../../assets".to_string(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "SIGSEGV: SELF".to_string(),
                        resolution: WindowResolution::new(1920, 1080),
                        ..default()
                    }),
                    ..default()
                })
        )
        .init_state::<gameplay::GameState>()
        .add_plugins((
            gameplay::GameplayPlugin, 
            gameplay::CinematicPlugin, 
            gameplay::MainMenuPlugin, 
            gameplay::InventoryPlugin,
            gameplay::World3DPlugin, 
            gameplay::Player3DPlugin,
            gameplay::Units3DPlugin,        // <--- FALTABA
            gameplay::Interaction3DPlugin   // <--- FALTABA
        ))
        .insert_resource(DbPool(pool))
        .insert_resource(ClearColor(Color::srgb(0.02, 0.02, 0.05)))
        .add_systems(Startup, (check_db, setup_camera))
        .add_systems(OnEnter(gameplay::GameState::InGame), despawn_2d_camera_on_ingame)
        .add_systems(Update, debug_cinematic)
        .run();
}
