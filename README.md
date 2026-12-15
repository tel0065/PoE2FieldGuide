# PoE2FieldGuide
Show build guides in an interactive desktop app

## Development status

Stage 4A–4F v0.4.0 is a native service development candidate, not a released application. The existing approved design remains frozen. Source import is pending at initial CI setup.

## Continuous integration

[Native development CI](https://github.com/tel0065/PoE2FieldGuide/actions/workflows/native-ci.yml) first checks the macOS ARM64 Rust toolchain. Once the exact application source is imported, jobs run on macOS 15, Windows 2025 and Ubuntu 24.04. They test Node/SQLite contracts, reference fixtures, frontend compilation, Rust tests and unsigned unbundled development executables. A successful toolchain-only run is not application acceptance.

Import the existing Stage 4 archive on a dedicated `dev/stage4-baseline` branch. Retain generated dependency lockfiles after reviewing successful CI results. Do not commit actual character databases, credentials, private logs or personal handoff history. All game integration remains local and read-only.
