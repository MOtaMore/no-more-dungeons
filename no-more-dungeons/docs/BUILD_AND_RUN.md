# Build & Run

Two build targets share this codebase: a native desktop binary and a WASM build for
the browser. This document covers both, plus what's needed to work on each.

## 1. Toolchain requirements

- `Cargo.toml` sets `edition = "2024"`. As of this writing the project builds with
  `rustc 1.99.0-nightly`; edition 2024 needs a reasonably recent stable or nightly
  toolchain. There is no `rust-toolchain.toml` pinning a specific version — if you
  hit edition-related compile errors, check `rustc --version` first.
- No workspace, no separate crates — this is a single-package project.

## 2. Native build

```bash
cargo build            # debug
cargo build --release  # release
cargo run               # build + launch
```

Requirements: `winit`, `softbuffer`, `image`, `rodio`, `discord-rich-presence`, and
`gilrs` (gamepad input, added 2026-08-27 — see
[`docs/ENGINE.md`](ENGINE.md#gamepad-gamepadrs-added-2026-08-27)) are pulled in
automatically for non-wasm32 targets (see the
`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` section of `Cargo.toml`).
On Windows, `build.rs` additionally compiles an application icon resource via
`winresource` if `src/nomoredungeons.ico` exists — this only runs for
`target_os = "windows"` and is skipped entirely for wasm32 builds.

**Linux-specific build dependency.** `gilrs`'s Linux backend (evdev + udev) needs
`pkg-config` and the `libudev` development headers to *build* — install them before
`cargo build` on a Linux machine:

```bash
# Debian/Ubuntu (also covers building directly on a Steam Deck in Desktop Mode)
sudo apt install pkg-config libudev-dev

# Fedora
sudo dnf install pkgconf-pkg-config systemd-devel

# Arch (SteamOS's base) / Arch-based
sudo pacman -S pkgconf systemd-libs
```

This is a **build-time** requirement only — the *compiled* binary needs nothing
extra to read a controller at runtime, since `libudev`/evdev are part of any normal
Linux desktop install (SteamOS included). There is otherwise nothing
Windows-specific about this project's native build: `winit`/`softbuffer`/`rodio`/
`gilrs` all support Linux, so `cargo build --release`, run directly on a Linux
machine (a Steam Deck's Desktop Mode terminal works fine for this), produces a
working native Linux binary. Nobody on this project has cross-compiled a Linux
binary from Windows or macOS as part of this codebase's history — if you need to do
that rather than building natively on Linux, expect to reach for a cross toolchain
(e.g. `cross` or a manual `x86_64-unknown-linux-gnu` target setup) and to hit the
usual C-dependency cross-linking friction (`libudev`, `alsa` for `rodio`) that
comes with it; building directly on Linux avoids all of that.

`cargo check --lib` is the fastest way to type-check without producing a binary and
is what's used to validate changes without waiting on a full link.

Running the resulting binary launches straight into the splash screen → main menu →
character creation → game loop, all driven by `src/app.rs`. See
[`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md) for what each phase does.

## 2b. Gamepad support

Keyboard and a generic gamepad (4 face buttons, 2 bumpers, 2 triggers, 2 small
"special" buttons, D-pad, both sticks — exactly what a Steam Deck's built-in
controller, an Xbox/PlayStation/Switch Pro controller, or most generic USB/
Bluetooth pads report) both work out of the box on **both** targets, native and
web — see [`docs/ENGINE.md`](ENGINE.md#gamepad-gamepadrs-added-2026-08-27) for the
full button mapping and implementation details. Nothing needs enabling; a
connected controller is picked up automatically.

## 3. Web (WASM) build

The web build has two stages: compiling the Rust crate to a `.wasm` module, then
running `wasm-bindgen`'s CLI to generate the JS glue that `web/index.html` expects
(`no_more_dungeons.js` next to the `.wasm` file, in `--target web` mode — no
TypeScript definitions are consumed by `index.html`, so `--no-typescript` is fine
but not required).

### One-time setup

```bash
rustup target add wasm32-unknown-unknown

# wasm-bindgen-cli's version MUST match the `wasm-bindgen` crate version
# resolved in Cargo.lock (0.2.127 as of this writing) — a mismatch fails at
# glue-generation time with a version-check error, not a silent bug.
cargo install wasm-bindgen-cli --version 0.2.127
```

If you bump the `wasm-bindgen` dependency in `Cargo.toml`, reinstall
`wasm-bindgen-cli` to match, or the generated glue will refuse to load.

### Building

```bash
cargo build --release --target wasm32-unknown-unknown --lib

wasm-bindgen target/wasm32-unknown-unknown/release/no_more_dungeons.wasm --out-dir web -target web --no-typescript
```

This produces `web/no_more_dungeons.js` and `web/no_more_dungeons_bg.wasm` (exact
filenames depend on the crate name in `Cargo.toml`, currently `no-more-dungeons` →
`no_more_dungeons`). `web/index.html` imports `./no_more_dungeons.js` directly as an
ES module and calls its default init export — no bundler (webpack/vite/etc.) is
involved.

Use `cargo check --lib --target wasm32-unknown-unknown` for a fast type-check pass
without generating bindgen glue — this is enough to catch `#[cfg(target_arch =
"wasm32")]`-gated compile errors in `web.rs`/`web_window.rs`/`web_audio.rs` that a
native-only `cargo check` will never see (those files aren't even compiled in a
native check). **Always check both targets after touching platform-specific code** —
it's easy to fix a native path and silently break the wasm32 one, or vice versa,
since neither `cargo check` invocation compiles the other platform's files.

### Serving locally

Browsers refuse to load ES modules or fetch `.wasm` over `file://`. Serve the `web/`
directory over HTTP, e.g.:

```bash
cd web
python -m http.server 8000
# or: npx serve .
```

Then open `http://localhost:8000/`. The page shows a "Click to start" overlay before
the game boots — this isn't cosmetic: the first click is also what resumes the
`AudioContext` (browsers create it suspended until a user gesture; see
[`docs/ENGINE.md`](ENGINE.md) for the audio backend details), so testing audio
specifically requires actually clicking through this overlay rather than
auto-focusing the canvas some other way.

### Packaging for distribution

Everything the browser needs lives in `web/`: `index.html`, the generated
`no_more_dungeons.js` / `no_more_dungeons_bg.wasm`. Zip that directory (a prior
`web-build.zip` existed in the repo history) or upload it as static files to any
static host — there's no server-side component.

## 4. Assets

- Fonts are compiled in via the `font8x8` crate (bitmap font data), not loaded from
  disk at runtime.
- `src/nomoredungeons.ico` (if present) is only used by the native Windows build's
  icon resource, via `build.rs`.
- There are no external runtime asset files (no sprite sheets, no map files loaded
  from disk during normal play) — everything the live game uses is generated
  procedurally or compiled into the binary. The dormant hand-authored-map pipeline
  (see [`docs/MAP_AND_DUNGEON.md`](MAP_AND_DUNGEON.md)) is the one place that *would*
  read external `.json`/`.png` map files if it were wired in, but it currently has no
  caller.

## 5. Save files

Native saves are written to disk (see
[`docs/GAME_STATE_AND_SAVES.md`](GAME_STATE_AND_SAVES.md) for the exact path and
format); the web build's persistence path is documented there too. There is no
schema-version field in the save format yet — see
[`docs/KNOWN_ISSUES.md`](KNOWN_ISSUES.md) before renaming or removing any
`serde`-derived enum used in `SaveData` (`MonsterKind`, `EntityKind`, `Talent`,
`WeaponKind`, `Material`, etc.), since doing so will break existing save files with
no migration path.

## 6. Windows SmartScreen / Defender flagging the .exe

`target/release/no-more-dungeons.exe` is unsigned. Windows doesn't scan it and
decide it's malware in any deep sense — SmartScreen's "Windows protected your
PC" prompt and Defender's occasional "possible threat" heuristic hit both boil
down to the same root cause: **an unsigned binary from a publisher Windows has
no reputation data for.** Rust binaries get flagged more than average partly
because they're common among both legitimate small tools and malware built
with the same toolchain, and because a freshly-compiled, low-download-count
file reads as "nobody has run this yet" to Microsoft's cloud reputation
system — that signal matters independently of what the code actually does.

**The only real fix is code-signing the executable**, and even that doesn't
clear the warning instantly — a brand-new certificate/publisher still needs to
build up reputation via real download/run telemetry, though a signed file
builds that reputation far faster than an unsigned one ever will.

### Getting a code-signing certificate

For a solo/hobby developer, **Azure Artifact Signing** (Microsoft's own
service, recently renamed from "Trusted Signing") is the most accessible
option: **$9.99/month**, no hardware token required (unlike a traditional EV
certificate), and open to individual developers — but currently gated to
developers located in the **US or Canada**, with identity verification done
through the Azure signup flow. If that doesn't fit, a traditional OV
certificate from a CA (Sectigo, SSL.com, Certum, DigiCert) is the fallback,
typically ~$70–400/year; EV certificates build SmartScreen trust faster but
now require a hardware token or cloud HSM and business-identity verification,
which is usually overkill for a one-person project. Verify current pricing
and eligibility directly before committing — this space changes often:
[Azure Artifact Signing pricing](https://azure.microsoft.com/en-us/pricing/details/artifact-signing/),
[eligibility Q&A](https://learn.microsoft.com/en-us/answers/questions/2113965/trusted-signing-for-individual).

### Once you have a certificate

Sign the release binary with `signtool.exe` (ships with the Windows SDK,
usually already on a machine with Visual Studio Build Tools installed):

```powershell
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 `
  /f your-cert.pfx /p your-cert-password `
  "target\release\no-more-dungeons.exe"
```

(Azure Artifact Signing uses a slightly different flow — a cloud-hosted key
signed via `signtool` with an Azure Trusted Signing dlib plugin rather than a
local `.pfx` — their docs walk through the exact CLI invocation.) Sign every
release build consistently under the same certificate; switching certificates
between releases resets the reputation SmartScreen has built up for your
publisher identity.

### Other things that help

- **Don't pack/compress the executable** (UPX or similar) — packers are a
  strong heuristic signal AV engines associate with malware trying to evade
  signature detection. This project doesn't use one; keep it that way.
- **Embed proper version metadata in the .exe.** `build.rs` already uses
  `winresource` for the app icon (`src/nomoredungeons.ico`) — extending that
  to set `FileDescription`/`ProductName`/`CompanyName`/`FileVersion` via
  `WindowsResource::set(...)` is a small legitimacy signal, though a minor one
  next to actually signing the binary.
- **If Defender specifically flags a build as malware** (not just
  SmartScreen's generic unknown-publisher prompt), submit the exact file to
  Microsoft for analysis at the
  [Microsoft Security Intelligence submission portal](https://www.microsoft.com/en-us/wdsi/filesubmission)
  — include the SHA256 hash and detection name shown in Defender. This is a
  real review queue, not a formal allowlist program, so treat it as
  case-by-case rather than a permanent fix.
- **Distributing via itch.io/Steam** doesn't remove SmartScreen's prompt on
  the raw `.exe` itself, but both platforms carry their own trust signals for
  players and Steam in particular strongly encourages signed builds.
- **Packaging as MSIX for the Microsoft Store** sidesteps this specific
  problem entirely, since Store submissions go through Microsoft's own
  vetting instead of cold SmartScreen reputation — at the cost of MSIX
  packaging work and a one-time individual developer registration fee.
- This only concerns the native `.exe` — the WASM/web build isn't an
  executable a browser scans this way, so nothing here applies to it.
