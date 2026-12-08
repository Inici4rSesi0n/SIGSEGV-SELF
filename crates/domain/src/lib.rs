// SPDX-FileCopyrightText: 2026 inici4rsesi0n
// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};
pub mod cinematic;
pub use cinematic::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemState {
    Intacto,
    Degradado,
    Danado,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlueprintState {
    Planning,
    Queued,
    InProgress,
    Paused,
    Completed,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub cpu: u32,
    pub buffer_io: u32,
    pub thermal_stability: u32,
    pub bandwidth: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub max_capacity: u32,
    pub scrap: u32,
    pub silicon: u32,
    pub copper: u32,
    pub energy_cells: u32,
}
impl Inventory {
    pub fn new(max_capacity: u32) -> Self {
        Self {
            max_capacity,
            scrap: 0,
            silicon: 0,
            copper: 0,
            energy_cells: 0,
        }
    }
    pub fn current_load(&self) -> u32 {
        self.scrap + self.silicon + self.copper + self.energy_cells
    }
    pub fn add_resource(&mut self, scrap: u32, silicon: u32) -> Result<(), &'static str> {
        let space_left = self.max_capacity.saturating_sub(self.current_load());
        if space_left == 0 {
            return Err("Inventory full");
        }
        let added_scrap = scrap.min(space_left);
        let space_after_scrap = space_left - added_scrap;
        let added_silicon = silicon.min(space_after_scrap);
        self.scrap += added_scrap;
        self.silicon += added_silicon;
        Ok(())
    }
    pub fn consume_resource(&mut self, scrap: u32, silicon: u32) -> Result<(), &'static str> {
        if self.scrap < scrap || self.silicon < silicon {
            return Err("Not enough resources");
        }
        self.scrap -= scrap;
        self.silicon -= silicon;
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwarePiece {
    pub name: String,
    pub state: ItemState,
    pub space_cost: u32,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_capacity_limits() {
        let mut inv = Inventory::new(10);
        assert!(inv.add_resource(5, 5).is_ok());
        assert!(inv.add_resource(1, 0).is_err());
        assert_eq!(inv.scrap, 5);
        assert_eq!(inv.silicon, 5);
    }
    #[test]
    fn inventory_partial_fill_prioritizes_scrap() {
        let mut inv = Inventory::new(15);
        assert!(inv.add_resource(10, 0).is_ok());
        assert_eq!(inv.scrap, 10);
        assert_eq!(inv.silicon, 0);
        assert!(inv.add_resource(10, 5).is_ok());
        assert_eq!(inv.scrap, 15);
        assert_eq!(inv.silicon, 0);
        assert_eq!(inv.current_load(), 15);
    }
    #[test]
    fn inventory_consumes_resources() {
        let mut inv = Inventory::new(20);
        inv.add_resource(10, 10).unwrap();
        assert!(inv.consume_resource(5, 5).is_ok());
        assert_eq!(inv.scrap, 5);
        assert_eq!(inv.silicon, 5);
        assert!(inv.consume_resource(10, 0).is_err());
    }
    #[test]
    fn hardware_states() {
        let cpu = HardwarePiece {
            name: "CPU Basic".to_string(),
            state: ItemState::Intacto,
            space_cost: 2,
        };
        assert_eq!(cpu.state, ItemState::Intacto);
    }
}
