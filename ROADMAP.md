# XXII ARGB Studio 0.11.0 beta 1

Hardware and Windows testing remain open.

## Beta 13 changes

- Effects > Advanced effects groups Target selection, Use selection, All LEDs and the PC lighting port cards under Layers. It starts collapsed.
- Eight new ARGB showcase effects support editable colours, Audio meter backgrounds and Stream Deck numbers 49 through 56. Solar Flare uses the 3D layout.
- Profiles can add the new eight or all 15 showcase effects for profile cycling.

## Beta 12 changes

- Spin & Rain paints over the previous pass. Rainbow Reactor Charge is the 48th effect.
- Seven picker categories, editable palettes, up to 12 colour stops, custom highlights and gradient interpolation. Saved colours belong to the layer and effect.
- Fade to black clears idle glow on pulse, chase and charge patterns. Conflicting assignments clear the affected output.
- The Windows hardware check is outstanding. Tests simulate LED frames and UI changes.

## Beta 11 changes

- Six new lighting effects use component geometry and run on PC lighting layers or behind the Audio meter.
- Spin & Rain changes colour every lap and staggers the rain on RAM and keys.
- Optional showcase profiles are appended for Stream Deck cycling. Existing effect numbers are preserved.

## Beta 10 changes

- Firefly USB recognition, a 15-zone mouse mat in 2D and 3D, Chroma mapping and a Devices panel with restore and test controls.
- Stream Deck 2.3 adds Cycle Profile with automatic wrap and an active profile label.

## Beta 9 changes

- PC Backlight is the new name for Lighting Control. Existing light settings are preserved.
- Studio minimises and closes to the system tray by default. Settings has separate options. The tray offers Open, three power toggles and Exit. Approved updates request a graceful exit through the updater process pipe.
- Stream Deck 2.2 offers Toggle, On and Off for All Lights, PC Lights and PC Backlight. Existing action identifiers are preserved.

## Beta 8 changes

- Restored the XXII Lighting Control icon across the application, Studio, Classic, Windows installer, uninstaller and installed shortcuts.
- Stream Deck 2.1.1 uses the original Lighting Control plugin and category art while keeping action IDs and key symbols unchanged.

## Beta 7 changes

- Live 2D and 3D previews return to Effects with direct device and LED selection, a selection count, Solo, zoom, orbit and camera retention. Component transforms stay in Layout.
- Gaming mode keeps the Effects preview visible at the reduced lighting rate.
- The effects-smoke.cjs browser test checks animated frames, targeting, position preservation, camera state, editing and small window behaviour.

## Included from beta 6

- Lighting Control manages multiple Genio bulbs and strips, local discovery, credentials, timers, hotkeys, presets and colour effects. Credentials stay in a separate local file.
- Stream Deck v2.1 adds Toggle All Lights and a read-only Game FPS key.
- Layout is dedicated to device positioning. Effects shows the live canvas, layers, targets and effect centres.
- Settings contains Live output, which defaults to on for enabled PC integrations, and Gaming mode. Optional foreground game FPS uses RTSS v2. Studio reports lighting FPS separately.


## 3D layout and effect centre

- Move and Rotate use world-space handles. Rigid group transforms preserve spacing and relative orientation.
- The effect centre belongs to the active layer and can be placed using the canvas, numeric fields, case origin, or current selection. Old profiles retain their original waveform coordinates.
- The layout smoke test in studio-ui/spatial-smoke.cjs checks the six handles, undo, moving the centre without moving a fan, numeric editing and saved positions.

## Audio and device editing

- Shared WASAPI loopback follows the default multimedia output. A separate Rust worker computes a windowed FFT for bass and 16 treble bands.
- The global Audio meter layer supports gain, EQ bars, per-device routing, background effects and beat colours. It saves with the profile.
- The mapping dialog has automatic ranges, a fan count helper, individual LED tests and manual address checks. See README.txt for setup.

## Hub and GPU changes

- Devices can connect direct USB and Aura together. The Effects page now lists each mapped hub port and graphics card with separate Test and Effect actions.
- The hub selects volatile custom mode on the first mapped write. Each configured port sends its own final LED index. Changing Razer counts no longer resets the Aura connection.
- Aura now checks device type, retries graphics-card enumeration separately and handles colour-only LEDs. The card layout fits the reported zone count. One invalid mapping no longer pauses all vendors.
- The simulated desktop test in studio-ui/pc-smoke.cjs covers a 66 LED chain on port 4, three GPU zones, output isolation, reconnect, and power. No physical devices were tested.
- The earlier Windows Defender alert remains unresolved. This build is unsigned and needs independent Windows review. Leave flagged software quarantined.

## Included

| Area | Work in this build |
| --- | --- |
| Desktop | Rust Windows host, embedded local WebView2 editor, dark Galaxy Clips styling, eight pages, compact navigation, DPI-aware canvas, tray, startup options and classic fallback |
| Flat editor | Pan, fit, 10–400% zoom, click, box and multiple selection, linked device groups, freeze, duplicate, rotation, keyboard movement, undo and redo |
| Alignment | Centre and edge guides, adjustable grid, fan spacing, row, column, equal distribution and temporary snap override |
| 3D editor | Shared XYZ workspace, orbit, pan, zoom, glass toggle, front, side and top orientation, individual rotations, OBJ mesh import and live lighting textures |
| PC template | Corsair 4000D-style chassis, ROG Strix RTX 4070 Ti-style GPU, four DIMMs, pump, three front fans, two top fans, rear fan and configurable rear intake row |
| Per-LED control | Click, brush and marquee selection, saved LED groups, offsets, layer targets, wiring reversal, address swap, identify, solo, mute and restore |
| Effects | 56 modes, 30 legacy names with new rendering, gradients, fan spin, sparks, 3D sphere, audio mixer, key and mouse pulses, CPU and GPU heat, screen average and custom wave |
| Layers | Colour pairs, speed, brightness, opacity, normal, add, multiply and screen blending, ordering, copy, paste, direction, origin, scale and saved presets |
| Profiles | Named profiles, duplicate, rename, delete, import, export, executable switching, transitions, automatic local save and workspace backups |
| Razer | USB model matching, standard and extended SDK keyboard, screenshot-derived 32 edge and wrist segments, 60-cell raw calibration view, 13 mouse zones, six-port direct USB, controller-only option and separate peripheral output |
| ARGB | Port counts, automatic query, manual override, mapping by wiring order, optional 3 × 22 split, range checks, per-output validation on overlaps, duplicate frame suppression, 20 FPS USB ceiling and final-frame retention |
| Other vendors | Existing Aura and iCUE drivers routed through the same colour layers with automatic GPU zone matching and manual assignments |
| Stream Deck | 25 actions, indexed targets, active status, power, profiles, speed, brightness, effects, device, layer and group toggles |
| Distribution | Portable app, per-user installer, uninstaller, source, separate preview, stable and beta GitHub checks with checksum validation and a manual workflow with publishing disabled by default |

## Verified in the build environment

- Windows x64 release and Windows test executables cross-compiled. The test executable was compiled separately from the Linux test run.
- 37 Rust tests passed including a mock extended keyboard buffer, interface sizes, mock SDK output and USB frame checks.
- Eighteen lighting and routing tests passed including every effect, masking, addressing, fan snapping and the 66-LED chain.
- Headless Chromium exercised both editor views, compact sizing, grouped movement, undo and redo, LED group recall, profile creation, export and restore, the audio mixer, fan splitting and simulated keyboard, mouse, USB and power commands.
- Eleven mock WebSocket tests exercised registration, status, indexed profiles, all nine power commands and the Game FPS display. Elgato CLI packaged the plugin.
- Simulated Genio tests cover credentials, mixed power, timers, stale replies and local settings. The mock desktop UI tests cover device discovery responses, both power controls and Gaming mode.

## Still open

- Run the Windows installer, WebView2 host, tray, startup, in-app updater and uninstaller on real Windows 10/11 systems. Check multiple monitors and DPI changes. The executables are unsigned.
- Verify actual VID/PID recognition and each keyboard key, edge, wrist and Basilisk LED on the target PC. The screenshot describes visible segments. Their SDK addresses are estimates. The optional raw grid is for calibration. The input effect responds to general activity, without identifying a specific pressed key.
- Confirm physical cable order and actual LED counts. Test solid colour, animated updates, power cycling, suspend, reconnect and simultaneous SDK control. The flicker and peripheral-control symptoms are not confirmed resolved on hardware.
- Verify real Genio devices, the legacy import, changing router addresses, power feedback, optional hotkeys, timers and foreground RTSS game FPS.
- Verify Aura, iCUE, Stream Deck, audio, temperature and screen sampling on the target installation. Benchmark sustained CPU, memory and frame timing on that PC.
- The case and GPU are editable schematic models, without manufacturer CAD dimensions. Mesh import supports geometry only. Surface wrapping, arbitrary effect scripting and automatic discovery of a passive strip's physical shape are outside this beta.
- No GitHub upload, release, signing or remote workflow run was performed.

## Building the source

Run Build.cmd with current stable Rust x64 and Visual Studio C++ build tools installed. The source includes the embedded editor bundle, loader, Corsair DLL and packed plugin. Run makensis installer.nsi with NSIS 3 to create Setup after Build.cmd.

For editor changes, run Build.cmd ui to regenerate the embedded page and recompile. The default build uses the supplied page without npm. To run smoke.cjs install Playwright with Chromium, or set CHROME to a Chromium executable. Use Node 22 or newer for the build tools.

For plugin changes, run npm ci, npm run build and node --test test.cjs in streamdeck. Use the Elgato CLI to pack com.xxii.argb.sdPlugin into the project root. The bundled plugin targets Node 20 inside Stream Deck.
