# Singularity

A launcher for Minecraft: Java Edition, written in Rust.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.

## Status

Early days. The project is set up and the black hole shaders are written. There is no working window yet.

## Plan for phase 1

1. **Window and black hole:** borderless window, full scene, intro, sound, pausing in the background
2. **Interface:** Home, Cosmetics, Settings, Feedback, Notifications, sign-in
3. **Game engine:** downloads Minecraft, Java, Fabric and performance mods (1.16.3 to 26.4.1)
4. **Play:** launches the game, reads logs, spots crashes
5. **Installer:** setup file and automatic updates

## Folders

| Folder | What is in it |
|---|---|
| `crates/launcher` | The app: window and interface |
| `crates/scene` | The black hole: shaders, camera, events, intro |
| `assets` | Fonts and icons, with their licences |
| `design/prototype` | The web version the look is based on |
| `design/earlier-ideas` | Designs we moved on from |

## Building

Needs Rust 1.95 or newer, and the Visual Studio C++ build tools on Windows.

```
cargo run --release
```

`wgpu` has to stay on the version that `egui-wgpu` uses.
