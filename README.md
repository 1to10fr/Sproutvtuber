# SproutTuber

A cute, native PNGTuber app written in Rust (eframe/egui + wgpu, cpal for audio).
Load a transparent Idle PNG and a Talking PNG, pick your microphone, and the
avatar switches when you speak.

**Status: Milestone 0.2.** Expressions, custom expressions, hotkeys and the priority system are in. The floating OBS window (0.3) is not built yet.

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

## Expressions and hotkeys (0.2)
- Nine built-in expressions (Idle, Talking, Laughing, Angry, Shocked, Crying, Embarrassed, Dead Inside, Goofy) plus any custom ones per character. Only Idle is required.
- Priority: a temporary expression beats a locked one, which beats the microphone. Automatic Talking never replaces a manual expression.
- Hotkeys page: record a shortcut per expression, plus Back to automatic, Next character and Toggle microphone. Pressing an expression's shortcut again returns to automatic; "Hold" makes it revert after N seconds.
- Conflicting shortcuts are refused with a message naming the action that already uses it. Plain letter keys need Ctrl/Shift/Alt.
- Windows and Linux/X11: shortcuts are system-wide. Linux/Wayland: apps can't grab keys globally, so shortcuts only work while SproutTuber is focused (the Hotkeys page says so). If another program owns a shortcut, a "!" appears next to it; it still works while SproutTuber is focused.
- Existing 0.1 settings load unchanged.

## Known limitations
- No floating/OBS window yet (0.3), and no show/hide-avatar hotkey until then.
- Hotkeys use Ctrl/Shift/Alt only (no Windows/Super key).
- Image decoding happens on first use on the UI thread (large PNGs may cause a brief pause once).
- Nav icons are simple dots; a bundled icon font and app icon come in the polish milestone.
- The GUI and global hotkeys have been compiled and unit-tested, but not run on a real Windows or Linux desktop by the author of this code.
