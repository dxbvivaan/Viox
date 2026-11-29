# Project Blaze

**Project Blaze** is an ultra-lightweight, blazingly fast desktop web browser built with **Rust** and **Tauri v2**. By wrapping the operating system's native webview engine (**WKWebView** on macOS and **WebView2** on Windows), Project Blaze stays **under 10 MB**, boots instantaneously, and uses minimal RAM—with zero Chromium or Node.js runtime bloat.

---

## Key Features

- **Sub-10 MB Footprint & Instant Boot:** Compiled with LTO and size optimization (`opt-level = "z"`, `strip = true`), with pure HTML/CSS/Vanilla JS browser chrome.
- **Native Multi-Tab Webviews:** Each tab runs in an isolated native OS child webview via Tauri v2's multi-webview API.
- **Unified Search & URL Bar:** Enter any URL directly or type a query to search with **DuckDuckGo**.
- **Built-in Ad/Tracker & Cookie Banner Blocker:** Injects a lightweight initialization script into every tab to block common ad/tracker endpoints and strip intrusive cookie consent overlays.
- **1-Click Reader Mode:** Strips page clutter and stylesheets to render clean, distraction-free typography.
- **Ephemeral Mode & Local Bookmarks:** Avoids persisting browsing history or cache to disk unless you explicitly star a page to save it in `bookmarks.json`.
- **Command Palette (`Cmd/Ctrl + K`):** Jump between open tabs, open saved bookmarks, or search DuckDuckGo from anywhere.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Cmd/Ctrl + T` | Open a new tab |
| `Cmd/Ctrl + W` | Close the active tab |
| `Cmd/Ctrl + L` | Focus the address / search bar |
| `Cmd/Ctrl + R` | Reload the active tab |
| `Cmd/Ctrl + Shift + R` | Toggle Reader Mode |
| `Cmd/Ctrl + K` | Open / close the Command Palette |

---

## Broad OS Compatibility & Downloads

Download the latest release from the [GitHub Releases](../../releases) page:

- **macOS (Universal — Apple Silicon M1/M2/M3/M4 & Intel):** `Project-Blaze-macOS.dmg`
  - Supports **macOS 10.15 (Catalina)** and all newer macOS versions.
- **Windows x64:** `Project-Blaze-win-x64.exe`, `Project-Blaze-win-x64.msi`, or portable `Project-Blaze-win-x64.zip`
- **Windows ARM64:** `Project-Blaze-win-arm64.exe`, `Project-Blaze-win-arm64.msi`, or portable `Project-Blaze-win-arm64.zip`
  - Configured with `embedBootstrapper` for WebView2 so it works out-of-the-box across **Windows 7, 8.1, 10, and 11**, even on systems without Edge WebView2 pre-installed.

### macOS Gatekeeper Note (Unsigned Builds)

Because open-source builds are not notarized with an Apple Developer ID, macOS Gatekeeper may show *"Project Blaze is damaged and can't be opened"* or *"unidentified developer"* on first launch. To allow it:

1. Drag **Project Blaze.app** into `/Applications`.
2. Run the following command in Terminal:
   ```bash
   xattr -cr "/Applications/Project Blaze.app"
   ```
3. Launch **Project Blaze** normally.

---

## Building from Source

### Prerequisites
- [Rust](https://rustup.rs/) (stable)
- Node.js (for `@tauri-apps/cli` build tooling only; not used at runtime)
- Platform dependencies: Xcode Command Line Tools (macOS) or Visual Studio C++ Build Tools (Windows)

### Run & Bundle
```bash
# Run in development mode
npx @tauri-apps/cli dev

# Build optimized release binary & installer
npx @tauri-apps/cli build
```
