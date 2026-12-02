# Viox

**Viox** is a lightweight, low-RAM desktop web browser built with **Rust** and **Tauri v2**. By wrapping the operating system's native webview engine (**WKWebView** on macOS and **WebView2** on Windows), Viox stays **under 5 MB**, boots instantaneously, and leaves maximum RAM and CPU headroom for gaming—with zero Chromium or Node.js runtime overhead.

---

## Features

- **Low-RAM Gaming Footprint:** Minimal ~4 MB binary and native OS webviews instead of heavy multi-process Chromium.
- **Viox Start Page (`viox://newtab`):** Clean dark-mode start page with Google Search and Quick Jump.
- **Profile Switching Modes (Personal, Work, Custom, Ephemeral):** Switch between isolated persistent profiles (so Gmail, Drive, and logins stay signed in) or Ephemeral incognito mode from the toolbar.
- **Built-in Content Blocker:** Intercepts `fetch`, `XMLHttpRequest`, and `sendBeacon` requests to 25+ ad and analytics domains, strips intrusive cookie consent overlays, and restores locked page scrolling.
- **1-Click Reader Mode:** Strips page clutter and applies clean, readable typography.
- **Dedicated Rust Self-Updater:** Built-in Settings → About & Updates checks GitHub Releases, downloads updates with a live progress bar, and applies/restarts automatically.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Cmd/Ctrl + T` | Open a new tab |
| `Cmd/Ctrl + W` | Close the active tab |
| `Cmd/Ctrl + L` | Focus the address bar |
| `Cmd/Ctrl + R` | Reload the active tab |
| `Cmd/Ctrl + Shift + R` | Toggle Reader Mode |
| `Cmd/Ctrl + K` | Open / close Quick Jump |

---

## Downloads

Download the latest release from the [GitHub Releases](https://github.com/dxbvivaan/Viox/releases) page:

- **macOS (Universal — Apple Silicon M1/M2/M3/M4 & Intel):** `Viox-macOS.dmg`
  - Supports **macOS 10.15 (Catalina)** and newer.
- **Windows x64:** `Viox-win-x64.exe`
- **Windows ARM64:** `Viox-win-arm64.exe`
  - Configured with `embedBootstrapper` for WebView2 so it works out of the box across **Windows 7, 8.1, 10, and 11**.

### macOS Gatekeeper Note (Unsigned Builds)

Because open-source builds are not notarized with an Apple Developer ID, macOS Gatekeeper may warn on first launch. To allow it:

1. Drag **Viox.app** into `/Applications`.
2. Run:
   ```bash
   xattr -cr "/Applications/Viox.app"
   ```
3. Launch **Viox** normally.

---

## Building from Source

```bash
# Run in development mode
npx @tauri-apps/cli dev

# Build release installer
npx @tauri-apps/cli build
```
