<img src="assets/icon/256.png" width="112" alt="The Singularity icon: a black hole with an orange and blue-white disk">

# Singularity

A desktop launcher for Minecraft: Java Edition, written in Rust, with a black hole you fall into when you press Play.

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

![The Singularity window: a black hole with a glowing disk and the word Play in the middle](docs/screenshot.jpg)

## Download

[Get the newest `Singularity.exe`](https://github.com/Crystix22/Singularity/releases/latest). Every change to `main` that passes its tests is published there. It needs 64-bit Windows 10 or 11, and there is nothing to install.

The file is not signed yet, so Windows may show a "Windows protected your PC" message the first time.

## How it treats your game and your account

- Minecraft and Java are downloaded from Mojang's own servers. Singularity does not share game files or modified copies of the game.
- Fabric and performance mods are downloaded separately, from where their authors publish them. Mods come from Modrinth.
- Singularity's own mod is inside the launcher. It only changes what you see on your own screen and how your keys work. Vanilla profiles don't get it.
- Every download is checked against the hash its publisher gives, and repaired if it does not match.
- You need to own the game. There is no offline or "cracked" mode, and no way around the ownership check.

Sign-in is still being built. You will sign in with your own Microsoft account, in your own browser, and Singularity will never see your password.

## Status

**It cannot launch Minecraft yet.** Play downloads everything the game needs, but starting it has to wait for Microsoft to approve Singularity's sign-in.

What works:

- The black hole, with random events, an intro film and sound. In the background the camera drifts off to empty stars and then everything pauses. Minimised, it pauses at once.
- Home, with profiles that each keep their own version, setup, worlds, settings and extra mods.
- Play, which downloads Minecraft, the right Java, Fabric and mods that suit that version. How far you have fallen is how far the download is. Cancelled downloads carry on where they stopped.
- The in-game mod for 26.4.1, in Performance and Shaders profiles. Right Shift opens its menu.
- Settings can check every file and repair damaged ones, or keep the game in another folder.
- Feedback, with a roadmap and a voting board. Logs have sign-in tokens, email addresses, IP addresses and your Windows user name removed.
- Notifications.

There is no server yet, so accounts, reports and votes stay on your PC. Passwords are not saved or checked, so do not use a real one.

## The in-game mod

Every part can be switched on or off, and everything on the screen can be moved and resized.

- **On the screen:** FPS, coordinates, keystrokes, CPS, armour, potion effects, ping, direction, speed, combo, reach, clock, play time, day, server address and memory
- **Gameplay:** zoom, toggle sprint and sneak, FPS boost
- **Visual:** crosshair, block outline, fullbright, time changer, scoreboard size
- **Menus:** the black hole behind every menu, our own title screen, buttons and lettering, and new video settings

The video settings have Minecraft's options, Sodium's options and our FPS boost in one menu, with a search, and say what each one does and how much FPS it costs. The original menus are one click away. The black hole is drawn live, at a quality your graphics card can keep up with. While you play it is not drawn and its memory is free for the game.

The FPS boost works on top of Sodium and the other performance mods. When your FPS drops below the number you choose, it leaves out particles and whatever is only a few pixels tall. Other players always stay visible.

Some servers have rules about mods. Check them before you use fullbright.

## Plan for phase 1

1. **Window and black hole (done):** borderless window, full scene, intro, sound, pausing in the background
2. **Interface (done):** Home, Settings, Feedback, Notifications, sign-in
3. **Game engine (done):** downloads Minecraft, Java, Fabric and performance mods (1.16.3 to 26.4.1)
4. **In-game mod:** works on 26.4.1, older versions are next
5. **Play:** Microsoft sign-in, launches the game, reads logs, spots crashes
6. **Installer:** setup file and automatic updates

## Folders

| Folder | What is in it |
|---|---|
| `crates/launcher` | The app: window and interface |
| `crates/engine` | The game engine: downloads, checks and repairs, and the command that starts Minecraft |
| `crates/scene` | The black hole: shaders, camera, events, intro |
| `client/core` | The in-game mod: its menu, HUD and settings. Never touches Minecraft, so every version can share it |
| `client/fabric-26` | Connects that to Minecraft 26 |
| `assets` | The app icon, and the fonts and interface icons with their licences |

## Building

Needs Rust 1.95 or newer, and the Visual Studio C++ build tools on Windows.

The in-game mod is built first, because it goes inside the launcher. That needs Java 25. Without this step the launcher still builds, only without the mod.

```
cd client
./gradlew build
cd ..
cargo run --release
```

To save pictures of the scene without opening a window:

```
cargo run --release -p singularity-scene --example snapshot -- some-folder menu intro:5.7 star:15
```

To draw the app icon again after changing `crates/scene/examples/icon.rs`:

```
cargo run --release -p singularity-scene --example icon -- assets/icon
```

`wgpu` has to stay on the version that `egui-wgpu` uses.

## Checking the interface

`cargo test` clicks through every page without opening a window. To save a picture of each page as well, set `SHOTS` to a folder and run:

```
cargo test -p singularity-launcher photos -- --ignored
```

No normal test uses the internet. To press Play and really download the game (about 730 MB), set `GAME` to an empty folder and run:

```
cargo test -p singularity-launcher real_download -- --ignored --nocapture
```

To check the in-game mod in the real game, which opens a Minecraft window for about two minutes:

```
cd client
./gradlew runClientGameTest
```

Pictures end up in `client/fabric-26/build/run/clientGameTest/screenshots`. With `MENUS=1` or `VIDEO=1` it only looks at the menus or the video settings, with `SPEED=1` it measures the FPS boost instead, and `WITH_MODS` adds other mods (a list of jars with `;` between them).

## Keys while testing

These work on the Home page.

| Key | What it does |
|---|---|
| `1` to `5` | Star torn apart, rocks, meteors, supernova, jets |
| `I` / `S` | Full intro / short intro |
| `C` | Cinematic view |
| `P` | Next colours |
| `M` | Sound on or off |
| `Esc` | Back to Home, from any page. Cancels a download. |

## Licence

There is no open source licence yet, so all rights are reserved. You are welcome to read the code. The fonts and icons have their own licences in `assets/licences`.
