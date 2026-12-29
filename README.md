# XXII ARGB Studio

Windows x64 lighting control for Razer, ASUS Aura, Corsair iCUE and compatible Genio lights.

**[Windows downloads and release notes](https://github.com/leopardface/xxii-argb/releases)**

Choose the Setup EXE or extract the complete Win64 ZIP. Select **Settings → Updates → Beta** to receive prereleases. Install the included Stream Deck plugin for local controls. Stream Deck uses loopback port 18766. Studio requires Microsoft Edge WebView2 to open the editor.

**Unsigned beta.** An earlier build triggered an unresolved Defender alert. This build has not been independently verified on Windows. Keep flagged files quarantined and leave Windows protection enabled.

## 0.10.0 beta 1

- Ten spatial effects, including bass shockwaves, falling trails and a user-defined circuit. In Effects, select **Neon Circuit · Path** and click components in the order the pulse should travel.
- The editor can unload on minimise. Rust schedules background lighting with native motion kernels and an embedded QuickJS runtime for layer logic and existing patterns. Reopening the editor resets its undo history and can restart animation phases.
- Static effects sleep between changes. Aura and Corsair send changed LED values where supported. Razer uses full frames. Drivers periodically refresh their outputs.
- Settings shows system CPU, GPU and memory usage, lighting FPS and controller call times. GPU telemetry depends on Windows performance counters. Automatic gaming mode uses RTSS or a matching foreground executable from a profile. It limits preview rendering without changing the selected LED refresh rate.

See [the user guide](README.txt) for setup. Hardware, Windows tray restoration and GPU telemetry require testing on an actual PC.

## Build

Use 64-bit Windows, Rust stable and Visual Studio C++ build tools. Run Build.cmd for the bundled editor. To rebuild from UI sources, install Node 22, run npm ci inside studio-ui and run npm run build and npm test. To change motion kernels, install the wasm32-unknown-unknown Rust target and run node wasm.cjs in studio-ui before the UI build. Keep both DLLs beside the executable. Use NSIS 3 to package installer.nsi.
