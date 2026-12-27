XXII ARGB Studio 0.4.0  |  Windows 10/11 x64  |  Hardware testing needed

Extract the ZIP into its own folder. Keep the iCUE DLL next to XXII-ARGB.exe.
Launch XXII-ARGB.exe as a normal user. No Rust installation needed to run it.
The first launch tries all three outputs with Rainbow at 65% brightness.

SPLIT AN OUTPUT

Select the parent device on the grid or with the arrows. Click Edit / split LEDs.
A new split starts on LED 1. All other LEDs in enabled, connected outputs are
sent black while editing. Demo only changes the preview.

Use 4 RAM sticks or 3 fans + CPU pump for four starting ranges. The presets
divide the reported LED count as evenly as possible. Work from the first
device along the cable. Select each row and adjust the count until the lit
LEDs exactly match that device. Increasing the count can reduce later
ranges. Use remaining adds the unused tail to the selected count.
For another order choose each device type manually. Add device inserts
a new range after the selected one. When no LEDs are free it splits the
selected range in half if possible. Up to 64 sections per output.

Apply saves the layout and restores effects. Unused LEDs stay off.
Cancel discards changes. Restore original removes the split.
Drag the sections independently. Rotate advances by 90 degrees. Click
Flash test to identify just that section. Select any section to edit
the same parent again. Demo changes are temporary.

Splitting requires independently addressable LEDs in SDK order. One-zone
headers, cloned signals and passive parallel splitters cannot be separated
in software. If RAM is already listed as four outputs, edit each separately
and use RAM and Use remaining. Keep the vendor LED count configured.

SETUP
Razer  |  Start Synapse and the Chroma app. Enable Chroma Apps and allow
XXII-ARGB if prompted. The app loads RzChromaSDK64.dll from System32.
Chroma reports successful effect calls for keyboard, mouse, mousepad,
headset, keypad and Chroma Link groups. Accepted calls do not prove that
a specific peripheral is connected. No individual Razer header mapping.

ASUS  |  Install Armoury Crate with Aura Sync and the components for your
board. Select your devices in Aura Sync. Configure addressable headers
and LED counts there first. The 64-bit aura.sdk.1 COM interface must be
available. If a strip appears as one light it will show one colour.

Corsair  |  Run iCUE with software SDK access allowed. Approve the app if
asked. If the DLL cannot load, extract the whole archive and install the
Microsoft Visual C++ x64 Redistributable from Microsoft if needed.
https://aka.ms/vs/17/release/vc_redist.x64.exe

Use Scan devices after starting services or plugging in a device.
A green dot means SDK commands succeeded. Amber means connecting or
an error. If effects compete, disable overlapping integrations, including
any ASUS device also being controlled through iCUE.

CONTROLS
Choose one of three scenes. Each saves automatically in
%LOCALAPPDATA%\XXII-ARGB\scenes.txt. Output switches apply to all scenes.
Drag each device to its physical position. Patterns use one canvas across
all enabled brands. Reset grid clears saved positions. Placement is saved
by vendor and enumeration order. Reposition after changing device order.
With no active outputs the example layout is marked Demo. The display
samples very dense devices. Hardware still receives every exposed LED.

iCUE supplies device names, LED IDs and, where available, coordinates.
Aura devices use their exposed LED count and SDK order along a strip.
Razer uses six standard virtual groups, even if a group has no device.
The SDK shapes are schematic. This app cannot measure physical strip length.
If a header exposes only a single zone, the entire zone changes together.

The 24 presets run in Rust. Base colour applies to Solid, Breathe, Comet,
Ripple, Heartbeat, Eclipse and Twin tails. Picking a colour in a preset with
its own palette changes to Solid. Direction mirrors the horizontal axis.
Blackout sends black. Lights on resumes. Switching off a brand releases it.
Minimise to keep running. Close to disconnect.

GITHUB UPDATES
Check for updates looks for the latest stable public GitHub release in
leopardface/xxii-argb. The button uses Windows PowerShell and asks before it
downloads. It checks GitHub's SHA-256 digest, closes Studio, replaces the
EXE and DLL and restarts. Keep both files together in a writable folder.
Source and documentation are not replaced by the updater.

For the project owner, .github/workflows/release.yml builds when Cargo.toml or
the workflow changes on main, or on manual dispatch. Put the source, .github directory, Cargo.toml and README.txt at the
repository root. For new releases bump Cargo.toml, src/update.ps1 and the
version label in src/ui.rs together. The workflow fetches the SDK runtime
and publishes XXII-ARGB-vX.Y.Z-Win64.zip. No GitHub credentials in the app.

SOURCE
Build.cmd uses a Windows x64 Rust toolchain and its linker. Close the app
before rebuilding. No third-party Rust crates. The executable is unsigned.
The vendor runtime iCUESDK.x64_2019.dll is Corsair's x64 redist, SDK 4.0.84.
https://github.com/CorsairOfficial/cue-sdk/releases/tag/v4.0.84
https://www.asus.com/microsite/aurareadydevportal/
https://assets.razerzone.com/dev_portal/C%2B%2B/en/index.html
