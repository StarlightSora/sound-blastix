# Sound Blastix

## Project Goals

A Sound Voltex-like open source rhythm game, simplified for better accessibility especially for PC players

One-way compatibility from K-Shoot Mania / Unnamed SDVX Clone chart files (`.ksh`) for easier adoption

Fully customizable UI skins, with a minimalistic default skin

Judgement system can be tuned as desired, with SDVX-like defaults (score data store offsets, so numerical scores can change depending on how the Judgement system is configured)

Free and open-source forever (GPL3 code)

## Project Non-Goals

Being a faithful recreation of SDVX

## How To Edit

You will need [`rustup`](https://rustup.rs/) and [Godot 4.7.2](https://godotengine.org/download/archive/4.7.2-stable/) (.NET build not required).

Go to the `rust` directory, then run `cargo build`.

Go back to the root directory, then to `godot`, and open `project.godot` with Godot 4.7.2.

Whenever Rust code gets updated, you should run `cargo build` in the `rust` directory again to update the dynamic library file linked to Godot.

## Building From Source

NOTE: The project is still too new to be reasonably playable as exported, but the procedure is provided anyway for reference.

You will need [`rustup`](https://rustup.rs/) and [Godot 4.7.2](https://godotengine.org/download/archive/4.7.2-stable/) (.NET build not required).

Go to the `rust` directory, then run `cargo build` (or `cargo build --release` if you intend to export as a release build; AKA with "Export With Debug" off).

Go back to the root directory, then to `godot`, and open `project.godot` with Godot 4.7.2.

Navigate to `Project` > `Export...` then select the export preset desired (this project is intended to target Windows and Linux for now).
Make sure you have the export template for the corresponding target.

Then press `Export Project...` and save. 

## Project Architecture

`godot`

- gameplay_main: Holds gameplay_core and gameplay_visual, relays signals from core to visual as needed
  - gameplay_core: Core gameplay logic, hitreg and chart data handling; shouldn't be overridden
  - gameplay_visual: Can be overridden with inhereted scenes (the built-in gameplay_visual_default does this); rendering of charts and user input feedback etc
- song_select_main: TBD
  - song_select_core: TBD
  - song_select_visual: TBD

`rust`

- file_io: (De)Serialize chart files
- hit_data: Note hit information
- chart_helpers: Helper functions for chart handling, mainly to translate between beats and seconds
- game_path: Helper to resolve game executable path and fetching charts
- ksh_kson_translation: One-way translation layer from `.ksh`/`.kson` charts

`songs`

- `*.sbc` files (chart files): Chart data, respecting the TOML 1.0 specifications
- `*.ogg`, `*.mp3`, `*.wav` files (audio files): Songs associated with a chart
- Directories can recurse as much as desired
- Audio files are recommended to be under the same directory as the associated chart file, although not strictly necessary

## Roadmap

NOTE: The scope is not fully defined at the moment, so this list will likely grow as the project gets developed further.

Charts

- [x] Chart data serializing/deserializing
  - [x] Use relative path from chart config to reach for jacket and audio files
- [x] Support to translate KSH/KSON chart specification into this game's specification \[PARTIAL\]
  - [x] BT-A, B, C, D
  - [x] FX-L, R
  - [ ] Lasers
  - [x] SV and variable BPM \[UNTESTED\]
  - [ ] Special effects
    - [ ] Camera
    - [ ] Audio
    - [ ] BG
- [ ] Chart specification documentations

Gameplay

- [x] Prepare assets for chart rendering
  - [ ] Gameplay skin should be customizable with being able to accept user-provided skins
- [x] Render chart in real-time \[CORE FUNCTIONALITY DONE\]
  - [x] Tap notes support
  - [x] Long notes support
  - [x] Slam notes support
  - [ ] Render chart with SV support \[BACKEND READY, FRONTEND NOT READY\]
  - [ ] Render chart with playback speed support
- [x] Accept user input \[CORE FUNCTIONALITY DONE\]
  - [x] Tap notes
  - [x] Long notes
  - [x] Slam notes
  - [ ] Misc (scroll speed change requests etc)

Song Selection / Menu
- TBD

Configuration

- [ ] TOML file for user config
  - [ ] Keybinds
  - [ ] Scroll speed
  - [ ] Judgement timings
  - [ ] Song offset (global, per-song)

Database (likely SQLite)

- [ ] Store player data (song plays, with each play session having note offsets of every individual note)
  - More concrete details TBD

Editor

- [ ] GUI chart editor
  - [ ] Mirrors default gameplay_visual, with scoring mechanisms removed but with rewinding/unwinding support and ability to add and remove notes
  - More concrete details TBD
  
