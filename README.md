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

## See Also

- [SigmaOS-power-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-power-manager)
- [SigmaOS-suspend](https://github.com/AaryanSinghChauhan09/SigmaOS-suspend)
- [SigmaOS-system-monitor](https://github.com/AaryanSinghChauhan09/SigmaOS-system-monitor)
