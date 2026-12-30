# XXII ARGB Studio

Windows x64 lighting control for Razer, ASUS Aura, Corsair iCUE and compatible Genio lights.

**[Windows downloads and release notes](https://github.com/leopardface/xxii-argb/releases)**

Choose the Setup EXE or extract the complete Win64 ZIP. Select **Settings → Updates → Beta** to receive prereleases. Install the included Stream Deck plugin for local controls. Stream Deck uses loopback port 18766. Studio requires Microsoft Edge WebView2 to open the editor.

**Unsigned beta.** An earlier build triggered an unresolved Defender alert. This build has not been independently verified on Windows. Keep flagged files quarantined and leave Windows protection enabled.

## 0.11.0 beta 2

Settings now groups controls into five tabs. Set the highlight colour under General → Appearance. Advanced Effects and Creative Studio have their own sidebar pages.

See [CREATIVE.txt](CREATIVE.txt) for low disk settings, controller limits, calibration, optional local events, media layers and keyframes.

Twelve new effects include Matrix Digital Rain, Plasma Ball, Ocean Simulation, Portal, Chain Reaction, Lava Lamp, DNA Helix, Fireworks, Equaliser Tunnel, Cyberpunk City, Heartbeat Synchronisation and Gravity Well.

## Build

Use 64-bit Windows, Rust stable and Visual Studio C++ build tools. Run Build.cmd for the bundled editor. To rebuild from UI sources, install Node 22, run npm ci inside studio-ui and run npm run build and npm test. To change motion kernels, install the wasm32-unknown-unknown Rust target and run node wasm.cjs in studio-ui before the UI build. Keep both DLLs beside the executable. Use NSIS 3 to package installer.nsi.
