# Developers

MaxoDx Curator is a [Tauri](https://v2.tauri.app/) app with a Rust backend (`src-tauri/`) and an
Angular front end (`src/`). Ontologies are read with
[ontolius](https://docs.rs/ontolius/latest/ontolius/).

## Run and build

You need [Node.js](https://nodejs.org) 22 and [Rust](https://rustup.rs). On Linux, also install
the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
git clone https://github.com/P2GX/maxodx-curator.git
cd maxodx-curator
npm ci
npm run tauri dev
```

To create installers, see [Build a release locally](#build-a-release-locally).

The Rust tests need a built front end:

```bash
npm run build && cargo test --manifest-path src-tauri/Cargo.toml
```

The NPM packages `@tauri-apps/*` and the matching Rust crates must have the same major and minor
version.

## Build a release locally

This needs no GitHub Actions. It builds installers for the system you are on only.

```bash
npm ci
npm run tauri build
```

The files are in `src-tauri/target/release/bundle/`:

| System | Installer |
|---|---|
| macOS | `dmg/MaxoDxCurator_<version>_<processor>.dmg` (the app itself is in `macos/`) |
| Windows | `nsis/MaxoDxCurator_<version>_x64-setup.exe`, `msi/*.msi` |
| Linux | `deb/*.deb`, `rpm/*.rpm`, `appimage/*.AppImage` |

On an Apple Silicon Mac, this builds for Intel Macs. The files are then in
`src-tauri/target/x86_64-apple-darwin/release/bundle/`:

```bash
rustup target add x86_64-apple-darwin
npm run tauri build -- --target x86_64-apple-darwin
```

To publish local builds, open **Releases** on GitHub, choose **Draft a new release**, pick the
version tag, attach the files and publish.

## Release with GitHub Actions

Commit your work first. Then this command raises the version in `package.json`, `Cargo.toml`,
`Cargo.lock` and `tauri.conf.json`, commits and creates a tag:

```bash
npm version patch
```

Push the commit and the tag:

```bash
git push --follow-tags
```

GitHub Actions builds the installers and attaches them to a draft release, which it publishes
once all three systems have been built. If one fails, the release stays a draft; choose
**Re-run failed jobs** on the workflow run. The tag must match the version of the app.

To build the installers without releasing them, open **Actions**, choose **Release**, then
**Run workflow**. The installers are attached to the run.

### Signing the macOS app

Without the secrets below, the workflow signs the macOS app only ad hoc, and users have to
[remove the download flag](installation.md#macos). To sign and notarize the app, set these
repository secrets (**Settings**, **Secrets and variables**, **Actions**):

| Secret | Value |
|---|---|
| `APPLE_CERTIFICATE` | the *Developer ID Application* certificate and key as `.p12`, base64 encoded |
| `APPLE_CERTIFICATE_PASSWORD` | the password of the `.p12` file |
| `APPLE_SIGNING_IDENTITY` | `Developer ID Application: <name> (<team ID>)` |
| `APPLE_ID` | the email address of the Apple developer account |
| `APPLE_PASSWORD` | an app-specific password for that account |
| `APPLE_TEAM_ID` | the team ID |

See the [Tauri signing guide](https://v2.tauri.app/distribute/sign/macos/).

## Documentation

These pages are built with [MkDocs Material](https://squidfunk.github.io/mkdocs-material/) and
published by GitHub Actions on every push to `master`. To preview them:

```bash
pip install mkdocs-material
mkdocs serve
```
