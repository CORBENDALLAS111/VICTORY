# VICTORY — independent game launcher

Windows-first Rust prototype. No Electron, WebView, DRM bypass or bundled game artwork. Uses eframe/egui 0.31.1 and wgpu. Local artwork is decoded with limits and uploaded once. Rendering is event-driven.

## Build
Install Rust stable and Visual Studio C++ Build Tools, then run `cargo run --release`. GitHub Actions runs tests and builds an executable under the Windows build workflow.

## Features
- Three game entries and persistent per-game executable paths.
- User-initiated launch of trusted existing Windows executables without shell invocation.
- Custom window controls, settings, official news links and official launcher hand-off for downloads.
- Local-only profile; no account authentication, license checking or game download API.
- Choose authorized local artwork via Settings or place it at assets/local/hero.jpg. News thumbnails: news-0.jpg through news-2.jpg. These are excluded from Git.

Design: https://www.figma.com/design/1J2ihdweA9jIoIEOE7taaj

## Verification
Early prototype. Windows build, UI fidelity, accessibility and performance require verification. Unofficial fan concept not affiliated with Rockstar Games or Take-Two. Game names and artwork belong to their owners.
