<h1 align="center">Slate Digital Fg Eq 2 - Precision Audio Equalizer Plugin for Windows 10/11</h1>

<p align="center"><i>Slate Digital Fg Eq 2 is a parametric equalizer plugin for mixing and mastering engineers running Windows 10/11 DAWs. This page documents requirements, configuration paths, engine modes, shortcuts, CLI flags, and common Windows-specific fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Slate Digital Fg Eq 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://small-owl-commit.github.io/slate-digital-fg-eq-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Slate Digital Fg Eq 2 ships as a VST3/AX/AAX-style equalizer module with per-band gain, frequency, and Q controls, plus switchable phase and oversampling behavior. The sections below target producers, mixers, and post engineers who need to script, diagnose, or tune the plugin on Windows.

### What It Does

Fg Eq 2 provides multiple parametric bands for subtractive carving and additive shaping, with adjustable filter slopes for vocal de-mudding, low-end tightening, and high-shelf air. It runs inside a host DAW as an insert on mono or stereo tracks.

### Who It Is For

Mix engineers polishing vocal chains, mastering engineers controlling sub-bass bloom, and producers who want repeatable EQ presets across sessions. Power users will care about the configuration paths and CLI flags documented below.

### What Ships in the Build

The Windows installer deploys the plugin binaries for the selected format(s), a standalone preset manager, and the `fgctl` helper binary used for headless validation and preset import/export.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core x64, SSE4.2 | Quad-core x64, AVX2 |
| RAM | 4 GB | 16 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 400 MB free | 1 GB free (SSD) |
| Host format | VST3 64-bit host | VST3 or AAX 64-bit host with sidechain support |

## Key Features

* **Parametric Band Editing** , drag nodes to change frequency, gain, and Q, or type values into the numeric fields.
* **Switchable Filter Slopes** , toggles 6/12/18/24 dB per octave on each band.
* **Oversampling Control** , selects 1x, 2x, or 4x internal oversampling per instance.
* **Phase Mode Toggle** , switches between minimum-phase and linear-phase processing.
* **A/B Snapshot Compare** , stores two parameter states and toggles between them.
* **Delta Audition** , outputs only the difference between input and processed signal.
* **Preset Manager** , saves, tags, and imports `.fgeq2preset` files through the standalone window.
* **Offline Render Validation** , runs the `fgctl validate` pass to check for denormals and NaN output.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\SlateDigital\FgEq2\settings.json` | User preferences, theme, and default oversampling |
| `%APPDATA%\SlateDigital\FgEq2\presets\` | User preset store (`.fgeq2preset` files) |
| `%LOCALAPPDATA%\SlateDigital\FgEq2\cache\` | IR and oversampling kernel cache |
| `%LOCALAPPDATA%\SlateDigital\FgEq2\logs\` | Rotating logs (`fgcore.log`, `fgctl.log`) |
| `%PROGRAMDATA%\SlateDigital\FgEq2\factory\` | Factory presets shipped with the installer |
| `%PROGRAMDATA%\SlateDigital\FgEq2\license.dat` | Machine-bound license cache |

| Setting | Default | Notes |
|---|---|---|
| `oversample` | `2x` | Per-instance; options are `1x`, `2x`, `4x` |
| `phase_mode` | `min` | `min` or `linear`; linear adds latency |
| `auto_gain_match` | `false` | Enables loudness compensation on band edits |
| `update_channel` | `stable` | `stable`, `beta`, `nightly` |
| `log_level` | `info` | `error`, `warn`, `info`, `debug`, `trace` |
| `telemetry` | `on` | Anonymous usage counters; disable for air-gapped rigs |
| `gui_scale` | `auto` | `auto`, `100`, `125`, `150`, `200` (percent) |

## Engine Comparison

| Mode | Oversampling | Latency (samples @ 48 kHz) | CPU (1 stereo instance) | Best For |
|---|---|---|---|---|
| Minimum Phase 1x | 1x | 0 | ~1.8% | Tracking, low-latency monitoring |
| Minimum Phase 2x | 2x | 0 | ~3.4% | Standard mixing chains |
| Minimum Phase 4x | 4x | 0 | ~6.9% | Heavy high-shelf work |
| Linear Phase 2x | 2x | 96 | ~4.1% | Mastering buses, parallel chains |
| Linear Phase 4x | 4x | 192 | ~8.2% | Critical mastering, A/B against analog |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Add band at cursor | `Shift` + click on EQ curve |
| Delete selected band | `Delete` |
| Toggle band bypass | `Ctrl` + click on node |
| Cycle filter slope on band | `Alt` + scroll on node |
| A/B state toggle | `A` |
| Copy current state to B | `Ctrl` + `B` |
| Toggle delta audition | `D` |
| Toggle oversampling (1x/2x/4x) | `Ctrl` + `O` |
| Open preset browser | `P` |
| Reset selected band to zero | `Ctrl` + double-click node |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--preset` | `path` | Load a `.fgeq2preset` file for the headless run |
| `--input` | `path.wav` | Source WAV rendered through the current preset |
| `--output` | `path.wav` | Destination WAV; overwrites if present |
| `--oversample` | `1x\|2x\|4x` | Overrides the preset's oversampling mode |
| `--phase` | `min\|linear` | Overrides the preset's phase mode |
| `--validate` | none | Runs NaN/denormal scan without writing output |
| `--log-level` | `error\|warn\|info\|debug\|trace` | Sets log verbosity for the process |
| `--quiet` | none | Suppresses stdout, keeps the log file |

```bash
fgctl render --preset "%APPDATA%\SlateDigital\FgEq2\presets\vocal-carve.fgeq2preset" --input in.wav --output out.wav --oversample 4x --phase linear
```

| Exit Code | Meaning |
|---|---|
| `0` | Success |
| `2` | Invalid argument or unknown flag |
| `3` | Preset file missing or unreadable |
| `5` | Host format not licensed for this machine |
| `7` | Validation failed (NaN or denormal output) |

## Troubleshooting

### Plugin not showing in host after install

The VST3 lands in the user VST3 folder, but some hosts only scan the system folder.

1. Confirm `%LOCALAPPDATA%\Programs\Common\VST3\FgEq2.vst3` exists.
2. In your DAW, rescan the VST3 plugin folder explicitly rather than relying on cache.
3. Copy the `.vst3` bundle into `C:\Program Files\Common Files\VST3\` if the host is a system-wide scanner.
4. Restart the host; VST3 caches in `%APPDATA%\<Host>\` may need manual purge.

### Crackling or dropouts at 4x oversampling

4x mode pushes one instance past a single core on older CPUs during dense automation.

1. Drop the instance to 2x via `Ctrl` + `O` and compare CPU in Task Manager.
2. Raise the host audio buffer to 512 or 1024 samples.
3. Close other real-time plugins on the same track to free the thread.
4. Set `gui_scale` to `100` to reduce UI redraw cost.

### License resets after Windows update

Machine-bound license cache invalidates after certain OS or hardware changes.

1. Check `%PROGRAMDATA%\SlateDigital\FgEq2\license.dat` still exists.
2. Re-run the installer's "Repair" option to refresh the fingerprint.
3. Sign in to the Slate Digital account helper and re-authorize the machine.
4. If the machine ID changed, deactivate the old machine in your account dashboard first.

### Preset import fails silently

`.fgeq2preset` files copied from another machine may carry a schema version newer than the local build.

1. Open `%LOCALAPPDATA%\SlateDigital\FgEq2\logs\fgcore.log` and search for `schema_version`.
2. Compare against the version shipped in `settings.json`.
3. Update the plugin to the same or newer build than the preset's schema.
4. Re-run the import from the preset manager, not by drag and drop.

## FAQ

### Why does linear phase add latency to my bus?

Linear phase mode uses FIR filtering with a fixed lookahead, so it reports latency to the host. Set `phase_mode` to `min` on tracking channels and keep `linear` for mastering buses where host latency compensation is reliable.

### Can I run Fg Eq 2 outside a DAW?

Partially. `fgctl` renders WAV files headlessly using a saved preset, but it does not host a live audio stream. Use it for batch processing, not real-time monitoring.

### How do I carry presets between two Windows machines?

Copy the contents of `%APPDATA%\SlateDigital\FgEq2\presets\` and keep the matching schema version on both installs. Factory presets in `%PROGRAMDATA%` are overwritten by the installer and should not be edited.

## Notes

Slate Digital Fg Eq 2 is a product of Slate Digital. Windows, VST, and AAX are trademarks of their respective owners. Feature availability may change between builds; consult the in-app release notes for the exact set shipped with your installer.