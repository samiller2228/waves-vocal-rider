<h1 align="center">Waves Vocal Rider - Automatic Vocal Level Automation for Windows 10/11</h1>

<p align="center"><i>Waves Vocal Rider writes real-time gain automation for vocal tracks so the lead sits evenly against the backing track without hand-drawn fader moves. This page covers requirements, configuration paths, comparison modes, shortcut bindings, CLI flags, and fixes for common Windows 10/11 issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-dc2626?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Waves Vocal Rider on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://samiller2228.github.io/waves-vocal-rider/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Waves Vocal Rider is a plugin that analyzes vocal level against a sidechain reference and writes fader automation in real time, so mix engineers stop drawing gain curves by hand. It ships as VST3, VST2, and AAX for 64-bit Windows hosts.

### What It Does

The plugin reads incoming vocal loudness and compares it to a target range or to a sidechain feed of the full mix, then outputs compensating gain moves. Output gain is bounded by a user-set range so quiet passages stay quiet and loud phrases do not get crushed flat.

### Who It Is For

Mixing and mastering engineers, podcast and voiceover editors, and home recordists who want consistent vocal level against a music bed. It suits both real-time monitoring workflows and offline render passes in a DAW.

### What Ships in the Build

The installer places the 64-bit VST3 and VST2 binaries, the AAX plugin for Pro Tools, a presets library, and the license manager component. Standalone operation is not offered; the plugin runs inside a host.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1909 or later) | Windows 11 64-bit, current build |
| CPU | Intel Core i3 / AMD Ryzen 3, SSE4.2 | Intel Core i7 / AMD Ryzen 7 or better |
| RAM | 8 GB | 16 GB or more |
| Display | 1280x800, 100% scaling | 1920x1080, 125% scaling |
| Storage | 500 MB free for plugin and presets | 1 GB free on an SSD |
| Host | 64-bit VST3, VST2, or AAX host | VST3 host with sidechain routing support |

## Key Features

* **Riding Range** , caps the maximum gain move in either direction to keep automation musical.
* **Sidechain Reference** , reads the full mix on a sidechain bus and rides the vocal against it.
* **Target Range Mode** , compares the vocal to a fixed loudness window instead of a sidechain feed.
* **Output Metering** , displays incoming and outgoing level plus current gain offset in real time.
* **Automation Write** , writes gain curves back to the host timeline for later edits.
* **Preset Library** , stores vocal, podcast, and dialogue starting points with recallable parameters.
* **Lookahead Buffer** , smooths gain moves ahead of transients so consonants do not pump.
* **Bypass and A/B** , toggles processing for comparison without unloading the plugin.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\Waves\Vocal Rider\` | Shared plugin data, factory presets, and license state |
| `%APPDATA%\Waves\Vocal Rider\` | Per-user settings, recent sessions, and UI layout |
| `%LOCALAPPDATA%\Waves\Vocal Rider\Logs\` | Plugin log files for host and scan diagnostics |
| `%PROGRAMFILES%\Common Files\VST3\Waves\` | Installed VST3 binary location scanned by the host |
| `%APPDATA%\Waves\License\` | License cache and auth token storage |

| Setting | Default | Notes |
|---|---|---|
| Riding Range | 12 dB | Maximum gain offset in either direction; lower for tight mixes |
| Target Range Mode | Sidechain | Choose sidechain reference or fixed loudness window |
| Output Level | 0.0 dB | Makeup gain applied after riding |
| Lookahead | 5 ms | Increase for smoother moves, adds latency |
| Automation Write | Off | Enable to record gain curves to the host timeline |
| UI Scaling | 100% | Adjust for high-DPI monitors at 125% or 150% |
| Log Level | Info | Set to Debug for host-scan diagnostic captures |

## Engine Comparison

| Mode | Latency | CPU Load | Gain Behavior | Best For |
|---|---|---|---|---|
| Sidechain Reference | ~5 ms | Moderate | Rides against full mix feed | Music mixing with a reference track |
| Target Range | ~2 ms | Low | Rides to fixed loudness window | Podcast and dialogue editing |
| Output Compensation | ~8 ms | Higher | Rides plus makeup gain correction | Mastering chain placement |
| Bypass | 0 ms | Negligible | Passes signal unchanged | A/B comparison only |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Bypass plugin processing | `Ctrl+B` |
| Reset riding range to default | `Ctrl+Shift+R` |
| Open preset browser | `Ctrl+P` |
| Save current preset | `Ctrl+S` |
| A/B toggle comparison | `Ctrl+Shift+A` |
| Toggle automation write | `Ctrl+W` |
| Clear automation snapshot | `Ctrl+Delete` |
| Open plugin settings | `Alt+S` |
| Copy settings to clipboard | `Ctrl+Shift+C` |
| Restore focus to host timeline | `Esc` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--install-vst3` | `<path>` | Install VST3 binary into a custom host folder |
| `--library-path` | `<path>` | Point license and preset library to a shared location |
| `--rescan` | none | Force host plugin rescan after install |
| `--preset <name>` | `<preset>` | Load a saved preset on plugin instantiation |
| `--render-mode` | `realtime` or `offline` | Select processing mode for batch exports |
| `--write-automation` | none | Enable gain automation write on load |
| `--log-level` | `info` or `debug` | Set plugin logging verbosity |
| `--stereo-link` | none | Lock left and right gain moves together |

```bash
vocalrider-cli.exe --install-vst3 "C:\Program Files\Common Files\VST3" --rescan --log-level debug
```

| Exit Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Invalid flag or argument |
| 2 | Host folder not writable |
| 3 | Plugin scan timed out |
| 4 | License not found |

## Troubleshooting

### Plugin absent from host after install

Host scan does not list Vocal Rider under VST3 after running the installer.
1. Confirm the VST3 binary exists under `%PROGRAMFILES%\Common Files\VST3\Waves\`.
2. Open the host plugin manager and run a full rescan with cached files cleared.
3. Verify the host is 64-bit; 32-bit DAWs cannot load the plugin.
4. Run `vocalrider-cli.exe --rescan --log-level debug` and check the log in `%LOCALAPPDATA%\Waves\Vocal Rider\Logs\`.

### Rider produces no gain movement

Signal passes through but the fader curve stays flat at 0 dB.
1. Check that audio is reaching the plugin by watching the input meter.
2. Switch Target Range Mode off and select Sidechain, then route the reference track to the sidechain bus.
3. Raise the Riding Range value above 0 dB.
4. Confirm Automation Write is enabled if you expect visible curves on the host timeline.

### Excessive pumping on loud phrases

Vocal level jumps audibly when the singer hits high notes.
1. Increase Lookahead to 10 to 15 ms to smooth response ahead of transients.
2. Reduce Riding Range to 6 dB to cap aggressive moves.
3. Switch to Target Range mode for dialogue-style consistency.
4. Enable Stereo Link if both channels ride unevenly.

### License dialog reappears on every launch

Plugin prompts for activation each time the host starts.
1. Confirm the license cache folder `%APPDATA%\Waves\License\` is writable.
2. Re-run the license manager and complete activation while the host is closed.
3. Temporarily disable antivirus quarantine rules for the Waves folder.
4. Set `--log-level debug` and inspect the license entry in the plugin log.

## FAQ

### How does sidechain reference differ from target range mode?

Sidechain mode compares the vocal to a reference feed of the full mix and rides against that envelope. Target Range mode ignores the sidechain and rides the vocal to a fixed loudness window, which is better for dialogue and voiceover.

### Can Vocal Rider write automation back to my DAW timeline?

Yes. Enable Automation Write with `Ctrl+W` or the `--write-automation` flag, and the plugin records its gain moves as a curve you can edit, trim, or partially delete in the host.

### Why does latency increase when I raise lookahead?

Lookahead adds a buffer so gain moves can be applied ahead of transients, which smooths the ride but delays output. Lower lookahead for tracking sessions and raise it for mixing and offline renders.

## Notes

Waves Vocal Rider is a commercial plugin from Waves Audio. Windows, VST3, VST2, AAX, and Pro Tools are trademarks of their respective owners. This page is an independent reference for installation and configuration behavior.