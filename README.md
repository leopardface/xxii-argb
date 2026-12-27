# XXII ARGB Studio

A Windows x64 lighting controller written in Rust for Razer Chroma, ASUS Aura and Corsair iCUE.

[Download the latest Windows build](https://github.com/leopardface/xxii-argb/releases/latest) · [Setup and controls](README.txt)

Extract the ZIP and keep the iCUE DLL beside XXII-ARGB.exe. Start the vendor lighting services, launch Studio and select **Scan devices**.

## What's new in v0.4.0

Select an output and choose **Edit / split LEDs**. Start with **4 RAM sticks** or **3 fans + CPU pump**, then adjust each count in cable order. The editor lights only the selected range on connected outputs. Choose **Apply** to restore effects, then drag and rotate each section independently.

Unused LEDs stay off. Mirrored splitters cannot be controlled individually.

Razer uses virtual device groups. Shared headers may light up together. Support depends on the device SDK. Physical hardware testing is still needed.

## Build

Run **Build.cmd** with a Windows x64 Rust toolchain installed. For Corsair, place the x64 redistributable from [iCUE SDK 4.0.84](https://github.com/CorsairOfficial/cue-sdk/releases/tag/v4.0.84) beside the executable.
