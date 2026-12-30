# XXII ARGB Studio

Windows x64 lighting control for Razer, ASUS Aura, Corsair iCUE and compatible Genio lights.

**[Windows downloads and release notes](https://github.com/leopardface/xxii-argb/releases)**

Choose the Setup EXE or extract the complete Win64 ZIP. Select **Settings → Updates → Beta** to receive prereleases. Install the included Stream Deck plugin for local controls. Stream Deck uses loopback port 18766. Studio requires Microsoft Edge WebView2 to open the editor.

**Unsigned beta.** An earlier build triggered an unresolved Defender alert. This build has not been independently verified on Windows. Keep flagged files quarantined and leave Windows protection enabled.

## 0.14.1 beta 1

Creative Studio > Ask for an effect creates editable lighting profiles from text. Offline mode uses built-in effects. Settings > Local AI > Download & set up installs Ollama and Qwen 2.5 3B on demand. Choosing Local AI in the creator starts a private session. Saving, switching to Offline or closing the creator ends that session. Installed files stay on disk for reuse. Preview a draft, refine it, then save or apply it. See CREATIVE.txt for examples, setup and limits.

Settings > Integrations lists nine optional adapters. Install only the ones you use. Available adapters include SteelSeries GameSense, Cooler Master legacy v28, WLED, Govee LAN and Philips Hue. Gigabyte, MSI, Logitech and Windows Dynamic Lighting remain optional. See SDK/Connections.txt for requirements, model limits and setup.

Devices > Identify all tests mapped outputs in sequence. Check conflicts lists potential conflicts, installed SDK files and USB revisions. Layout > LED lets you cap selected LEDs. Controller calibration can be reset. Profiles can restore the previous profile on game focus loss. Static background rendering sleeps until an input changes. Hardware keepalives and the Stream Deck listener remain active.

Settings > General > Recover restores the automatic previous-session backup with live output paused. Export a separate backup before upgrading. Adapter files are verified against the exact build. Update an outdated adapter individually in Integrations.

Settings now groups controls into six tabs. Set the highlight colour under General → Appearance. Advanced Effects and Creative Studio have their own sidebar pages.

See [CREATIVE.txt](CREATIVE.txt) for low disk settings, controller limits, calibration, optional local events, media layers and keyframes.

Twelve new effects include Matrix Digital Rain, Plasma Ball, Ocean Simulation, Portal, Chain Reaction, Lava Lamp, DNA Helix, Fireworks, Equaliser Tunnel, Cyberpunk City, Heartbeat Synchronisation and Gravity Well.

## Build

Use 64-bit Windows, Rust stable and Visual Studio C++ build tools. Run Build.cmd for the bundled editor. To rebuild from UI sources, install Node 22, run npm ci inside studio-ui and run npm run build and npm test. To change motion kernels, install the wasm32-unknown-unknown Rust target and run node wasm.cjs in studio-ui before the UI build. Keep both DLLs beside the executable. Use NSIS 3 to package installer.nsi.

Use Build.cmd to build the four adapters before the executable. Keep the files in adapter-stage paired with that build. Only matching adapter files pass verification.
