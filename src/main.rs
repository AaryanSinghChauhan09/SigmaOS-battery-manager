use sigmaos_battery_manager::{Battery, BatteryManager, ChargeStatus, PowerProfile, PowerSource};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/battery-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/battery-manager.json"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  status                  Show battery and power status");
        eprintln!("  batteries               List batteries");
        eprintln!("  add <id>                Add battery");
        eprintln!("  remove <id>             Remove battery");
        eprintln!(
            "  charge <id> <pct> <status>  Update charge (charging|discharging|full|notcharging)"
        );
        eprintln!("  power-source <ac|battery|ups|unknown>  Set power source");
        eprintln!("  profile-ac <performance|balanced|powersaver>  Set AC profile");
        eprintln!("  profile-battery <performance|balanced|powersaver>  Set battery profile");
        eprintln!("  saver-threshold <pct>   Set battery saver threshold");
        eprintln!("  path                    Show state path");
        process::exit(1);
    }

    let mut mgr = BatteryManager::new(state_path())?;

    match args[1].as_str() {
        "status" => {
            println!("Power source: {:?}", mgr.config.power_source);
            println!("Current profile: {:?}", mgr.current_profile());
            println!("Battery saver: {}", mgr.config.battery_saver);
            println!("Batteries: {}", mgr.config.batteries.len());
            for b in mgr.list_batteries() {
                println!(
                    "  {}: {}% {:?} health={:?} temp={:?} cycles={:?}",
                    b.id,
                    b.charge_percent,
                    b.status,
                    b.health_percent(),
                    b.temperature_dc,
                    b.cycle_count
                );
            }
        }
        "batteries" => {
            for b in mgr.list_batteries() {
                println!(
                    "{} {}% {:?} mfr={:?} model={:?} tech={:?}",
                    b.id, b.charge_percent, b.status, b.manufacturer, b.model, b.technology
                );
            }
        }
        "add" => {
            if args.len() < 3 {
                eprintln!("Usage: {} add <id>", args[0]);
                process::exit(1);
            }
            mgr.add_battery(Battery::new(args[2].clone())?)?;
            mgr.save()?;
            println!("Battery added");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            if mgr.config.remove_battery(&args[2]) {
                mgr.save()?;
                println!("Battery removed");
            } else {
                eprintln!("Battery not found");
                process::exit(1);
            }
        }
        "charge" => {
            if args.len() < 5 {
                eprintln!("Usage: {} charge <id> <pct> <status>", args[0]);
                process::exit(1);
            }
            let pct: u8 = args[3].parse()?;
            let status = match args[4].as_str() {
                "charging" => ChargeStatus::Charging,
                "discharging" => ChargeStatus::Discharging,
                "full" => ChargeStatus::Full,
                "notcharging" => ChargeStatus::NotCharging,
                _ => ChargeStatus::Unknown,
            };
            if let Some(b) = mgr.config.batteries.get_mut(&args[2]) {
                b.update_charge(pct, status);
                mgr.set_power_source(mgr.config.power_source.clone());
                mgr.save()?;
                println!("Charge updated");
            } else {
                eprintln!("Battery not found");
                process::exit(1);
            }
        }
        "power-source" => {
            if args.len() < 3 {
                eprintln!("Usage: {} power-source <ac|battery|ups|unknown>", args[0]);
                process::exit(1);
            }
            let source = match args[2].as_str() {
                "ac" => PowerSource::Ac,
                "battery" => PowerSource::Battery,
                "ups" => PowerSource::Ups,
                _ => PowerSource::Unknown,
            };
            mgr.set_power_source(source);
            mgr.save()?;
            println!("Power source set");
        }
        "profile-ac" | "profile-battery" => {
            if args.len() < 3 {
                eprintln!("Usage: {} <cmd> <performance|balanced|powersaver>", args[1]);
                process::exit(1);
            }
            let profile = match args[2].as_str() {
                "performance" => PowerProfile::Performance,
                "balanced" => PowerProfile::Balanced,
                "powersaver" => PowerProfile::PowerSaver,
                _ => {
                    eprintln!("Invalid profile");
                    process::exit(1);
                }
            };
            if args[1] == "profile-ac" {
                mgr.set_ac_profile(profile);
            } else {
                mgr.set_battery_profile(profile);
            }
            mgr.save()?;
            println!("Profile set");
        }
        "saver-threshold" => {
            if args.len() < 3 {
                eprintln!("Usage: {} saver-threshold <pct>", args[0]);
                process::exit(1);
            }
            mgr.config.saver_threshold = args[2].parse()?;
            mgr.save()?;
            println!("Saver threshold set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
