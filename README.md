# SproutTuber

A cute, native PNGTuber app written in Rust (eframe/egui + wgpu, cpal for audio).
Load a transparent Idle PNG and a Talking PNG, pick your microphone, and the
avatar switches when you speak.

**Status: Milestone 0.1.** Hotkeys (0.2) and the floating OBS window (0.3) are not built yet.

## Build and run

Install Rust (1.88+) from https://rustup.rs, then:

```
cargo run --release
```

### Windows 10/11
Install the "Desktop development with C++" build tools (Visual Studio Build Tools). Nothing else is needed.
If the mic won't start: Settings > Privacy & security > Microphone > allow desktop apps.

### Linux (Debian/Ubuntu)
```
sudo apt install build-essential pkg-config libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev libvulkan1 mesa-vulkan-drivers
```
`libasound2-dev` is required by cpal even on PipeWire/PulseAudio systems (they expose ALSA).
A Vulkan or OpenGL-capable GPU driver is needed by wgpu. The package list was verified only for `libasound2-dev`/`pkg-config`; if the build asks for another `-dev` package, install it and tell me.

## Where data lives
`settings.json` and imported images are stored in your user data folder (shown in Settings). Set `SPROUTTUBER_HOME` to move it.
Imported images are copied, never overwritten or deleted.

## Test
```
cargo test
```
Covers RMS, attack/release/hysteresis, expression priority and settings recovery.

## Known limitations (0.1)
- Only Idle and Talking expressions; no hotkeys; no floating window yet.
- Image decoding happens on first use on the UI thread (large PNGs may cause a brief pause once).
- Nav icons are simple dots; a bundled icon font and app icon come in the polish milestone.
- Windows/Linux GUI behavior has not been tested by the author of this code beyond compiling and unit tests.
