# Zombie Survival: Phase 1

**Status: not compiled or tested yet. No APK exists.**

## Stack
- Rust (stable) and Bevy 0.16.1, rendering through wgpu
- cargo-apk 0.10.0 with NativeActivity. It is deprecated but simple; move to GameActivity and Gradle before a real release.
- GitHub Actions builds a debug APK for 64-bit ARM

## Minimum phone (target, untested)
Android 8.0+, 64-bit ARM, Vulkan graphics, 3 GB RAM

## In this milestone
Menu, fixed-seed flat world with trees and rocks, floating joystick, drag to look, first/third-person switch, fog.

**Done when:** the APK installs, opens in landscape, and you can walk around in both views.

## Not built yet
Collision, character models and animation, terrain streaming, saves, survival, combat, zombies, audio, app icon, release signing.

## Planned code layout
One plugin per folder as features arrive: `world/`, `player/`, `survival/`, `inventory/`, `zombies/`, `ui/`, `save/`.
