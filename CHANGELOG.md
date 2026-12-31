# Changelog

All notable changes to this project will be documented in this file.

## [0.2.1] - 2026-12-31

- feat: update license to GNU AGPL-3.0-or-later and reflect changes in README by @AzharZouhir in 5830c95
- feat: enhance audio source configuration by resolving monitor devices by @AzharZouhir in 65d6526

## [0.2.0] - 2026-10-19

- feat: optimize encoder parameters and improve scaling capabilities by @AzharZouhir in dcee3e6
- feat: enhance Linux backend and add GPU quirks detection by @AzharZouhir in 06c358d
- feat: enhance encoder verification by checking GStreamer registration and pipeline execution by @AzharZouhir in bbad8f6
- feat: enhance D3D11 capture availability check and adjust pipeline state timing by @AzharZouhir in 026a36e
- feat: optimize pipeline latency with zero-latency capability detection and gstreamer queue configuration by @AzharZouhir in f7b57b6
- feat: implement D3D11 hardware encoders, prioritize d3d11screencapturesrc, and adjust default encoding parameters by @AzharZouhir in cbfd10d
- feat: improve portal token handling and implement robust cross-platform hardware encoder verification by @AzharZouhir in a4c7167
- feat: implement detailed stream telemetry and optimize encoder/RTP pipeline settings for improved stability by @AzharZouhir in a391388
- refactor: streamline GStreamer pipeline configurations by adjusting queue buffering, cleaning up encoder properties, and simplifying hardware acceleration logic. by @AzharZouhir in f716c9f
- refactor: optimize platform-specific capture pipelines by standardizing D3D11 preference, improving GDI frame pacing, and correcting videoscale/videorate injection. by @AzharZouhir in 2af6770
- refactor: extract platform display detection logic into dedicated environment modules by @AzharZouhir in b1f574b
- refactor: restructure platform abstraction by splitting logic into linux/windows submodules and implementing GDI capture by @AzharZouhir in 2f6b9c9

## [0.1.1] - 2026-08-08

- refactor: harden Windows DLL resolution and GStreamer plugin discovery by prioritizing local paths and isolating registries by @AzharZouhir in baede51

## [0.1.0] - 2026-08-08

- refactor: consolidate changelog entries and remove redundant release generator script by @AzharZouhir in 395df37
- chore(release): v0.1.0 by @AzharZouhir in 359907a
- ci: update release workflow by @AzharZouhir in 8d90e80
- chore(release): v0.1.0 by @AzharZouhir in 1b6f413
- refactor: update author formatting and remove unused release note generator script by @AzharZouhir in 81d8096
- chore(release): v0.1.0 by @AzharZouhir in d1759b6
- refactor: simplify release notes generator by removing emoji support and improving formatting logic by @AzharZouhir in e1bf246
- chore(release): v0.1.0 by @AzharZouhir in 633f407
- feat: add automated release script to handle version bumping and changelog generation by @AzharZouhir in 3fc4162
- refactor: sync Cargo.toml versions with release tags and migrate to custom Python-based release note generation by @AzharZouhir in 07d3f40
- feat: implement CLI version flag and update dynamic build versioning logic by @AzharZouhir in 22bd6b3
- feat: implement automatic portal token refresh by retrying with a fresh prompt if the saved token is stale by @AzharZouhir in eabb52f
- refactor: reorder automatic hardware encoder selection priority and group by codec support by @AzharZouhir in a9a637b
- fix: update regex in DLL dependency finder to correctly capture versioned filenames by @AzharZouhir in 6d3cfd5
- feat: enhance Windows DLL loading by enforcing strict isolation and setting plugin paths by @AzharZouhir in feb1f3d
- chore: update license from AGPL-3.0 to PolyForm Noncommercial License 1.0.0 and update README accordingly by @AzharZouhir in 7257dde
- chore: optimize CI build pipeline, update GStreamer installation, and add H.265 support for multiple hardware encoders by @AzharZouhir in cc0373e
- refactor: flatten GStreamer deployment layout on Windows to improve plugin discovery and dependency resolution by @AzharZouhir in 2547c5c
- feat: verify GStreamer encoder state initialization and redirect tracing output to stderr by @AzharZouhir in b56d284
- feat: replace broadcast-based udpsink with configurable multiudpsink for client support by @AzharZouhir in 7d7a9d2
- feat: upgrade audio pipeline to multicast broadcast and refine video pipeline resolution and framerate handling by @AzharZouhir in ed3d2c5
- feat: add audio_bitrate configuration, improve CLI flag parsing, and bypass XDG portal for audio-only streams by @AzharZouhir in 1b1ab45
- feat: add audio-only streaming mode to configuration and pipeline execution by @AzharZouhir in 7dd171b
- refactor: simplify Windows plugin path handling and improve environment variable setup by @AzharZouhir in c84fadd
- refactor: improve Windows executable path handling and simplify videorate configuration by @AzharZouhir in 80eb02b
- refactor: enhance GStreamer distribution process with improved plugin handling and dependency resolution by @AzharZouhir in b2941ca
- refactor: enhance GStreamer plugin directory handling and improve environment variable setup by @AzharZouhir in 2491d0a
- feat: add monitor switching functionality and enhance video source handling by @AzharZouhir in 1c32ca9
- refactor: update Linux token file path handling and clean up portal input management by @AzharZouhir in 84a8dba
- refactor: enhance IPC message handling and improve Windows mouse input logging by @AzharZouhir in d367693
- refactor: improve mouse input handling on Windows and add error logging for SendInput failures by @AzharZouhir in f020108
- refactor: compact OutboundMessage enum definitions and handle broadcast lag in IPC write loop by @AzharZouhir in 2eafb6f
- fix: constrain portal capture to Linux and update Windows mouse input event constants by @AzharZouhir in a5a3db1
- chore: add Win32_UI_Input_KeyboardAndMouse feature to windows dependency by @AzharZouhir in aae0df5
- refactor: improve portal mouse input handling, add Windows sub-pixel movement accumulation, and apply code formatting by @AzharZouhir in e0c8b68
- feat: add Linux XDG RemoteDesktop portal support for mouse input handling by @AzharZouhir in 12d952d
- feat: enhance build workflow to support versioned artifact naming and improve artifact upload process by @AzharZouhir in 2214ab2
- feat: implement dynamic versioning and enhance release workflow with changelog configuration by @AzharZouhir in 77333d1
- refactor: optimize D3D11 pipeline by integrating GPU-accelerated scaling and color conversion into the capture stage by @AzharZouhir in a0d7737
- refactor: remove ResolvedEncoder and consolidate encoder logic into a new encoders module by @AzharZouhir in 9cf173b
- feat: enhance video source configuration and add outbound message handling in StreamManager by @AzharZouhir in 7abadad
- docs: Enhance README with project structure and SRTP details by @AzharZouhir in a8798f2
- chore: Update Rust dependencies in Cargo.lock by @AzharZouhir in 0e99b02
- refactor: remove WebRTC support, consolidate pipeline logic into a new stream module, and enable zero-copy DMA-BUF streaming on Linux by @AzharZouhir in 89ac52d
- Revert to working state at fdeecb3c by @AzharZouhir in cf5529f
- deps: Update Rust dependencies by @AzharZouhir in 2996c56
- feat: add SRTP encryption support for RTP output streams via optional master key configuration by @AzharZouhir in fdeecb3
- feat: add ICE connection state monitoring to automatically stop pipeline on client disconnect by @AzharZouhir in 1b9abcd
- fix(windows): enable process-level DPI awareness on startup by @AzharZouhir in 57e0d30
- chore: update windows runner to 2025 and bump action versions to support windows platform flexibility by @AzharZouhir in fd997d6
- refactor: remove legacy bash build and environment utility scripts by @AzharZouhir in 99321d8
- ci: add aarch64-unknown-linux-gnu build target and update workflow logic for Ubuntu runners by @AzharZouhir in 60132e8
- fix: rename ximagesrc property from show-cursor to show-pointer by @AzharZouhir in cd242e7
- refactor: update checkout ref logic to handle repository-agnostic builds by @AzharZouhir in e0b12c9
- refactor: optimize build workflow by configuring repository checkout and streamlining script execution by @AzharZouhir in bd080b5
- ci: rename workflow and add support for workflow_call with artifact outputs by @AzharZouhir in 8711fae
- feat: add Contributor License Agreement (CLA) to repository root by @AzharZouhir in 45dbbd4
- Initial release: Core Rust screen capture and streaming engine by @AzharZouhir in 8abfde8

