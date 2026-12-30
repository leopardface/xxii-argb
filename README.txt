XXII ARGB Studio   |   0.14.1 beta 1   |   Windows 10/11 x64

SECURITY NOTICE
Defender flagged an earlier beta executable on a test PC. That alert is unresolved.
This build is unsigned and has not been verified by
Microsoft. Keep any flagged items quarantined. Do not bypass warnings or
add exclusions. Wait for review of the alert before running a build.

START HERE

Creative Studio > Ask for an effect creates editable lighting profiles from text. Offline mode uses built-in effects. Settings > Local AI > Download & set up installs Ollama and Qwen 2.5 3B on demand. Choosing Local AI in the creator starts a private session. Saving, switching to Offline or closing the creator ends that session. Installed files stay on disk for reuse. Preview a draft, refine it, then save or apply it. See CREATIVE.txt for examples, setup and limits.
Settings > Integrations lists nine optional adapters. Install only the ones you use. Available adapters include SteelSeries GameSense, Cooler Master legacy v28, WLED, Govee LAN and Philips Hue. Gigabyte, MSI, Logitech and Windows Dynamic Lighting remain optional. See SDK/Connections.txt for requirements, model limits and setup.

Devices > Identify all tests mapped outputs in sequence. Check conflicts lists potential conflicts, installed SDK files and USB revisions. Layout > LED lets you cap selected LEDs. Controller calibration can be reset. Profiles can restore the previous profile on game focus loss. Static background rendering sleeps until an input changes. Hardware keepalives and the Stream Deck listener remain active.

Settings > General > Recover restores the automatic previous-session backup with live output paused. Export a separate backup before upgrading. Adapter files are verified against the exact build. Update an outdated adapter individually in Integrations.
See CREATIVE.txt for low disk settings, calibration, media and local events.
Install with Setup or extract the entire portable ZIP to a new folder. Run
XXII-ARGB.exe. Keep both DLLs beside it. Use a normal Windows account. The
editor uses the Microsoft Edge WebView2 Runtime. If it is missing, install
the Evergreen x64 Runtime from https://developer.microsoft.com/microsoft-edge/webview2/
Close older Studio and Lighting Control instances before starting Studio.
The beta is unsigned. Running it does not require Rust, Node or admin rights.

PC Live output now defaults to on. Only integrations you have enabled in
Devices will connect. Review Settings > Live output to pause or release
control. With direct USB, unused port positions can turn black. Turning
PC lights off sends black and retains your assignments. Restoring an exported
project pauses PC output until you re-enable it. Genio power is independent.
Preview.cmd opens an isolated project without driver workers or sensors.
Classic.cmd starts the older editor with its original settings and driver
behaviour. It can take control immediately. Close Studio before using it.

CHANGES FROM BETA 13

Choose Settings > General > Appearance to set the interface highlight colour.
Use Reset to restore the default red. This does not recolour physical LEDs.
Advanced Effects and Creative Studio have separate buttons in the left sidebar.
Use Advanced Effects for LED targets and PC lighting ports. Creative Studio
holds the effect library, folders, timeline, nodes and media. Switch between
these pages and Effects to work on the same selected layer.

The first eight entries in ARGB showcase are new. Try Solar Flare with
the pump placed in your 3D layout, or Liquid Neon on a set of fans.
Studio groups 78 effects into nine categories. Existing Stream Deck
numbers are unchanged. Use Studio > Stream Deck for the exact number of an effect.

BETA 12 FEATURES

Spin & Rain leaves colour on the LEDs until the following pass reaches
them. Keep Per lap selected to paint one colour per revolution. Choose
Gradient or Smooth to paint a shifting blend. Rainbow Reactor Charge
fills each ring with the spectrum, pulses back and returns to black.

COLOUR EDITOR
1. Select a layer in Effects. Pick an effect, then try a palette under
   Effect colours. Choose One colour for a uniform tint.
2. Click a dot and use the colour picker or type a hex value such as
   #00FFAA. Drag the dot along the bar or type a percentage to move it.
3. Click the bar or + Stop to insert up to 12 colours. Remove deletes
   the selected dot. Reverse inside the box reverses the colour order.
4. Choose Gradient for a linear blend, Smooth for eased transitions or
   Steps for bands. Spin & Rain uses Per lap instead of Steps.
   Some effects offer a separate highlight colour. Reset restores the
   original look for that effect. Screen sync uses live screen colours
   until you edit its palette, then it follows screen brightness.
5. Colour changes are saved per effect on each layer. Use Save preset
   to reuse your work. Audio meter has a separate background and bass
   hit controls. Choose Rainbow burst for editable hit gradients.

FADE TO BLACK
Fade to black is on by default for pulse, chase and charge effects.
It removes the previous dim glow during dark phases. Turn it off on
a layer if you prefer a glow. Spin & Rain deliberately keeps the old
colour until it is overwritten. Continuous colour effects stay lit.
Black is transparent by default. To blank lower layers, turn off Transparent black
on the top layer and use Normal blending at 100% opacity.
Set Audio meter background brightness to zero for silence to go dark.
A mapped output with conflicting addresses now receives black until
its mapping is fixed. The other outputs keep running.

SHOWCASE EFFECTS

Open Effects, select a layer, then choose an effect from ARGB showcase
at the top of the Effect menu. Advanced Effects > All LEDs targets the
entire setup.
The numbers below are Stream Deck Select effect targets.

42  Spin & Rain       Spin each fan and pump locally. Change colour each
                      lap. Drop trails down RAM and keyboard columns.
43  Twin Collision    Send two comets towards each other on every ring.
44  Prism Blades      Rotate three bands in alternating directions.
45  Reactor Charge    Fill each device, then release the stored light.
46  Aurora Silk       Fold bands of colour around rings and across keys.
47  Pulse Relay       Pass a pulse from fan to fan, through the pump,
                      then through the other devices in component order.
48  Rainbow Reactor Charge   Fill, release and fade through the spectrum.
49  Solar Flare       Send waves out from the first pump or case centre.
50  Liquid Neon       Fill each fan with a rippling pool of colour.
51  Meteor Shower     Drop streaks down fan rings, RAM and keys.
52  Double Helix      Weave two strands with bright points at crossings.
53  Pixel Stack       Stack blocks of light, then drain them away.
54  Laser Grid        Sweep crossing beams over fans and keys.
55  Fireflies         Let individual lights glow and fade independently.
56  Kaleidoscope      Fold mirrored colours into petals around each fan.

If several fans share a strip, use Layout > Configure device / split LEDs
and create one Fan per physical ring. Three 22 LED fans on one 66 LED
output start at 1, 23 and 45. Choose Pump for the cooler and RAM for
each memory stick. Correct reversed wiring on the component in Layout.

Most patterns use local LED order. Solar Flare uses the XYZ layout to
time the wave. Try Stagger the rings, Reverse,
Trail length and the Palette menu in Spin & Rain. Select My two colours
to alternate between two choices. All 15 showcase effects are available
under Audio meter > Background effect.

Profiles > Add new 8 adds the latest eight showcase profiles. Add all 15
includes the earlier seven. Both skip existing names and keep your active
profile selected. Click Apply next to a profile to start there.
Your existing Cycle Profile key includes the new profiles. Plugin 2.3.0
is unchanged. These additions are for Studio, not Classic.

BETA 10 FEATURES

Studio adds a mouse mat under the mouse in Layout and Effects. Upgrading
a project appends it once, keeping the previous device numbers. Use
Devices > Mouse mat to show or restore it, and Enable Chroma if needed.
This enables Chroma peripherals alongside a six-port Razer hub.
Keep the peripherals box checked when reconnecting both hub and GPU.

USB recognition covers the Firefly, Firefly V2 and Firefly V2 Pro.
The Chroma mousepad group exposes 15 logical zones. A mapped group can
exist without a physical mat. Check the USB status separately and use
Test to send a two-second white pulse. The preview is schematic. If your
edge order differs, use Layout to reverse or remap the addresses.

Install the bundled Stream Deck plugin update and drag XXII ARGB >
Cycle Profile to a key. Each press advances one Studio profile, including
custom profiles, and wraps to the first. The key shows the active number
and a shortened name. Power is unchanged. Studio can stay in the tray.

BETA 9 FEATURES

Minimise and X both send the main Studio window to the system tray by
default. Left-click the neon XXII icon to reopen. Right-click for Open,
the three power toggles and Exit. Studio must stay running to receive keys.
Settings > Windows lets you change Minimise to tray and Close to tray
independently. Start minimised also uses the tray when enabled. If the
tray icon cannot be created, normal window controls remain available.
Offline Preview and Classic keep their previous behaviour.

The Lighting Control tab is now called PC Backlight. Your earlier Genio
settings and local credentials stay in place. The new Stream Deck plugin
adds separate power actions for all lights, PC Lights and PC Backlight.

ICON UPDATE

The original XXII Lighting Control icon now appears on the application,
windows, taskbar, tray, Studio and Classic sidebars, installer, uninstaller
and installed shortcuts. The Stream Deck plugin and category have the
matching logo. Install the bundled plugin update to refresh its artwork.
Existing Stream Deck actions and their individual symbols are unchanged.

EFFECTS PREVIEW

Effects shows live LEDs in 2D and 3D alongside the effect controls. Select
Device to pick components, or LED to paint individual lights or drag a box.
Ctrl-click adds to the selection. Open Advanced Effects > Use selection
to apply the layer to those LEDs. + Layer creates a layer. All LEDs clears
the layer mask. Solo temporarily isolates the selection on live outputs too.
Use the mouse wheel to zoom, middle drag to pan and right drag to orbit in
3D. Press F to fit. Use Layout to move or rotate components. Press C in
Effects to set the effect centre, then Done or Esc to return to the controls.

ALSO INCLUDED FROM BETA 6

PC BACKLIGHT
Open PC Backlight (bulb icon) for Genio Wi-Fi lights. Studio imports
compatible saved Lighting Control or GalaxyLights settings on first use.
The original files remain untouched. Test checks the selected light and
refreshes its power state if the device reports it. The app does not
continuously poll your network. Add light creates another independent entry.

Use Set up light or Edit connection to enter name, device ID, current local
IP, 16-byte local key and Tuya protocol version. Leave the key blank to keep
the existing key for the same ID. Alternatively, Import devices.json reads
%USERPROFILE%\devices.json. Enter the ID first if the file lists multiple
lights. Find IP scans the network for that ID. Save & test retains the IP.
Studio stores these details as plain JSON in
%LOCALAPPDATA%\XXII-ARGB\lighting-control.json. Keep both files private.
Project backups and Stream Deck status exclude these credentials.

Each light has colour, intensity, presets, effects and a sleep timer.
Keep Studio running and the PC awake for timers and animated effects.
Genio uses the local Tuya colour-light protocol with power on DPS 20,
mode on 21 and colour on 24. Strip patterns send one sampled colour to the
entire strip. Native scene values are model-specific. Use only known values.
Shortcuts & legacy controls applies to the selected light. Old key bindings
and the optional localhost bridge on port 18765 are off by default.
The new Toggle All Lights key works without the bridge.

STREAM DECK
Install com.xxii.argb.streamDeckPlugin v2.3.1 and find XXII ARGB in
Stream Deck. Use a Toggle action for one-button control. Choose On or Off
for a fixed command, including in multi-actions.

All Lights       Toggle All Lights       All Lights On       All Lights Off
PC Lights        Toggle PC Lights        PC Lights On        PC Lights Off
PC Backlight     Toggle PC Backlight     PC Backlight On     PC Backlight Off

PC Lights controls mapped PC components. PC Backlight switches every
configured Genio light without changing PC lights. All Lights covers both.
The original PC power actions keep their IDs under clearer names.
The Stream Deck page in Studio lets you test the same nine actions.
Status follows the last known state in Studio. A mixed group turns off on
the first toggle. Test refreshes supported Genio devices after an external
power change. SETUP means no backlight is configured. UPDATE indicates the
desktop build needs updating. Muted components and disabled vendors stay
disabled. Exit stops Stream Deck control.

GAMING MODE
Gaming mode caps the preview at 15 FPS. Automatic gaming mode detects RTSS
or a foreground executable linked to a profile. LED refresh stays independent.
Minimising can unload the editor. Reopening resets the undo history.
Show FPS is independently switchable. Lighting FPS counts frames computed by
Studio and can drop to zero when idle. Optional game FPS comes from a running
RivaTuner Statistics Server monitoring the foreground app. Studio reads the
RTSS v2 shared counters without installing hooks. It keeps the last reading
for ten seconds. The optional Game FPS Stream Deck key also shows this value.
No in-game overlay is installed. Game performance varies by system.

LAYOUT AND EFFECTS
Both pages share the same lighting preview. Select devices or saved LED
groups in Advanced Effects > Target selection, or carry over
a selection from Layout.
Use Devices for port mapping.

Open Layout, choose 3D and click a component. Select Move (W) to drag
arrows or Rotate (E) to drag rings. Red is X, green is Y and blue is Z.
Hold Shift while dragging to snap to 5 units or 15 degrees. Right-drag to
orbit if an axis points straight at the camera. The Transform panel also
accepts exact position and angle values. Positive layout Y points down.
Ctrl-click to select multiple components. The handles rotate them together
around their midpoint. A locked component prevents moving the selection.

Select a layer in Effects and click Set effect centre (C). In 2D, click or drag
to set X and Y without changing depth. In 3D, click a device or use the
arrows to move the gold target. Enter exact X, Y and Z values in the panel.
Case puts the target at 0,0,0. Selection uses selected devices or LEDs.
The point stays fixed when devices move. Choose Done or press Esc to finish.
Reset returns to the original 50% wave origin. Each layer saves independently.

Try Galaxy Wave with Spread out from centre enabled. Directional waves
become concentric and follow the distance to your target. Vortex and
3D sphere use the centre directly. With Audio meter, choose a spatial
background such as Rainbow wave. Solid colours, colour cycling and
frequency routing do not depend on the centre.

AUDIO METER
1. In the main app, open Effects and click Audio meter · All LEDs.
   This adds a new layer on top or brings your existing global audio layer
   to the top. Toggle the eye to hear playback without the reactive lights.
2. Play audio on your default Windows output. The spectrum shows a red bass
   bar (30–180 Hz) and 16 treble bars (2–16 kHz). Midrange is excluded.
   RAM sticks and the keyboard show treble. Other devices pulse with bass.
   Device response overrides apply across all profiles for that device.
3. Master, bass and treble gain go from 0 to 400%. If the bars stay full,
   reduce gain. If the bars hardly move, raise it. Use smoothing for decay.
4. Choose Rainbow wave, Colour cycle or another background, then set its
   brightness in quiet passages. Choose None for a solid audio-only effect.
   Bass hit colour cycles pink, cyan and violet by default. Select Off for
   no flashes. Flash settings controls sensitivity, intensity and fade.
5. Enable your controllers in Devices to control physical LEDs.
   To control a Chroma keyboard with the Razer hub, turn off Controller only.
   Multi-colour EQ bars need individual LED control. Set the type of each
   memory stick to RAM. The mixer is unavailable in Classic and Preview.
6. The main app uses Windows WASAPI playback loopback while powered on with
   an enabled Audio meter layer. It analyses samples locally in memory. It
   never opens a microphone or saves audio. Switch off all Audio meter layers
   to stop capture. Changes to the default output are checked every 2 seconds.

RAZER ARGB HUB AND ROG RTX 4070 TI
1. The new Devices > Connect both action enables the six-port Razer USB
   controller and ASUS Aura. Review the Chroma peripherals option before
   confirming. Uncheck it to leave keyboard and mouse control with Synapse.
   This does not start an installation or change any USB firmware settings.
2. Advanced Effects > PC lighting lists ports and GPUs. Test shows
   a steady warm white for two seconds just on that output. Lights must be
   on. Effect creates or reopens an independent layer for that output.
   A new layer starts with Solid. Its controls affect only the chosen output.
3. Each newly assigned hub port becomes a strip matching its detected count.
   Chroma Link is a separate virtual device. The app keeps existing manual
   splits. If Auto has no count, set the count in Devices > Razer lighting.
   Set 66 only on a port actually holding that entire chain. If the LEDs are
   divided between ports, enter the number for each one. Limits are 80 LEDs
   per port and 240 in total. The USB protocol sends a complete frame for all
   six ports. Unassigned positions can go black while the controller is live.
4. Right-click a strip and choose Edit type / split LEDs. For example,
   set Fans to 6 and LEDs per fan to 9 for a 54 LED chain. Click Split into
   fans, then Apply. Use Add device to mix fans, pumps and strips. Addresses
   are automatic unless you select Manual addresses. Test highlights only
   the selected range on live hardware. Apply clears per-LED address swaps.
5. The ROG template uses the zone count returned by ASUS Aura. A one-zone
   GPU can only show one colour at a time. If multiple graphics cards are
   listed, use Map and select the correct GPU at LED 1. Manual mapping can
   reset per-LED offsets and corrections when counts change.
6. If a port is missing, check the USB connection, detected counts and
   connection status under Devices. If the card is missing, check that
   Armoury Crate can see it under Aura Sync and that LightingService is
   running. Avoid a second controller writing to the same lights. Choose
   Rescan after correcting a connection issue. The GPU template on its own
   cannot drive a card that the SDK does not expose.
7. Disable Live output in Settings to release control. Settings > Open settings and logs
   opens the folder containing studio.log. Keep the exact Razer and Aura
   status messages if reporting a problem. No serial numbers are required.


LAYOUT
Use Ctrl + click or drag a box to select components. Ctrl + G names a group.
Move a grouped part to move the entire group. Ctrl + Shift + G detaches it.
The padlock freezes positions. Rotate with R. Arrows nudge, Shift moves ten,
Ctrl + Up or Down changes depth. Use Transform for XYZ, rotations, component
size, wiring order, alignment and spacing. Alt temporarily bypasses snapping.
Settings > Place rear intake fans creates a linked row with editable counts.
The default case and GPU are schematic. Position and rotate them to match
your installation. In 3D use right drag to orbit, middle drag to pan, scroll
to zoom. Drag the front face to move a component in XY. Use F to fit.
Settings > Import OBJ component loads local triangular or polygon meshes
up to 10,000 triangles. The lighting face starts as an editable strip.
Use Ctrl + Z and Ctrl + Y for undo and redo. Delete removes selected parts.

PER-LED CONTROL
Switch to LED. Click a light, Ctrl + click to extend, paint across lights or
start a box in empty space. Arrows nudge selected points within a component.
Save a named LED group to reuse it. Under Effects choose + Layer to put a
solid colour or any effect on just the selection. Use selection retargets
the current layer. All LEDs removes the mask. Solo previews just the chosen
lights, including on live hardware. Adjust opacity, blend, colours, direction,
speed and wave scale. The top layer draws last. Ctrl + C and Ctrl + V copy
lighting onto another selection. Save preset stores settings without a mask.

PROFILES AND STREAM DECK
Profiles share a single layout. Bind a profile to an executable name such as
game.exe and enable foreground switching. This reads the executable name.
Settings > Back up layout and profiles exports the PC project. Use that
file when moving between PCs. Individual profile exports match device IDs or
unique device names and types. Check layer masks after importing.
Double-click com.xxii.argb.streamDeckPlugin with Stream Deck 6.6+ installed.
The Start menu also has a plugin shortcut after installation. Keep the main
app running. The Stream Deck page lists target numbers. Custom profile,
effect, device, group and layer keys use the Target number field. Effect,
speed and brightness keys affect the selected layer. The plugin does not
enable hardware output. It communicates using local files and the Stream Deck
loopback socket. Ctrl + Shift + F10 is an optional global power shortcut.

DATA AND PRIVACY
Settings live in %LOCALAPPDATA%\XXII-ARGB. Studio saves studio.json, keeps a
startup copy as studio.previous.json and writes connection status to studio.log.
Offline preview uses %LOCALAPPDATA%\XXII-ARGB-Preview. The first run imports
compatible classic scenes and counts from scenes.txt. Classic layout and
vendor settings stay separate. Uninstall leaves projects in place.
Active reactive layers in the main app can analyse playback frequencies, key or mouse
activity, 12 screen colours or CPU/GPU temperature locally, even when lighting
output is paused. Disable those layers to stop sampling. No typed text, audio
recordings or screenshots are stored. Temperature effects require an active
LibreHardwareMonitor WMI provider. Missing sensor data can leave a layer dark.
GitHub update checks are optional. Installation requires confirmation.
See ROADMAP.md for what needs hardware verification and how to rebuild.
