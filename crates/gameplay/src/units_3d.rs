// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use bevy::prelude::*;
use std::time::Duration;
use domain::Inventory;
use crate::{GameState, CharacterAnimations, Player, PlayerInventory, ScrapNode};
#[derive(Component)]
pub struct Unit {
    pub is_active: bool,
}
#[derive(Component)]
pub struct BuildUnitType;
#[derive(Component)]
pub struct ScrapUnitType;
#[derive(PartialEq, Clone, Copy)]
pub enum HarvestRoutine {
    Nearest,
    FollowPlayer,
}
#[derive(PartialEq, Clone, Copy)]
pub enum ScrapPhase {
    Idle,
    MovingToNode,
    Mining,
    Returning,
    Depositing,
}
#[derive(Component)]
pub struct ScrapState {
    pub phase: ScrapPhase,
    pub timer: Timer,
    pub target_node: Option<Entity>,
    pub routine: HarvestRoutine,
    pub inventory: Inventory,
}
#[derive(Component)]
struct BoundUnitAnimTarget(Entity);
#[derive(Component, PartialEq, Clone, Copy)]
enum LastUnitAnim {
    Static,
    Walk,
}
type ScrapLogicQuery<'w, 's> = Query<'w, 's, (&'static mut Transform, &'static mut Unit, &'static mut ScrapState), (With<ScrapUnitType>, Without<Player>)>;
type ScrapNodeQuery<'w, 's> = Query<'w, 's, (Entity, &'static Transform), (With<ScrapNode>, Without<ScrapUnitType>)>;
type UnitBindQuery<'w, 's> = Query<'w, 's, (Entity, &'static CharacterAnimations), (With<Unit>, Without<Player>, Without<BoundUnitAnimTarget>)>;
pub struct Units3DPlugin;
impl Plugin for Units3DPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            vincular_animacion_units,
            scrap_d_logic,
            actualizar_animacion_units
        ).chain().run_if(in_state(GameState::InGame)));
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
fn vincular_animacion_units(
    mut commands: Commands,
    roots: UnitBindQuery,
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
            commands.entity(root_entity).insert((
                BoundUnitAnimTarget(target_entity),
                LastUnitAnim::Static,
            ));
        }
    }
}
fn scrap_d_logic(
    time: Res<Time>,
    mut player_inventory: ResMut<PlayerInventory>,
    mut scrap_query: ScrapLogicQuery,
    node_query: ScrapNodeQuery,
    player_query: Query<&Transform, (With<Player>, Without<ScrapUnitType>)>,
) {
    let Ok((mut transform, unit, mut state)) = scrap_query.single_mut() else { return; };
    if !unit.is_active { return; }
    let Ok(player_transform) = player_query.single() else { return; };
    if state.routine == HarvestRoutine::FollowPlayer {
        let dist = transform.translation.distance(player_transform.translation);
        if dist > 2.0 {
            let dir = (player_transform.translation - transform.translation).normalize_or_zero();
            transform.translation += dir * 4.0 * time.delta_secs();
            transform.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z));
            state.phase = ScrapPhase::MovingToNode;
        } else {
            state.phase = ScrapPhase::Idle;
        }
        return;
    }
    match state.phase {
        ScrapPhase::Idle => {
            if state.inventory.current_load() >= state.inventory.max_capacity {
                state.phase = ScrapPhase::Returning;
                return;
            }
            let mut nearest_node = None;
            let mut min_dist = f32::MAX;
            for (entity, node_trans) in &node_query {
                let dist = transform.translation.distance(node_trans.translation);
                if dist < min_dist {
                    min_dist = dist;
                    nearest_node = Some(entity);
                }
            }
            if nearest_node.is_some() {
                state.target_node = nearest_node;
                state.phase = ScrapPhase::MovingToNode;
            }
        }
        ScrapPhase::MovingToNode => {
            if let Some(node_entity) = state.target_node {
                if let Ok((_, node_trans)) = node_query.get(node_entity) {
                    let dir = (node_trans.translation - transform.translation).normalize_or_zero();
                    if transform.translation.distance(node_trans.translation) > 2.5 {
                        transform.translation += dir * 4.0 * time.delta_secs();
                        transform.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z));
                    } else {
                        state.phase = ScrapPhase::Mining;
                        state.timer = Timer::from_seconds(1.5, TimerMode::Once);
                    }
                } else {
                    state.phase = ScrapPhase::Idle;
                }
            }
        }
        ScrapPhase::Mining => {
            state.timer.tick(time.delta());
            if state.timer.is_finished() {
                let _ = state.inventory.add_resource(10, 5);
                state.phase = ScrapPhase::Idle;
                state.target_node = None;
            }
        }
        ScrapPhase::Returning => {
            let dir = (player_transform.translation - transform.translation).normalize_or_zero();
            if transform.translation.distance(player_transform.translation) > 2.0 {
                transform.translation += dir * 4.0 * time.delta_secs();
                transform.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z));
            } else {
                state.phase = ScrapPhase::Depositing;
                state.timer = Timer::from_seconds(0.5, TimerMode::Once);
            }
        }
        ScrapPhase::Depositing => {
            state.timer.tick(time.delta());
            if state.timer.is_finished() {
                let s = state.inventory.scrap;
                let si = state.inventory.silicon;
                let _ = player_inventory.0.add_resource(s, si);
                state.inventory.scrap = 0;
                state.inventory.silicon = 0;
                state.phase = ScrapPhase::Idle;
            }
        }
    }
}
fn actualizar_animacion_units(
    mut units: Query<(&CharacterAnimations, &BoundUnitAnimTarget, &Unit, Option<&ScrapState>, &mut LastUnitAnim)>,
    mut players_q: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (anims, bound, unit, scrap_state, mut last_anim) in &mut units {
        let desired = if !unit.is_active {
            LastUnitAnim::Static
        } else if let Some(state) = scrap_state {
            match state.phase {
                ScrapPhase::MovingToNode | ScrapPhase::Returning => LastUnitAnim::Walk,
                _ => LastUnitAnim::Static,
            }
        } else {
            LastUnitAnim::Static
        };
        if *last_anim == desired {
            continue;
        }
        if let Ok((mut player, mut transitions)) = players_q.get_mut(bound.0) {
            match desired {
                LastUnitAnim::Static => {
                    transitions.play(&mut player, anims.static_node, Duration::from_secs_f32(0.1)).repeat();
                }
                LastUnitAnim::Walk => {
                    transitions.play(&mut player, anims.walk_node, Duration::from_secs_f32(0.1)).repeat();
                }

            }
            *last_anim = desired;
        }
    }
}
