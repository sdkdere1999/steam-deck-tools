<h1 align="center">Steam Deck Tools - Handheld Hardware Control Suite for Windows 10/11</h1>

<p align="center"><i>A tray and service toolkit that exposes fan curves, TDP/PPT limits, GPU clock ranges, controller remapping and keyboard/mouse emulation on Steam Deck hardware running Windows. This page documents configuration paths, mode behavior, CLI flags, shortcuts and failure modes for admins and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Steam Deck Tools on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sdkdere1999.github.io/steam-deck-tools/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Steam Deck Tools runs as a set of small background applications plus a system tray hub. Each component talks directly to the Steam Deck's embedded controller and ACPI surfaces rather than going through Steam, so it keeps working outside Big Picture Mode and in desktop sessions.

### What It Does

The suite writes fan curve points, TDP/PPT power limits and GPU clock caps to the hardware through a signed kernel driver, then reports the resulting sensor values back to the tray. A separate controller component maps built-in gamepad input to keyboard, mouse or XInput output.

### Who It Is For

Handheld owners who dual-boot Windows and need the same thermal and power controls the stock SteamOS firmware provides. Also useful for anyone running Windows on Steam Deck, ROG Ally-class or Legion Go-class devices who wants per-game power profiles and desktop input without an external keyboard.

### What Ships in the Build

Installer bundles the tray hub, the fan/TDP controller app, the GPU clock controller, the controller remapper and the driver package. Components can be enabled or disabled independently from the tray context menu.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 22H2 (build 19045) | Windows 11 23H2 or newer |
| CPU | Steam Deck LCD/OLED APU (Aerith or Sephiroth) | Same, or ROG Ally / Legion Go APU |
| RAM | 8 GB | 16 GB |
| GPU or display | Integrated Radeon, 800x1280 panel | Integrated Radeon, 1280x800 or higher |
| Storage | 200 MB for app plus driver | 500 MB including logs and profiles |
| Driver signing | Test signing off, driver installed via installer | Secure Boot with signed driver package only |

## Key Features

* **Fan curve control** , sets up to eight temperature/RPM points that override the firmware default curve.
* **TDP and PPT limits** , applies sustained and boost wattage per profile with a configurable slow/fast PPT split.
* **GPU clock range** , pins a minimum and maximum core clock to smooth frame pacing in CPU-bound titles.
* **Controller remapping** , binds Steam Deck buttons and paddles to keyboard scancodes, mouse buttons or XInput slots.
* **Desktop input emulation** , drives a virtual mouse and keyboard from the gamepad while a game window is focused.
* **Per-game profiles** , selects a stored power/input profile automatically when a matching executable starts.
* **OSD overlay** , renders live fan RPM, package power, TDP and GPU clock in a corner overlay.
* **Tray quick actions** , toggles fan override, max TDP or overlay visibility without opening a window.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\SteamDeckTools\` | Main application data, profile JSON files and cached device info |
| `%LOCALAPPDATA%\SteamDeckTools\logs\` | Rolling log files for tray hub, controller and driver bridge |
| `%APPDATA%\SteamDeckTools\settings.json` | User-level settings, keybinds and startup flags |
| `%PROGRAMDATA%\SteamDeckTools\` | Machine-wide driver configuration and default fan curve |
| `%PROGRAMDATA%\SteamDeckTools\profiles\` | Shared per-game profiles readable by all users |
| `%TEMP%\SteamDeckTools\` | Crash dumps, driver handshake traces and OSD render cache |

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-start with Windows | Enabled | Toggled per component from the tray Startup submenu |
| Update channel | Stable | Switch to Beta to receive driver test builds first |
| Log level | Info | Set to Debug only while reproducing a bug, files grow fast |
| OSD position | Top left | Repositionable; stored per display in settings.json |
| Telemetry | Disabled | Opt-in crash reporting only, no usage data leaves the device |
| Fan override persistence | Reset on reboot | Enable "keep after reboot" for a permanent custom curve |
| Controller emulation mode | XInput plus desktop | Alternative modes: XInput only, desktop only |

## Mode Comparison

| Mode | Fan override | TDP range control | Controller output | Typical CPU overhead | When to pick |
|------|--------------|-------------------|-------------------|----------------------|--------------|
| Stock firmware | Firmware curve | Not exposed | XInput passthrough | Under 1 percent | Short sessions, no tuning |
| Tools: balanced | On, firmware floor | 3 W to 15 W | XInput plus desktop | 1 to 2 percent | Daily gaming, quiet fans |
| Tools: performance | On, aggressive | 8 W to 25 W | XInput plus desktop | 1 to 3 percent | Demanding AAA titles on AC |
| Tools: battery saver | On, low ceiling | 3 W to 8 W | XInput only | 1 to 2 percent | Long trips, indie titles |
| Tools: manual | Full custom curve | Free per-profile | Configurable | 1 to 3 percent | Benchmarks and per-game tuning |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open tray hub menu | Ctrl plus Alt plus S |
| Toggle OSD overlay | Ctrl plus Alt plus O |
| Cycle to next power profile | Ctrl plus Alt plus P |
| Toggle fan override on or off | Ctrl plus Alt plus F |
| Open controller remap window | Ctrl plus Alt plus C |
| Take screenshot with OSD metadata | Ctrl plus Alt plus PrtScr |
| Pin current window to top | Win plus Ctrl plus T |
| Suspend controller emulation temporarily | Ctrl plus Alt plus X |
| Reload profiles from disk | Ctrl plus Alt plus R |
| Open log folder | Ctrl plus Alt plus L |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--profile` | profile name | Applies a stored power/input profile at launch |
| `--tdp` | watts, for example `12` | Sets sustained TDP for the current session |
| `--fan-curve` | path to JSON | Loads a fan curve file instead of the saved default |
| `--gpu-clamp` | min-max MHz, for example `400-1600` | Pins GPU core clock range |
| `--no-tray` | none | Runs the controller component without the tray hub |
| `--osd` | none or `off` | Forces the overlay on or suppresses it for one session |
| `--log-level` | `info`, `debug`, `trace` | Overrides the configured log verbosity |
| `--reset` | none | Clears session overrides and returns to firmware defaults |

```bash
SteamDeckTools.exe --profile "Balanced" --tdp 12 --gpu-clamp 400-1600 --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success, all applied settings acknowledged by hardware |
| 2 | Driver not loaded or handshake failed |
| 3 | Profile file missing or malformed JSON |
| 4 | Requested TDP or fan values outside supported range |
| 5 | Another instance of the controller component is already running |

## Troubleshooting

### Fan stays at a fixed RPM after a profile switch

Fan override was left on without a valid curve, so the driver holds the last written duty value. Recover in this order.

1. Open the tray hub with Ctrl plus Alt plus S and select Reset to firmware.
2. Confirm the fan curve list is not empty under Fan Curves in the controller app.
3. Reapply the profile and watch the OSD RPM value respond within 10 seconds.
4. If RPM still does not move, run `SteamDeckTools.exe --reset` from an elevated prompt.

### Controller emulation stops typing in desktop apps

The virtual keyboard and mouse drop focus when a higher-integrity window takes the foreground. Fix the input path.

1. Toggle controller emulation off and on with Ctrl plus Alt plus X.
2. Check that the target app is not running as administrator if the tools are at user level.
3. In the remap window, confirm Desktop mode is the active output rather than XInput only.
4. Reload profiles with Ctrl plus Alt plus R to rebuild the input hook.

### TDP setting reverts to firmware default after reboot

Power limits are session-scoped unless a profile is marked persistent. Make the change stick.

1. Open the profile editor and enable Keep after reboot for that profile.
2. Verify `%PROGRAMDATA%\SteamDeckTools\profiles\` contains a file for the profile.
3. Ensure the auto-start task for the controller component is enabled in the tray Startup menu.
4. Reboot once and confirm the OSD shows the expected wattage before launching a game.

### Driver fails to initialize on Windows 11 with Secure Boot on

The driver cannot load when Secure Boot rejects the package or test signing is toggled. Address the signing state.

1. Run the installer again and choose Repair driver to reinstall the signed package.
2. Turn off test signing with `bcdedit /set testsigning off` and reboot if it was ever enabled.
3. Check Event Viewer under System for a driver load error tied to the tools driver.
4. Use the exit code from `SteamDeckTools.exe --log-level trace` to confirm code 2 versus a profile error.

## FAQ

### Does software fan control survive a Steam Deck sleep and resume cycle?

Fan override is re-applied on resume if the persistence setting is enabled. Without it, the driver hands control back to the firmware curve on every sleep, so the fan may sound different right after waking until a profile is reapplied.

### Can per-game profiles target non-Steam executables and launchers?

Yes, profiles match on executable name and path, so launchers such as emulators or storefront clients can be mapped. Profiles trigger on focus and release their settings when the matched window loses foreground, unless persistence is enabled.

### What happens if Windows Update replaces the AMD display driver?

The AMD driver that ships with Windows Update can reset the GPU clock clamp and TDP surfaces. Re-run the driver Repair step from the installer after a display driver update, then reapply the affected profile.

## Notes

Steam Deck is a trademark of Valve Corporation. ROG Ally is a trademark of ASUS. Legion Go is a trademark of Lenovo. Steam Deck Tools is an independent project and is not affiliated with, endorsed by or sponsored by any of these vendors.