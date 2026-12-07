//! SigmaOS battery-manager — battery monitoring and power profile management.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in battery operations.
#[derive(Debug, Error)]
pub enum BatteryError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Battery not found: {0}")]
    BatteryNotFound(String),
    #[error("Invalid battery: {0}")]
    InvalidBattery(String),
}

/// Battery charge status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChargeStatus {
    /// Battery is charging.
    Charging,
    /// Battery is discharging.
    Discharging,
    /// Battery is full.
    Full,
    /// Battery is not charging (held at threshold).
    NotCharging,
    /// Battery status unknown.
    Unknown,
}

/// Power profile to apply based on power source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PowerProfile {
    /// Maximum performance.
    Performance,
    /// Balanced performance and battery life.
    Balanced,
    /// Power saving.
    PowerSaver,
    /// Custom profile.
    Custom(String),
}

/// A battery record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Battery {
    /// Battery identifier (e.g. `BAT0`).
    pub id: String,
    /// Manufacturer name.
    pub manufacturer: Option<String>,
    /// Model name.
    pub model: Option<String>,
    /// Technology (Li-ion, LiPo, NiMH, ...).
    pub technology: Option<String>,
    /// Design capacity in mAh.
    pub design_capacity_mah: Option<u64>,
    /// Last full charge capacity in mAh.
    pub full_charge_capacity_mah: Option<u64>,
    /// Current charge percentage (0-100).
    pub charge_percent: u8,
    /// Current charge status.
    pub status: ChargeStatus,
    /// Voltage in microvolts.
    pub voltage_uv: Option<u64>,
    /// Current in microamps (positive = charging).
    pub current_ua: Option<i64>,
    /// Temperature in tenths of a degree Celsius.
    pub temperature_dc: Option<i64>,
    /// Cycle count.
    pub cycle_count: Option<u64>,
    /// Charge start threshold (percent).
    pub charge_start_threshold: Option<u8>,
    /// Charge end threshold (percent).
    pub charge_end_threshold: Option<u8>,
    /// When the battery was first seen.
    pub first_seen: DateTime<Utc>,
    /// When the battery was last updated.
    pub last_seen: DateTime<Utc>,
}

impl Battery {
    /// Creates a new battery record.
    pub fn new(id: String) -> Result<Self, BatteryError> {
        if id.is_empty() {
            return Err(BatteryError::InvalidBattery("id required".into()));
        }
        let now = Utc::now();
        Ok(Self {
            id,
            manufacturer: None,
            model: None,
            technology: None,
            design_capacity_mah: None,
            full_charge_capacity_mah: None,
            charge_percent: 0,
            status: ChargeStatus::Unknown,
            voltage_uv: None,
            current_ua: None,
            temperature_dc: None,
            cycle_count: None,
            charge_start_threshold: None,
            charge_end_threshold: None,
            first_seen: now,
            last_seen: now,
        })
    }

    /// Returns battery health as a percentage (0-100) based on capacities.
    pub fn health_percent(&self) -> Option<f64> {
        match (self.design_capacity_mah, self.full_charge_capacity_mah) {
            (Some(design), Some(full)) if design > 0 => Some((full as f64 / design as f64) * 100.0),
            _ => None,
        }
    }

    /// Returns estimated time to empty in minutes (rough estimate).
    pub fn estimated_minutes_remaining(&self) -> Option<u64> {
        if self.status == ChargeStatus::Charging || self.status == ChargeStatus::Full {
            return None;
        }
        // Rough: 1% per minute at moderate load — placeholder for real power model.
        Some(self.charge_percent as u64)
    }

    /// Updates the charge level and status.
    pub fn update_charge(&mut self, percent: u8, status: ChargeStatus) {
        self.charge_percent = percent.min(100);
        self.status = status;
        self.last_seen = Utc::now();
    }
}

/// Power source status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PowerSource {
    /// Running on AC power.
    Ac,
    /// Running on battery.
    Battery,
    /// Running on UPS.
    Ups,
    /// Unknown.
    Unknown,
}

/// Battery manager configuration and state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryConfig {
    /// Batteries keyed by ID.
    pub batteries: HashMap<String, Battery>,
    /// Current power source.
    pub power_source: PowerSource,
    /// Profile to use on AC power.
    pub ac_profile: PowerProfile,
    /// Profile to use on battery.
    pub battery_profile: PowerProfile,
    /// Whether battery saver mode is active.
    pub battery_saver: bool,
    /// Battery percentage threshold to auto-enable saver mode.
    pub saver_threshold: u8,
    /// Whether the manager is enabled.
    pub enabled: bool,
}

impl BatteryConfig {
    /// Creates a new configuration.
    pub fn new() -> Self {
        Self {
            batteries: HashMap::new(),
            power_source: PowerSource::Unknown,
            ac_profile: PowerProfile::Performance,
            battery_profile: PowerProfile::Balanced,
            battery_saver: false,
            saver_threshold: 20,
            enabled: true,
        }
    }

    /// Adds a battery.
    pub fn add_battery(&mut self, battery: Battery) -> Result<(), BatteryError> {
        self.batteries.insert(battery.id.clone(), battery);
        Ok(())
    }

    /// Removes a battery.
    pub fn remove_battery(&mut self, id: &str) -> bool {
        self.batteries.remove(id).is_some()
    }

    /// Gets a battery by ID.
    pub fn get_battery(&self, id: &str) -> Option<&Battery> {
        self.batteries.get(id)
    }

    /// Lists all batteries.
    pub fn list_batteries(&self) -> Vec<&Battery> {
        self.batteries.values().collect()
    }

    /// Returns the battery with the lowest charge.
    pub fn lowest_battery(&self) -> Option<&Battery> {
        self.batteries.values().min_by_key(|b| b.charge_percent)
    }

    /// Returns the effective profile for the current power source.
    pub fn current_profile(&self) -> &PowerProfile {
        if self.battery_saver {
            return &PowerProfile::PowerSaver;
        }
        match self.power_source {
            PowerSource::Ac => &self.ac_profile,
            PowerSource::Battery | PowerSource::Ups | PowerSource::Unknown => &self.battery_profile,
        }
    }

    /// Updates power source and returns whether battery saver should toggle.
    pub fn set_power_source(&mut self, source: PowerSource) -> bool {
        self.power_source = source;
        // Re-evaluate battery saver based on lowest battery
        let should_save = self
            .lowest_battery()
            .map(|b| b.charge_percent <= self.saver_threshold)
            .unwrap_or(false);
        let changed = self.battery_saver != should_save;
        self.battery_saver = should_save;
        changed
    }
}

impl Default for BatteryConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Battery manager with JSON persistence.
pub struct BatteryManager {
    pub config: BatteryConfig,
    pub state_path: PathBuf,
}

impl BatteryManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, BatteryError> {
        let config = if state_path.exists() {
            let content = fs::read_to_string(&state_path)?;
            serde_json::from_str(&content)?
        } else {
            BatteryConfig::new()
        };
        Ok(Self { config, state_path })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), BatteryError> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(
            &self.state_path,
            serde_json::to_string_pretty(&self.config)?,
        )?;
        Ok(())
    }

    /// Adds a battery.
    pub fn add_battery(&mut self, battery: Battery) -> Result<(), BatteryError> {
        self.config.add_battery(battery)
    }

    /// Lists batteries.
    pub fn list_batteries(&self) -> Vec<&Battery> {
        self.config.list_batteries()
    }

    /// Sets the power source.
    pub fn set_power_source(&mut self, source: PowerSource) -> bool {
        self.config.set_power_source(source)
    }

    /// Sets the AC profile.
    pub fn set_ac_profile(&mut self, profile: PowerProfile) {
        self.config.ac_profile = profile;
    }

    /// Sets the battery profile.
    pub fn set_battery_profile(&mut self, profile: PowerProfile) {
        self.config.battery_profile = profile;
    }

    /// Returns the current effective profile.
    pub fn current_profile(&self) -> &PowerProfile {
        self.config.current_profile()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn battery(id: &str) -> Battery {
        Battery::new(id.to_string()).unwrap()
    }

    #[test]
    fn test_battery_creation() {
        let b = battery("BAT0");
        assert_eq!(b.id, "BAT0");
        assert_eq!(b.charge_percent, 0);
        assert_eq!(b.status, ChargeStatus::Unknown);
    }

    #[test]
    fn test_battery_validation() {
        assert!(Battery::new("".to_string()).is_err());
    }

    #[test]
    fn test_health_percent() {
        let mut b = battery("BAT0");
        b.design_capacity_mah = Some(5000);
        b.full_charge_capacity_mah = Some(4000);
        assert_eq!(b.health_percent(), Some(80.0));
    }

    #[test]
    fn test_update_charge() {
        let mut b = battery("BAT0");
        b.update_charge(85, ChargeStatus::Discharging);
        assert_eq!(b.charge_percent, 85);
        assert_eq!(b.status, ChargeStatus::Discharging);
    }

    #[test]
    fn test_add_list_batteries() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("battery.json");
        let mut mgr = BatteryManager::new(path).unwrap();
        mgr.add_battery(battery("BAT0")).unwrap();
        mgr.add_battery(battery("BAT1")).unwrap();
        assert_eq!(mgr.list_batteries().len(), 2);
    }

    #[test]
    fn test_lowest_battery() {
        let mut config = BatteryConfig::new();
        let mut b1 = battery("BAT0");
        b1.charge_percent = 80;
        let mut b2 = battery("BAT1");
        b2.charge_percent = 30;
        config.add_battery(b1).unwrap();
        config.add_battery(b2).unwrap();

        assert_eq!(config.lowest_battery().unwrap().id, "BAT1");
    }

    #[test]
    fn test_power_profiles() {
        let mut config = BatteryConfig::new();
        config.power_source = PowerSource::Ac;
        assert_eq!(config.current_profile(), &PowerProfile::Performance);

        config.power_source = PowerSource::Battery;
        assert_eq!(config.current_profile(), &PowerProfile::Balanced);

        config.battery_saver = true;
        assert_eq!(config.current_profile(), &PowerProfile::PowerSaver);
    }

    #[test]
    fn test_battery_saver_threshold() {
        let mut config = BatteryConfig::new();
        config.saver_threshold = 20;
        let mut b = battery("BAT0");
        b.charge_percent = 15;
        config.add_battery(b).unwrap();

        let changed = config.set_power_source(PowerSource::Battery);
        assert!(changed);
        assert!(config.battery_saver);
        assert_eq!(config.current_profile(), &PowerProfile::PowerSaver);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("battery.json");
        let mut mgr = BatteryManager::new(path.clone()).unwrap();
        mgr.add_battery(battery("BAT0")).unwrap();
        mgr.set_power_source(PowerSource::Ac);
        mgr.save().unwrap();

        let loaded = BatteryManager::new(path).unwrap();
        assert_eq!(loaded.config.batteries.len(), 1);
        assert_eq!(loaded.config.power_source, PowerSource::Ac);
    }

    #[test]
    fn test_estimated_time() {
        let mut b = battery("BAT0");
        b.charge_percent = 50;
        b.status = ChargeStatus::Discharging;
        assert_eq!(b.estimated_minutes_remaining(), Some(50));

        b.status = ChargeStatus::Charging;
        assert_eq!(b.estimated_minutes_remaining(), None);
    }

    #[test]
    fn test_charge_thresholds() {
        let mut b = battery("BAT0");
        b.charge_start_threshold = Some(20);
        b.charge_end_threshold = Some(80);
        assert_eq!(b.charge_start_threshold, Some(20));
        assert_eq!(b.charge_end_threshold, Some(80));
    }
}
