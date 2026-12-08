// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use crate::{GameState, Player, Unit, BuildUnitType, ScrapUnitType, ScrapState, HarvestRoutine};
#[derive(Resource, Default)]
pub struct InteractionMenu {
    pub target: Option<Entity>,
    pub is_open: bool,
    pub selected_option: usize,
}
#[derive(Component)]
struct PromptText;
#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
struct MenuContent;
type UnitQuery<'w, 's> = Query<'w, 's, (Entity, &'static Transform, Option<&'static BuildUnitType>, Option<&'static ScrapUnitType>), (With<Unit>, Without<PromptText>)>;
type PromptQuery<'w, 's> = Query<'w, 's, (&'static mut Visibility, &'static mut Transform, &'static mut Text2d), (With<PromptText>, Without<Player>, Without<Unit>)>;
type UnitUiQuery<'w, 's> = Query<'w, 's, (&'static Unit, Option<&'static BuildUnitType>, Option<&'static ScrapUnitType>, Option<&'static ScrapState>)>;
pub struct Interaction3DPlugin;
impl Plugin for Interaction3DPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InteractionMenu>()
            .add_systems(Startup, setup_ui)
            .add_systems(Update, (update_target, handle_menu_input, update_ui).chain().run_if(in_state(GameState::InGame)));
    }
}
fn setup_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/RedHatMono-Regular.ttf");
    commands.spawn((
        Text2d::new("Presiona Tab para interactuar"),
        TextFont { font: font.clone(), font_size: 24.0, ..default() },
        TextColor(Color::srgb(1.0, 0.8, 0.2)),
        Transform::from_xyz(0.0, 0.0, 10.0),
        Visibility::Hidden,
        PromptText,
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            margin: UiRect::new(Val::Px(-250.0), Val::Px(0.0), Val::Px(-150.0), Val::Px(0.0)),
            width: Val::Px(500.0),
            padding: UiRect::all(Val::Px(20.0)),
            border: UiRect::all(Val::Px(2.0)),
            display: Display::None,
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BorderColor::all(Color::srgb(0.0, 0.9, 1.0)),
        BackgroundColor(Color::srgba(0.04, 0.04, 0.12, 0.95)),
        MenuRoot,
    )).with_children(|parent| {
        parent.spawn((
            Text::new(""),
            TextFont { font, font_size: 18.0, ..default() },
            TextColor(Color::WHITE),
            MenuContent,
        ));
    });
}
fn update_target(
    player_query: Query<&Transform, With<Player>>,
    unit_query: UnitQuery,
    mut menu: ResMut<InteractionMenu>,
    mut prompt_query: PromptQuery,
) {
    if menu.is_open {
        for (mut vis, _, _) in &mut prompt_query { *vis = Visibility::Hidden; }
        return;
    }
    let Ok(player_transform) = player_query.single() else { return; };
    let mut nearest: Option<(Entity, Vec3)> = None;
    let mut min_dist = 4.0;
    for (entity, trans, _, _) in &unit_query {
        let dist = player_transform.translation.distance(trans.translation);
        if dist < min_dist {
            min_dist = dist;
            nearest = Some((entity, trans.translation));
        }
    }
    if let Some((entity, pos)) = nearest {
        menu.target = Some(entity);
        for (mut vis, mut trans, mut text) in &mut prompt_query {
            *vis = Visibility::Visible;
            text.0 = "Presiona Tab para interactuar".to_string();
            trans.translation.x = pos.x;
            trans.translation.y = pos.y + 3.0;
            trans.translation.z = pos.z;
        }
    } else {
        menu.target = None;
        for (mut vis, _, _) in &mut prompt_query { *vis = Visibility::Hidden; }
    }
}
fn handle_menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<InteractionMenu>,
    mut time: ResMut<Time<Virtual>>,
    mut unit_query: Query<&mut Unit>,
    mut scrap_query: Query<&mut ScrapState>,
) {
    if keys.just_pressed(KeyCode::Tab) {
        if menu.is_open {
            menu.is_open = false;
            time.unpause();
        } else if menu.target.is_some() {
            menu.is_open = true;
            menu.selected_option = 0;
            time.pause();
        }
    }
    if menu.is_open {
        let mut max_options = 1;
        if let Some(e) = menu.target {
            if scrap_query.get(e).is_ok() { max_options = 2; }
        }
        if keys.just_pressed(KeyCode::ArrowDown) {
            menu.selected_option = (menu.selected_option + 1) % max_options;
        }
        if keys.just_pressed(KeyCode::ArrowUp) {
            if menu.selected_option > 0 { menu.selected_option -= 1; } else { menu.selected_option = max_options - 1; }
        }
        if keys.just_pressed(KeyCode::Enter) {
            if let Some(entity) = menu.target {
                if menu.selected_option == 0 {
                    if let Ok(mut unit) = unit_query.get_mut(entity) {
                        unit.is_active = !unit.is_active;
                    }
                } else if menu.selected_option == 1 {
                    if let Ok(mut state) = scrap_query.get_mut(entity) {
                        state.routine = match state.routine {
                            HarvestRoutine::Nearest => HarvestRoutine::FollowPlayer,
                            HarvestRoutine::FollowPlayer => HarvestRoutine::Nearest,
                        };
                    }
                }
            }
        }
        if keys.just_pressed(KeyCode::Escape) {
            menu.is_open = false;
            time.unpause();
        }
    }
}
fn update_ui(
    menu: Res<InteractionMenu>,
    mut root_query: Query<&mut Node, With<MenuRoot>>,
    mut text_query: Query<&mut Text, With<MenuContent>>,
    unit_query: UnitUiQuery,
) {
    let Ok(mut node) = root_query.single_mut() else { return; };
    let Ok(mut text) = text_query.single_mut() else { return; };
    if menu.is_open {
        node.display = Display::Flex;
        if let Some(entity) = menu.target {
            if let Ok((unit, build, scrap, state)) = unit_query.get(entity) {
                let status = if unit.is_active { "[X] ACTIVO" } else { "[ ] APAGADO" };
                let unit_name = if build.is_some() { "BUILD-01" } else if scrap.is_some() { "SCRAP-D" } else { "UNIT" };
                if let Some(s) = state {
                    let routine = match s.routine {
                        HarvestRoutine::Nearest => "MINAR CERCANO",
                        HarvestRoutine::FollowPlayer => "SEGUIR JUGADOR",
                    };
                    let cargo = format!("{}/{}", s.inventory.current_load(), s.inventory.max_capacity);
                    text.0 = format!(
                        "=========================================\n > INSPECTOR : {}\n=========================================\n Estado: {}\n Rutina: {}\n Carga: {}\n-----------------------------------------\n {} [ENTER] Alternar Estado\n {} [ENTER] Cambiar Rutina\n-----------------------------------------\n [TAB] Cerrar Terminal\n=========================================",
                        unit_name, status, routine, cargo,
                        if menu.selected_option == 0 { ">" } else { " " },
                        if menu.selected_option == 1 { ">" } else { " " }
                    );
                } else {
                    text.0 = format!(
                        "=========================================\n > INSPECTOR : {}\n=========================================\n Estado: {}\n-----------------------------------------\n {} [ENTER] Alternar Estado\n-----------------------------------------\n [TAB] Cerrar Terminal\n=========================================",
                        unit_name, status,
                        if menu.selected_option == 0 { ">" } else { " " }
                    );
                }
            }
        }
    } else {
        node.display = Display::None;
    }
}
