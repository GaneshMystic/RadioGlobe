# Terminal Trove Submission Guide & Requirements Checklist

This guide breaks down all criteria, form fields, and technical prerequisites needed to publish a tool on [Terminal Trove](https://terminaltrove.com/submit/). It is written in direct, structured markdown so any developer or LLM can follow and satisfy each requirement step-by-step.

---

## 1. High-Level Submission Criteria

Terminal Trove curates CLI and TUI tools through human review. Every submission must adhere to four core rules:

1. **Cross-Platform**: Ideally runs across Linux, macOS, and Windows.
2. **Standalone Binaries Preferred**: Prebuilt single binaries (e.g. via GitHub Releases, `eget`, `brew`, `cargo`, etc.) are preferred, though package manager installs are acceptable.
3. **Image / Video Preview Required**: Must provide a direct public URL to a screenshot (**PNG**) or animated demo (**GIF / MP4**).
4. **Unique Listing**: The tool must not already exist in the [Terminal Trove directory](https://terminaltrove.com/list/).

---

## 2. Form Fields & Character Constraints

When submitting via [terminaltrove.com/submit](https://terminaltrove.com/submit/), the form validates the following exact sections and character limits:

### Section 1: Basic Info
* **Name** (`*` required): The binary / command name (e.g., `radioglobe`).
* **URL** (`*` required): Webpage or project site without scheme (e.g. `github.com/GaneshMystic/RadioGlobe`).
* **Tagline** (`*` required, max ~100 chars): A short, punchy summary of what it does.
* **Source Code URL** (optional): Link to the GitHub / GitLab / Codeberg repository (e.g. `https://github.com/GaneshMystic/RadioGlobe`).

### Section 2: Description (Structured Prompts)
* **Describe your tool** (`*` required, **100 – 400 characters**):
  - High-level overview of what the application does and its main workflow.
* **2-3 Standout Features** (`*` required, **60 – 400 characters**):
  - Highlight key technical features (e.g., geospatial Mercator vector rendering, non-blocking audio engine, hotkey navigation).
* **What makes this different?** (`*` required, **50 – 500 characters**):
  - The architectural or UX choices made (e.g., exploring internet radio via a responsive terminal map rather than text lists; zero-flicker key repeat batching).
* **Other Notable Features** (optional, up to 400 characters):
  - Extra details like favorites bookmarking, status line compaction, or font icon integration.
* **Who is this for / When to use it** (`*` required, **60 – 300 characters**):
  - Target audience (e.g. developers, sysadmins, music enthusiasts, terminal junkies wanting ambient global audio while coding).
* **Private Note to Reviewer** (optional, up to 1000 characters):
  - Internal remarks, notes about external dependencies (e.g., `mpv` requirements), or build instructions.

### Section 3: Technical Details
* **Primary Language** (`*` required): Select `rust`, `go`, `c`, `python`, etc.
* **License** (`*` required): SPDX identifier matching your license file (`mit`, `apache-2.0`, `gpl-3.0`, etc.).
* **Project Type** (`*` required): `open_source`, `open_core`, or `commercial`.

### Section 4: Image Preview
* **Preview Image (PNG)** (`*` required): Direct HTTPS link to a high-resolution PNG screenshot showing the TUI/CLI in action.
  - *Tip:* Use a raw GitHub user content link or a CDN link (e.g., `https://raw.githubusercontent.com/GaneshMystic/RadioGlobe/main/assets/screenshot.png`).
* **Preview Image (GIF)** (recommended): Direct link to an animated recording (e.g. captured via VHS or asciinema).

### Section 5: Categories
Select all matching tags from the directory categories:
* Examples for RadioGlobe:
  - `tui`
  - `music-players`
  - `media`
  - `ratatui`
  - `cross-platform`
  - `linux`, `macos`, `windows`

### Section 6: Install Instructions
* Specify install commands per platform:
  - **Linux / macOS / Windows**: Provide pre-built binary release download, `cargo install`, or package manager commands (`brew`, `pacman`, `scoop`, etc.).

### Section 7: Author & Confirmation
* **Are you the author?**: `Yes` (requires author contact email) or `No`.
* **Criteria confirmation**: Checkbox confirming submission criteria were read.
* **Cloudflare Turnstile verification**: Solved during submission.

---

## 3. Tool Preparation Checklist for RadioGlobe

Use this checklist to ensure the repository meets all standards before submitting:

### Codebase & Packaging
- [x] **Cargo.toml Metadata**:
  - Ensure `name`, `version`, `description`, `repository`, `license = "MIT"`, and `readme = "README.md"` are declared.
- [x] **CLI Flags**:
  - Support `radioglobe --help` / `-h` and `radioglobe --version` / `-V` without entering alternate screen mode.
- [x] **Pre-flight Dependency Check**:
  - Check whether `mpv` is present on `$PATH`. If missing, print a friendly notice instructing the user how to install it.
- [x] **Prebuilt Release Binaries**:
  - Ensure GitHub Actions release workflow uploads compiled binaries (`.tar.gz` for Linux/macOS, `.zip` for Windows) under a tagged release (e.g. `v0.1.0`).

### Visuals & Documentation
- [x] **Public Image URL**:
  - Ensure `assets/screenshot.png` is committed to GitHub and reachable publicly via GitHub raw URL.
- [x] **Clean README**:
  - Accurate installation instructions, keybindings table, and prerequisites (`mpv`, Nerd Fonts).
- [x] **Accurate Repository Links**:
  - Replace any placeholder links in [BUILDGUIDE.md](file:///home/Ganesh/Desktop/radio/BUILDGUIDE.md) and [README.md](file:///home/Ganesh/Desktop/radio/README.md) with `https://github.com/GaneshMystic/RadioGlobe`.

---

## 4. Ready-to-Copy Submission Payload for RadioGlobe

You can copy and paste the values below directly into the Terminal Trove submission form:

| Form Field | Suggested Value | Char Count |
| :--- | :--- | :--- |
| **Name** | `radioglobe` | 10 |
| **URL** | `github.com/GaneshMystic/RadioGlobe` | 35 |
| **Tagline** | `Interactive world map explorer and live radio streaming player for your terminal.` | 83 |
| **Source Code** | `https://github.com/GaneshMystic/RadioGlobe` | 41 |
| **Describe your tool** (`desc_1`) | `RadioGlobe is a keyboard-driven terminal radio player and interactive world map explorer. It renders an ASCII/Unicode Mercator map directly in your terminal, allowing you to discover and stream live internet radio stations across the globe.` | 240 / 400 |
| **Standout features** (`desc_2`) | `Interactive geospatial world map with smooth zooming and panning; seamless non-blocking background streaming powered by mpv; zero-flicker key event loop; instant station jump and favorites bookmarking.` | 205 / 400 |
| **What makes this different?** (`differentiator`) | `Unlike standard radio players that present stations as plain vertical lists, RadioGlobe treats radio as a spatial journey across an interactive vector map. It recalculates the nearest station as you pan around the globe.` | 224 / 500 |
| **Other notable features** (`desc_3`) | `Tab-toggleable compact status view and fullscreen explorer; live playback status indicator; graceful process management and terminal recovery.` | 145 / 400 |
| **Who is this for** (`desc_4`) | `Developers, terminal enthusiasts, and music lovers who want ambient world radio while working in the terminal.` | 110 / 300 |
| **Primary Language** | `rust` | - |
| **License** | `mit` | - |
| **Project Type** | `open_source` | - |
| **Preview PNG URL** | `https://raw.githubusercontent.com/GaneshMystic/RadioGlobe/main/assets/screenshot.png` | - |
| **Categories** | `tui`, `media`, `music-players`, `ratatui`, `cross-platform`, `linux`, `macos`, `windows` | - |
