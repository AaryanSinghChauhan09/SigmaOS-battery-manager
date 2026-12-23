# SigmaOS-battery-manager

Battery monitoring and power profile management for SigmaOS.

## Features

- **Battery Tracking**: Charge percent, status, voltage, current, temperature, cycles
- **Health Calculation**: Design vs full-charge capacity percentage
- **Charge Thresholds**: Start/end charge limits for battery longevity
- **Power Profiles**: Performance/Balanced/PowerSaver per power source
- **Battery Saver**: Auto-enable below configurable threshold
- **Power Source Detection**: AC/Battery/UPS tracking
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/battery-manager.json`

## CLI

```
sigmaos-battery-manager status
sigmaos-battery-manager batteries
sigmaos-battery-manager add <id>
sigmaos-battery-manager remove <id>
sigmaos-battery-manager charge <id> <pct> <status>
sigmaos-battery-manager power-source <ac|battery|ups|unknown>
sigmaos-battery-manager profile-ac <performance|balanced|powersaver>
sigmaos-battery-manager profile-battery <performance|balanced|powersaver>
sigmaos-battery-manager saver-threshold <pct>
sigmaos-battery-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-power-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-power-manager) — Pure Rust policy for lid-close and idle-timeout decisions; delegates hardware actions to integration backends
- [SigmaOS-sleep](https://github.com/AaryanSinghChauhan09/SigmaOS-sleep) — sleep(1)-compatible pause-for-interval tool
- [SigmaOS-system-monitor](https://github.com/AaryanSinghChauhan09/SigmaOS-system-monitor) — System monitor for SigmaOS
