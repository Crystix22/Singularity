# Singularity

A desktop launcher for Minecraft: Java Edition, written in Rust, with a black hole you fall into when you press Play.

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

![The Singularity window: a black hole with a glowing disk and the word Play in the middle](docs/screenshot.jpg)

## How it treats your game and your account

This is how sign-in and downloads will work. They are still being built.

- You sign in with your own Microsoft account, in your own browser. Singularity never sees your password.
- You need to own the game. There is no offline or "cracked" mode, and no way around the ownership check.
- Minecraft is downloaded from Mojang's own servers. Singularity does not share game files or modified copies of the game.
- Fabric and performance mods are downloaded separately, from where their authors publish them.

## Status

Milestone 1 works: a borderless window with the black hole, random events, the intro film, and sound. In the background the camera drifts off to empty stars and then everything pauses. Minimised, it pauses at once. **It cannot launch Minecraft yet.** Play is only a preview of the dive.

## Plan for phase 1

1. **Window and black hole (done):** borderless window, full scene, intro, sound, pausing in the background
2. **Interface:** Home, Settings, Feedback, Notifications, sign-in
3. **Game engine:** downloads Minecraft, Java, Fabric and performance mods (1.16.3 to 26.4.1)
4. **Play:** launches the game, reads logs, spots crashes
5. **Installer:** setup file and automatic updates

## Folders

| Folder | What is in it |
|---|---|
| `crates/launcher` | The app: window and interface |
| `crates/scene` | The black hole: shaders, camera, events, intro |
| `assets` | Fonts and icons, with their licences |

## Building

Needs Rust 1.95 or newer, and the Visual Studio C++ build tools on Windows.

```
cargo run --release
```

To save pictures of the scene without opening a window:

```
cargo run --release -p singularity-scene --example snapshot -- some-folder menu intro:5.7 star:15
```

`wgpu` has to stay on the version that `egui-wgpu` uses.

## Keys while testing

| Key | What it does |
|---|---|
| `1` to `5` | Star torn apart, rocks, meteors, supernova, jets |
| `I` / `S` | Full intro / short intro |
| `C` | Cinematic view |
| `P` | Next colours |
| `M` | Sound on or off |

## Licence

There is no open source licence yet, so all rights are reserved. You are welcome to read the code. The fonts and icons have their own licences in `assets/licences`.
