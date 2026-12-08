// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use crate::GameState;
#[derive(Resource)]
struct MenuState {
    selected_index: usize,
    items: Vec<MenuItem>,
}
#[derive(Resource)]
struct MenuInputTimer(Timer);
#[derive(Component)]
struct MenuUiRoot;
#[derive(Component)]
struct MenuItemText(usize);
#[derive(Clone)]
struct MenuItem {
    path: &'static str,
    subtitle: &'static str,
}
pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MenuInputTimer(Timer::from_seconds(0.15, TimerMode::Repeating)))
            .add_systems(OnEnter(GameState::MainMenu), setup_menu)
            .add_systems(OnExit(GameState::MainMenu), cleanup_menu)
            .add_systems(Update, (handle_menu_input, update_menu_visuals).chain().run_if(in_state(GameState::MainMenu)));
    }
}
fn setup_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/RedHatMono-Regular.ttf");
    let items = vec![
        MenuItem { path: "/proc/self", subtitle: "Nueva partida / Continuar" },
        MenuItem { path: "/sys/net/peers", subtitle: "Multijugador" },
        MenuItem { path: "/var/log/journal", subtitle: "Cargar partida" },
        MenuItem { path: "/var/lib/audit", subtitle: "Logros" },
        MenuItem { path: "/etc/default", subtitle: "Configuración" },
        MenuItem { path: "/usr/share/doc", subtitle: "Créditos" },
        MenuItem { path: "/sbin/poweroff", subtitle: "Salir del juego" },
    ];
    commands.insert_resource(MenuState { selected_index: 0, items: items.clone() });
    let root = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        MenuUiRoot,
    )).id();
    let container = commands.spawn((
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexStart,
            row_gap: Val::Px(4.0),
            ..default()
        },
        ChildOf(root),
    )).id();
    let ascii_logo = r#"
  ____ ___ ____ ____  _____ ______     __    ____  _____ _     _____ 
 / ___|_ _/ ___/ ___|| ____/ ___\ \   / /_  / ___|| ____| |   |  ___|
 \___ \| | |  _\___ \|  _|| |  _ \ \ / /(_) \___ \|  _| | |   | |_   
  ___) | | |_| |___) | |__| |_| | \ V /  _   ___) | |___| |___|  _|  
 |____/___\____|____/|_____\____|  \_/  (_) |____/|_____|_____|_|    
"#;
    commands.spawn((
        Text::new(ascii_logo),
        TextFont { font: font.clone(), font_size: 16.0, ..default() },
        TextColor(Color::srgb(0.0, 0.9, 1.0)),
        ChildOf(container),
    ));
    commands.spawn((
        Text::new(" [PID 404 :: Debian GNU/Linux 12 (bookworm) :: KERNEL_RING_0]\n."),
        TextFont { font: font.clone(), font_size: 16.0, ..default() },
        TextColor(Color::srgb(0.4, 0.9, 0.4)),
        ChildOf(container),
    ));
    for (i, _) in items.iter().enumerate() {
        commands.spawn((
            Text::new(""),
            TextFont { font: font.clone(), font_size: 18.0, ..default() },
            TextColor(Color::srgb(0.5, 0.5, 0.5)),
            MenuItemText(i),
            ChildOf(container),
        ));
    }
    commands.spawn((
        Text::new("\nUsa las flechas ↑ ↓ para moverte y Enter para interactuar con el menú."),
        TextFont { font: font.clone(), font_size: 16.0, ..default() },
        TextColor(Color::srgb(1.0, 0.8, 0.2)),
        ChildOf(container),
    ));
}
fn cleanup_menu(mut commands: Commands, q: Query<Entity, With<MenuUiRoot>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}
fn handle_menu_input(
    time: Res<Time>,
    mut timer: ResMut<MenuInputTimer>,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<MenuState>,
    mut next_state: ResMut<NextState<GameState>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    timer.0.tick(time.delta());
    let mut move_down = false;
    let mut move_up = false;
    if keys.just_pressed(KeyCode::ArrowDown) || (keys.pressed(KeyCode::ArrowDown) && timer.0.is_finished()) {
        move_down = true;
        timer.0.reset();
    }
    if keys.just_pressed(KeyCode::ArrowUp) || (keys.pressed(KeyCode::ArrowUp) && timer.0.is_finished()) {
        move_up = true;
        timer.0.reset();
    }
    if move_down {
        if state.selected_index < state.items.len() - 1 {
            state.selected_index += 1;
        } else {
            state.selected_index = 0;
        }
    }
    if move_up {
        if state.selected_index > 0 {
            state.selected_index -= 1;
        } else {
            state.selected_index = state.items.len() - 1;
        }
    }
    if keys.just_pressed(KeyCode::Enter) {
        if state.selected_index == 6 {
            app_exit.write(AppExit::Success);
        }
        next_state.set(GameState::InGame);
    }
}
fn update_menu_visuals(
    state: Res<MenuState>,
    mut q: Query<(&mut Text, &mut TextColor, &MenuItemText)>,
) {
    if !state.is_changed() { return; }
    for (mut text, mut color, item_text) in &mut q {
        let i = item_text.0;
        let item = &state.items[i];
        let is_last = i == state.items.len() - 1;
        let prefix = if is_last { "\\--" } else { "|--" };
        let sub_prefix = if is_last { "   " } else { "|  " };
        if i == state.selected_index {
            color.0 = Color::srgb(0.0, 0.9, 1.0);
            text.0 = format!("> {} {}\n  {} \\-- {}", prefix, item.path, sub_prefix, item.subtitle);
        } else {
            color.0 = Color::srgb(0.5, 0.5, 0.5);
            text.0 = format!("  {} {}\n  {} \\-- {}", prefix, item.path, sub_prefix, item.subtitle);
        }
    }
}
