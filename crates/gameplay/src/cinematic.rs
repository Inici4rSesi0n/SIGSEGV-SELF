// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use bevy::ecs::system::SystemParam;
use domain::{CinematicSequence, CinematicStep};
use bevy_common_assets::ron::RonAssetPlugin;
use crate::GameState;
const MAX_LINES: usize = 18;
#[derive(Resource)]
pub struct CinematicState {
    pub sequence: Handle<CinematicSequence>,
    pub current_step: usize,
    pub terminal_entity: Entity,
    pub log_entities: Vec<Entity>,
}
#[derive(Resource)]
struct CinematicFont(Handle<Font>);
#[derive(Component)]
struct WaitTimer(Timer);
#[derive(Component)]
struct TextTimer(Timer);
#[derive(Component)]
struct TypewriterEffect {
    full_text: String,
    visible_chars: usize,
    char_delay: f32,
    elapsed: f32,
}
#[derive(Component)]
struct CinematicEntity;
#[derive(Component)]
struct PauseIndicator;
#[derive(SystemParam)]
struct CinematicQueries<'w, 's> {
    text_timers: Query<'w, 's, &'static TextTimer>,
    wait_timers: Query<'w, 's, &'static WaitTimer>,
    text_q: Query<'w, 's, (&'static mut Text, &'static mut TypewriterEffect)>,
}
pub struct CinematicPlugin;
impl Plugin for CinematicPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RonAssetPlugin::<CinematicSequence>::new(&["cinematic.ron"]))
            .add_systems(OnEnter(GameState::Cinematic), setup_cinematic)
            .add_systems(OnExit(GameState::Cinematic), cleanup_cinematic)
            .add_systems(Update, (handle_input, advance_cinematic, tick_timers, tick_typewriters).chain().run_if(in_state(GameState::Cinematic)));
    }
}
fn setup_cinematic(mut commands: Commands, asset_server: Res<AssetServer>) {
    let handle = asset_server.load("cinematics/intro.cinematic.ron");
    let font = asset_server.load("fonts/RedHatMono-Regular.ttf");
    let terminal_entity = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(30.0),
            right: Val::Px(30.0),
            bottom: Val::Px(70.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexStart,
            overflow: Overflow::clip(),
            row_gap: Val::Px(4.0),
            ..default()
        },
        CinematicEntity,
    )).id();
    commands.insert_resource(CinematicState {
        sequence: handle,
        current_step: 0,
        terminal_entity,
        log_entities: Vec::new(),
    });
    commands.insert_resource(CinematicFont(font.clone()));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(20.0),
            right: Val::Px(20.0),
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.2, 0.8, 0.8)),
        Text::new("[P] Pausar  |  [Enter] Saltar"),
        TextFont { font, font_size: 14.0, ..default() },
        TextColor(Color::srgb(0.5, 0.8, 0.8)),
        PauseIndicator,
        CinematicEntity,
    ));
}
fn cleanup_cinematic(mut commands: Commands, q: Query<Entity, With<CinematicEntity>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}
fn tick_typewriters(
    time: Res<Time>,
    mut query: Query<(&mut TypewriterEffect, &mut Text)>,
) {
    let delta = time.delta_secs();
    for (mut effect, mut text) in &mut query {
        let total = effect.full_text.chars().count();
        if effect.visible_chars >= total {
            continue;
        }
        effect.elapsed += delta;
        let new_visible = ((effect.elapsed / effect.char_delay) as usize).min(total);
        if new_visible != effect.visible_chars {
            effect.visible_chars = new_visible;
            text.0 = effect.full_text.chars().take(new_visible).collect();
        }
    }
}
fn tick_timers(
    time: Res<Time>,
    mut text_q: Query<(Entity, &mut TextTimer)>,
    mut wait_q: Query<(Entity, &mut WaitTimer)>,
    mut commands: Commands,
) {
    for (entity, mut timer) in &mut text_q {
        timer.0.tick(time.delta());
        if timer.0.is_finished() {
            commands.entity(entity).remove::<TextTimer>();
        }
    }
    for (entity, mut timer) in &mut wait_q {
        timer.0.tick(time.delta());
        if timer.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
fn advance_cinematic(
    mut state: ResMut<CinematicState>,
    sequences: Res<Assets<CinematicSequence>>,
    font: Res<CinematicFont>,
    mut q: CinematicQueries,
    mut next_state: ResMut<NextState<GameState>>,
    mut commands: Commands,
) {
    let Some(sequence) = sequences.get(&state.sequence) else { return; };
    if state.current_step >= sequence.steps.len() {
        next_state.set(GameState::MainMenu);
        return;
    }
    if !q.text_timers.is_empty() || !q.wait_timers.is_empty() { return; }
    let step = &sequence.steps[state.current_step];
    let color_cyan = Color::srgb(0.0, 0.9, 1.0);
    let color_green = Color::srgb(0.4, 0.9, 0.4);
    let color_white = Color::srgb(0.9, 0.9, 0.9);
    let color_yellow = Color::srgb(1.0, 0.8, 0.2);
    if !matches!(step, CinematicStep::Wait { .. }) && !matches!(step, CinematicStep::InlineCommand { .. }) && state.log_entities.len() >= MAX_LINES {
        if let Some(oldest) = state.log_entities.first().copied() {
            commands.entity(oldest).despawn();
            state.log_entities.remove(0);
        }
    }
    let spawn_text = |commands: &mut Commands, text: String, font_size: f32, color: Color, delay: f32| -> Entity {
        commands.spawn((
            Text::new(""),
            TextFont { font: font.0.clone(), font_size, ..default() },
            TextColor(color),
            TypewriterEffect { full_text: text.clone(), visible_chars: 0, char_delay: delay, elapsed: 0.0 },
            TextTimer(Timer::from_seconds((text.chars().count() as f32 * delay).max(0.1), TimerMode::Once)),
            ChildOf(state.terminal_entity),
        )).id()
    };
    match step {
        CinematicStep::LogLine { text } => {
            let delay = if state.current_step == 0 { 0.06 } else { 0.001 };
            let id = spawn_text(&mut commands, text.clone(), 16.0, color_cyan, delay);
            state.log_entities.push(id);
        }
        CinematicStep::Prompt { text } => {
            let id = spawn_text(&mut commands, text.clone(), 18.0, color_green, 0.05);
            state.log_entities.push(id);
        }
        CinematicStep::Command { text } => {
            let id = spawn_text(&mut commands, text.clone(), 18.0, color_white, 0.03);
            state.log_entities.push(id);
        }
        CinematicStep::InlineCommand { text } => {
            if let Some(&last_entity) = state.log_entities.last() {
                if let Ok((mut text_comp, mut effect)) = q.text_q.get_mut(last_entity) {
                    effect.full_text.push(' ');
                    effect.full_text.push_str(text);
                    effect.visible_chars = effect.full_text.chars().count();
                    text_comp.0 = effect.full_text.clone();
                }
            }
        }
        CinematicStep::Subtitle { text } => {
            let display_text = format!("  [SUBTÍTULO: {}]", text);
            let id = spawn_text(&mut commands, display_text, 18.0, color_yellow, 0.04);
            state.log_entities.push(id);
        }
        CinematicStep::Wait { seconds } => {
            commands.spawn((
                WaitTimer(Timer::from_seconds(*seconds, TimerMode::Once)),
            ));
        }
    }
    state.current_step += 1;
}
fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut time: ResMut<Time<Virtual>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut indicator_q: Query<&mut Text, With<PauseIndicator>>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::MainMenu);
        time.unpause();
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        if time.is_paused() {
            time.unpause();
            for mut text in &mut indicator_q {
                text.0 = "[P] Pausar  |  [Enter] Saltar".to_string();
            }
        } else {
            time.pause();
            for mut text in &mut indicator_q {
                text.0 = "[P] Reanudar  |  [Enter] Saltar".to_string();
            }
        }
    }
}
