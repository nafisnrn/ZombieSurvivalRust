# Zombie Survival — Rust / Bevy for Android

**Current milestone: playable exploration foundation. This is not yet the complete open-world game described in the long-term design brief.**

## Architecture

- **Language:** Rust 2021
- **Engine:** Bevy 0.16.1 (pinned for reproducible builds)
- **Renderer:** Bevy render stack using wgpu
- **Android runtime:** NativeActivity through Bevy's android-native-activity feature
- **Packaging:** cargo-apk 0.10.0
- **Android target:** aarch64-linux-android (64-bit ARM)
- **Application ID:** com.nafis.zombiesurvival
- **Minimum SDK:** Android API 26
- **Target SDK:** Android API 36

The current Android packaging tool is the legacy cargo-apk route. It is a compact way to produce a sideloadable APK for this NativeActivity build, but it is not the preferred long-term Play Store pipeline. A later Android distribution milestone should migrate to Bevy's GameActivity integration and a Gradle / cargo-ndk packaging project.

## Current playable systems

- A Rust cdylib entry point generated with Bevy's bevy_main macro.
- Deterministic, seed-based greybox forest layout with shared tree and rock meshes.
- Third-person follow camera.
- Desktop WASD / arrow-key movement.
- Android left-screen touch-drag movement.
- Sprinting and stamina use.
- Basic health, hunger, thirst, stamina and exposure simulation.
- A small group of proximity-aware infected that approach the player.
- A continuous day / night lighting cycle.
- A compact survival HUD.

The environment currently uses Bevy primitive meshes for greybox development. Final character models, licensed 3D art, detailed animation, custom audio and polished environment assets have not been added. The current world is a single fixed-size test area, not chunk-streamed open world.

## Build architecture and commands

The release workflow installs the stable Rust toolchain, Android SDK platform 36, Android NDK 27.2.12479018 and cargo-apk 0.10.0. It builds only the optimized Android release profile for 64-bit ARM, verifies the APK signature, and uploads the APK as a GitHub Actions artifact.

To build locally after configuring the Android SDK / NDK and release signing environment:

    cargo apk build --release --target aarch64-linux-android

The release build requires a persistent signing keystore. See docs/RELEASE_SIGNING.md. The signing key must never be committed to this repository.

## Controls

- Android: drag anywhere on the left half of the screen to move.
- Desktop: WASD or arrow keys.
- Desktop sprint: hold Shift.

## Development roadmap

| System | Status |
|---|---|
| Rust / Bevy Android application foundation | Implemented in this milestone |
| Deterministic greybox environment | Implemented in this milestone |
| Touch and keyboard movement | Implemented in this milestone |
| Basic survival meters and HUD | Implemented in this milestone |
| Basic proximity-aware infected | Implemented in this milestone |
| Day / night lighting | Implemented in this milestone |
| Chunk streaming and persistent world edits | Planned |
| Biomes, cities, caves, interiors and points of interest | Planned |
| Interactive gathering, inventory and crafting | Planned |
| Shelter construction and farming | Planned |
| Wildlife and vehicles | Planned |
| Story, quests and local save slots | Planned |
| Final character art, animation, sound and visual polish | Planned |
| Device profiling and real-device compatibility testing | Not yet verified |

## Scope

This milestone focuses on exploration, survival meters and evasion. Realistic weapon handling and weapon-use simulation are not part of this implementation. No feature is marked complete until it exists in code and is validated.

## Minimum hardware target

The initial target is a 64-bit ARM Android device with Vulkan-capable graphics and at least 4 GB RAM. This is a development target only; actual device compatibility and frame rate have not yet been measured. No 30 / 60 FPS guarantee is made before profiling on physical devices.

## Release checklist

- [ ] Add persistent Android release signing secrets to the GitHub repository.
- [ ] GitHub Actions builds the optimized Android release APK.
- [ ] GitHub Actions verifies the APK signature and uploads the artifact.
- [ ] Install and launch on physical Android devices.
- [ ] Test touch controls, orientation, performance and lifecycle behavior.
- [ ] Profile memory and frame pacing before calling the build production-ready.
