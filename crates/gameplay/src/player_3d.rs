// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use std::time::Duration;
use crate::{GameState, Player, CharacterAnimations};
#[derive(PartialEq, Clone, Copy)]
enum CurrentAnim {
    Walk,
    Idle,
    Static,
}
#[derive(Resource)]
struct AnimationState {
    is_moving: bool,
    idle_timer: Timer,
    grace_timer: Timer,
}
impl Default for AnimationState {
    fn default() -> Self {
        Self {
            is_moving: false,
            idle_timer: Timer::from_seconds(30.0, TimerMode::Once),
            grace_timer: Timer::from_seconds(0.15, TimerMode::Once),
        }
    }
}
#[derive(Component)]
struct BoundAnimTarget(Entity);
type PlayerBindQuery<'w, 's> = Query<'w, 's, (Entity, &'static CharacterAnimations), (With<Player>, Without<BoundAnimTarget>)>;
pub struct Player3DPlugin;
impl Plugin for Player3DPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationState>()
            .add_systems(Update, (
                move_player,
                vincular_animacion_player,
                actualizar_estado_animacion,
                camera_follow
            ).chain().run_if(in_state(GameState::InGame)));
    }
}
fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
    mut anim_state: ResMut<AnimationState>,
) {
    let Ok(mut transform) = query.single_mut() else { return; };
    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) { direction.z -= 1.0; }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) { direction.z += 1.0; }
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) { direction.x -= 1.0; }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) { direction.x += 1.0; }
    let current_is_moving = direction != Vec3::ZERO;
    if current_is_moving {
        anim_state.is_moving = true;
        anim_state.idle_timer.reset();
        anim_state.grace_timer.reset();
        let speed = 10.0;
        let dt = time.delta_secs().min(0.05);
        direction = direction.normalize();
        transform.translation += direction * speed * dt;
        let target_yaw = direction.x.atan2(direction.z);
        let target_rotation = Quat::from_rotation_y(target_yaw);
        transform.rotation = transform.rotation.slerp(target_rotation, 10.0 * dt);
    } else {
        anim_state.grace_timer.tick(time.delta());
        if anim_state.grace_timer.is_finished() {
            anim_state.is_moving = false;
        }
    }
}
fn find_animation_player_descendant(
    root: Entity,
    children_q: &Query<&Children>,
    players_q: &Query<&mut AnimationPlayer>,
) -> Option<Entity> {
    if players_q.get(root).is_ok() {
        return Some(root);
    }
    let Ok(children) = children_q.get(root) else { return None; };
    for child in children.iter() {
        if let Some(found) = find_animation_player_descendant(child, children_q, players_q) {
            return Some(found);
        }
    }
    None
}
fn vincular_animacion_player(
    mut commands: Commands,
    roots: PlayerBindQuery,
    children_q: Query<&Children>,
    mut players_q: Query<&mut AnimationPlayer>,
) {
    for (root_entity, anims) in &roots {
        let Some(target_entity) = find_animation_player_descendant(root_entity, &children_q, &players_q) else {
            continue;
        };
        if let Ok(mut player) = players_q.get_mut(target_entity) {
            let mut transitions = AnimationTransitions::new();
            transitions.play(&mut player, anims.static_node, Duration::ZERO).repeat();
            commands.entity(target_entity).insert((
                AnimationGraphHandle(anims.graph.clone()),
                transitions,
            ));
            commands.entity(root_entity).insert(BoundAnimTarget(target_entity));
        }
    }
}
fn actualizar_estado_animacion(
    time: Res<Time>,
    mut anim_state: ResMut<AnimationState>,
    roots: Query<(&CharacterAnimations, &BoundAnimTarget), With<Player>>,
    mut players_q: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut current_anim: Local<Option<CurrentAnim>>,
) {
    anim_state.idle_timer.tick(time.delta());
    let target_anim = if anim_state.is_moving {
        CurrentAnim::Walk
    } else if anim_state.idle_timer.is_finished() {
        CurrentAnim::Idle
    } else {
        CurrentAnim::Static
    };
    if Some(target_anim) == *current_anim { return; }
    *current_anim = Some(target_anim);
    for (anims, bound) in &roots {
        if let Ok((mut player, mut transitions)) = players_q.get_mut(bound.0) {
            match target_anim {
                CurrentAnim::Walk => { transitions.play(&mut player, anims.walk_node, Duration::from_secs_f32(0.1)).repeat(); }
                CurrentAnim::Idle => { transitions.play(&mut player, anims.idle_node, Duration::from_secs_f32(0.1)).repeat(); }
                CurrentAnim::Static => { transitions.play(&mut player, anims.static_node, Duration::from_secs_f32(0.05)).repeat(); }
            }
        }
    }
}
fn camera_follow(
    time: Res<Time>,
    player_query: Query<&Transform, (With<Player>, Without<Camera3d>)>,
    mut camera_query: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(player_transform) = player_query.single() else { return; };
    let Ok(mut camera_transform) = camera_query.single_mut() else { return; };
    let offset = Vec3::new(0.0, 10.0, 10.0);
    let target_pos = player_transform.translation + offset;
    let smooth_factor = (5.0 * time.delta_secs()).min(1.0);
    camera_transform.translation = camera_transform.translation.lerp(target_pos, smooth_factor);
    camera_transform.look_at(player_transform.translation, Vec3::Y);
}
