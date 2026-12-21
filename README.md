# Rustyvtuber

A cute, native PNGTuber app written in Rust (eframe/egui + wgpu, cpal for audio).
Load a transparent Idle PNG and a Talking PNG, pick your microphone, and the
avatar switches when you speak.

**Status: Milestone 0.5.** Expressions, hotkeys, the priority system, the floating OBS avatar window, smoother audio and profile tools are in. Nothing has been run on a real desktop by the author yet.

## Install (Windows)
Every push to `main` builds a Windows installer in GitHub Actions: open the repo's **Actions** tab, pick the latest "Build" run, and download the **Rustyvtuber-windows** artifact (needs a GitHub login). It contains `Rustyvtuber-Setup-<version>.exe` (installs for the current user, no admin needed) and a portable `.zip`. Pushing a tag like `v0.4.0` also attaches them to a GitHub Release. The installer is not code-signed, so Windows SmartScreen may warn ("More info" > "Run anyway").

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
`settings.json` and imported images are stored in your user data folder (shown in Settings). Set `RUSTYVTUBER_HOME` to move it.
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
- Windows and Linux/X11: shortcuts are system-wide. Linux/Wayland: apps can't grab keys globally, so shortcuts only work while Rustyvtuber is focused (the Hotkeys page says so). If another program owns a shortcut, a "!" appears next to it; it still works while Rustyvtuber is focused.
- Existing 0.1 settings load unchanged.

## Floating avatar window (0.3)
Open it from Studio (or the "Show/hide avatar window" hotkey). It shows only the avatar. Options live in Settings:
- Transparent background, or a solid Green/Magenta/Blue one for OBS Chroma Key.
- Borderless (drag anywhere to move, drag an edge to resize, right-click for a menu) or with a title bar.
- Always on top, click-through, and a size you can type in. Size and position are remembered.
- If the avatar has no image yet, the sprout mascot is shown so the window is never empty.

| | Windows | Linux X11 | Linux Wayland |
|---|---|---|---|
| Transparent window | yes | needs a compositor | compositor-dependent |
| Always on top | yes | depends on the window manager | not possible; use a compositor window rule |
| Click-through | yes | yes | most compositors |
| Remembered position | yes | yes | no (compositor decides) |

The Settings page shows these notes for the platform you're actually on.

**OBS:** add a Window Capture source and choose "Rustyvtuber Avatar". Whether transparency survives capture depends on your OBS version and OS and has **not** been verified. The Green background plus a Chroma Key filter is the reliable fallback.

## 0.4 additions
- Smooth cross-fade between expression images (set the length, or 0 for instant, in Settings > Appearance).
- "Auto-set threshold": stay quiet for 2 seconds and the threshold is placed just above your background noise.
- If the microphone is unplugged, the app keeps retrying every few seconds and reconnects by itself.
- Characters can be duplicated and reordered; "Reload images" re-reads image files you moved back.
- App icon, and an interface-size setting.

## 0.9.1

- **Hotkeys:** pressing Shift/Ctrl/Alt first no longer ends recording with "not supported"; it waits for the real key.
  Keys are read by physical position, so Shift+8 records as Shift+8 on any layout.
- **Blinking:** a blink is no longer skipped when frames are slower than the blink itself (low-end PCs), and the
  Blinking card has a **Test blink** button.

## 0.8.0 and 0.9.0

- **Pop:** a small scale bump the moment you start talking (slider, 0 = off).
- **Sleeping image:** add a `Sleeping` image and the avatar switches to it after a quiet spell (default 2 minutes),
  and wakes when you talk or change expression.
- **Talking flap:** add a second Talking frame and the avatar alternates between the two while you speak
  (default every 150 ms), for a simple mouth-flap look.
- All of these are per character, optional, and included in character export/import.

## 0.7.0

- **Custom avatar-window colour:** pick any colour (Settings -> Avatar window -> Custom), e.g. an exact chroma-key green.
- **Loud / shouting image:** add a "Loud" Talking image (Expressions page). When you get much louder than your
  threshold (default +15 dB, adjustable) it shows instead of Talking, then returns shortly after you calm down.

## 0.6.0

- **Fix:** the avatar window's Green / Magenta / Blue background now actually fills (plus a new Black option).
  Under the standard graphics mode the avatar window has no transparency, so use Green plus an OBS
  *Chroma Key* filter, or the "transparent avatar test" shortcut.
- **Blinking:** add "Idle, eyes closed" / "Talking, eyes closed" images (Expressions page) and the avatar blinks
  at random intervals. Interval and blink length are adjustable per character.
- **Export / import characters:** Characters page -> Export... saves one `.rustyvtuber` file (images included);
  Import... adds it as a new character without touching existing ones.

## Graphics modes (0.5.3)
Both renderers are built in. Pick one in Settings > Graphics (restart to apply), with `--renderer wgpu|wgpu-transparent|glow`, or with the `RUSTYVTUBER_RENDERER` variable. The Windows installer adds Start Menu shortcuts for each. Standard (wgpu, opaque main window) is the default because it is the one known to draw the main window correctly on the author's tester's PC; OpenGL makes the avatar window transparent there but corrupted the main window.

## 0.5.1 fixes (after first real-world testing)
- Lighter renderer: now uses OpenGL (glow) by default instead of wgpu, with no soft shadows or per-frame decoration, and a refresh cap (15/30/60 fps, default 30). `cargo run --release --features wgpu` brings wgpu back.
- Microphone: buffer underruns (common on slow PCs) no longer count as errors, so the "microphone stopped / reconnecting" loop is gone. Only real failures (unplugged, permission, stream lost) stop capture, and reconnecting backs off.
- Talking now ends faster: release default 250 ms and a tighter end-of-speech level.
- Floating window: on Linux the whole app requests a transparent-capable window (the GL pixel format is shared). On Windows only the avatar window is transparent; making the main window transparent corrupted it on a real Windows PC (0.5.1), so 0.5.2 reverted that.
- New black and orange look; your logo is the app, installer and window icon and is embedded in the .exe.

## 0.5 additions
- **Motion** (per character, in Studio > Character): voice-driven *Bounce* (louder = higher hop), idle *Breathing*, and *Mirror image*. All off by default.
- **While held** hotkeys: an expression is active only while you hold the keys (or keep the old Toggle behaviour). Needs key-release events, which work on Windows and X11.
- **Drag and drop**: click an expression card, then drop a PNG file anywhere on the window to set it.
- Hotkey presses are de-duplicated against key-repeat and the in-window listener.

## Known limitations
- Hotkeys use Ctrl/Shift/Alt only (no Windows/Super key).
- The avatar window is drawn by the main app loop; it keeps updating while the main window is minimized (eframe still runs the app then), but closing the main window closes everything.
- Image decoding happens on first use on the UI thread (large PNGs may cause a brief pause once).
- Nav icons are simple dots; a bundled icon font and app icon come in the polish milestone.
- Compiled and unit-tested only. The GUI, global hotkeys, transparency and OBS capture have not been run on a real Windows or Linux desktop by the author of this code.
