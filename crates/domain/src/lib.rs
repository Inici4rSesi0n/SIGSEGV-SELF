// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
mod cinematic;
pub use cinematic::*;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageType {
    Physical,
    Cyber,
    Bio,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStats {
    pub health: u32,
    pub max_health: u32,
    pub attack: u32,
    pub defense: u32,
}
impl PlayerStats {
    pub fn new(max_health: u32, attack: u32, defense: u32) -> Self {
        Self {
            health: max_health,
            max_health,
            attack,
            defense,
        }
    }
    pub fn is_alive(&self) -> bool {
        self.health > 0
    }
}
pub fn calculate_damage(
    attacker: &PlayerStats,
    defender: &PlayerStats,
    damage_type: DamageType,
) -> u32 {
    let base = attacker.attack;
    let mitigation = match damage_type {
        DamageType::Physical => defender.defense,
        DamageType::Cyber => defender.defense / 2,
        DamageType::Bio => 0,
    };
    base.saturating_sub(mitigation)
}
pub fn apply_damage(stats: &mut PlayerStats, damage: u32) {
    stats.health = stats.health.saturating_sub(damage);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical_damage_is_reduced_by_defense() {
        let attacker = PlayerStats::new(100, 20, 5);
        let defender = PlayerStats::new(100, 10, 8);
        assert_eq!(
            calculate_damage(&attacker, &defender, DamageType::Physical),
            12
        );
    }
    #[test]
    fn cyber_damage_ignores_half_defense() {
        let attacker = PlayerStats::new(100, 20, 5);
        let defender = PlayerStats::new(100, 10, 8);
        assert_eq!(
            calculate_damage(&attacker, &defender, DamageType::Cyber),
            16
        );
    }
    #[test]
    fn bio_damage_ignores_defense() {
        let attacker = PlayerStats::new(100, 20, 5);
        let defender = PlayerStats::new(100, 10, 8);
        assert_eq!(calculate_damage(&attacker, &defender, DamageType::Bio), 20);
    }
    #[test]
    fn damage_does_not_go_negative() {
        let attacker = PlayerStats::new(100, 3, 5);
        let defender = PlayerStats::new(100, 10, 10);
        assert_eq!(
            calculate_damage(&attacker, &defender, DamageType::Physical),
            0
        );
    }
    #[test]
    fn player_dies_when_health_reaches_zero() {
        let mut stats = PlayerStats::new(100, 10, 5);
        apply_damage(&mut stats, 150);
        assert_eq!(stats.health, 0);
        assert!(!stats.is_alive());
    }
}
