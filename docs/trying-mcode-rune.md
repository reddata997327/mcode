# Trying MCode (Rune)

**MCode (Rune)** is the native desktop client for macOS, Windows, and Linux (`apps/desktop`) built on Rune. You can keep the `dev` build installed for daily work and install pull-request builds side by side whenever you want to test a change.

## 1. Install the `dev` build

1. Download the `dev` package for your platform (full target table in [docs/releasing.md](releasing.md)):
   - **macOS (Apple Silicon):** [`MCode (Rune).dmg`](https://anoma.ly/release/mcode/desktop-rune/dev/macos-arm64-dmg) (drag **MCode (Rune).app** into `/Applications`).
   - **macOS (Intel):** [`MCode (Rune).dmg`](https://anoma.ly/release/mcode/desktop-rune/dev/macos-x64-dmg).
   - **Windows (x64 / arm64):** [x64 setup](https://anoma.ly/release/mcode/desktop-rune/dev/windows-x64-setup) · [arm64 setup](https://anoma.ly/release/mcode/desktop-rune/dev/windows-arm64-setup).
   - **Linux (x64 / arm64):** [x64 AppImage](https://anoma.ly/release/mcode/desktop-rune/dev/linux-x64-appimage) · [x64 DEB](https://anoma.ly/release/mcode/desktop-rune/dev/linux-x64-deb) · [x64 RPM](https://anoma.ly/release/mcode/desktop-rune/dev/linux-x64-rpm) · [arm64 AppImage](https://anoma.ly/release/mcode/desktop-rune/dev/linux-arm64-appimage) · [arm64 DEB](https://anoma.ly/release/mcode/desktop-rune/dev/linux-arm64-deb) · [arm64 RPM](https://anoma.ly/release/mcode/desktop-rune/dev/linux-arm64-rpm) (set `chmod +x` on AppImage files before launching).
2. Open **MCode (Rune)**. On launch it discovers an existing local MCode service in `service.json` or starts `mcode serve --service` automatically (from its bundled `mcode-cli` or your installed `mcode` CLI), matching official MCode Desktop.

   **Sharing the background service with the CLI:** Desktop and the terminal `mcode` CLI share one background daemon registered at `<XDG_STATE_HOME or ~/.local/state>/mcode/service.json`. Packaged builds copy their bundled `mcode-cli` to `<app data>/cli/<version>-<arch>/` so a running daemon never locks the app install folder during updates, and (outside the `beta` channel) require an exact version match with that bundled CLI. When the desktop app and your `PATH` CLI are on the same version, both reuse one server; when their versions differ (such as a `dev` desktop build alongside a `latest` CLI), whichever starts next replaces the registered daemon (handing off persistent terminals) rather than talking to a mismatched server.

On macOS and Windows, the `dev` app checks `https://anoma.ly/release` 10 seconds after launch and once an hour. When a new `dev` build is published (checked every six hours when app files changed, publishing all 18 targets), the app downloads and verifies the update in the background and switches to it on your next restart; Linux uses manual downloads. Opening the browser pane (`⌃⌘B` on macOS, `Ctrl+Alt+B` on Windows/Linux) downloads the Browser Engine sidecar from `https://anoma.ly/release` without GitHub sign-in (where published). The app also fetches it on its own once it has been idle for 30 seconds (throttled, and resumed if cut short), so the pane usually opens without a wait. Turn that off in **Settings › Download browser in the background**.

## 2. Try a pull request side by side

Every open pull request in `reddata997327/mcode` that touches the desktop app posts a comment with links to a macOS Apple Silicon `.dmg` (`MCode-Rune-PR-<N>-macos-arm64.dmg`) and unsigned Windows setups (`MCode-Rune-PR-<N>-windows-x64-setup.exe`, `MCode-Rune-PR-<N>-windows-arm64-setup.exe`).

### macOS

1. Download the `.dmg` from the PR comment, drag **`MCode (Rune) · <branch>.app`** to `/Applications`, and run `xattr -cr "/Applications/MCode (Rune) · <branch>.app"` once before first open (PR builds are ad-hoc signed).
2. Look for the `#<N>` badge on its Dock icon and the branch name in its title. Each PR build has its own bundle ID (`anomaly.mcode-rune.pr.<N>`) and does not auto-update, so your `/Applications/MCode (Rune).app` from `dev` stays untouched.
3. Switch between **`MCode (Rune)`** and **`MCode (Rune) · <branch>`** with `⌘Tab` or the Dock. Both apps talk to the same local MCode server, so you can compare the same session in both builds.
4. Drag **`MCode (Rune) · <branch>.app`** to the Trash when you finish testing.

### Windows

1. Download the x64 or arm64 setup from the PR comment and run it (SmartScreen prompts once for unsigned PR builds: choose **More info**, then **Run anyway**).
2. It installs side by side as **`MCode (Rune) · <branch>`** with its own app identity and does not replace your `dev` install. Uninstall it from **Installed apps** when finished.

GitHub Actions deletes the hosted PR build automatically as soon as the PR merges or closes.

## 3. Send feedback with Scrawl (macOS)

Scrawl records your screen, voice, cursor clicks, and drawn marks into a bundle an agent or teammate can act on right away.

1. Install Scrawl once from [scrawl.kitlangton.com](https://scrawl.kitlangton.com) or with Homebrew:
   ```sh
   brew install --cask kitlangton/tap/scrawl
   ```
2. Focus the **MCode (Rune)** window you are testing and press `⌥⇧S` to start recording (or hold `⌥⇧S` to pick a single window).
3. Show the issue, draw on the part that looks wrong, explain what you expected out loud, and press `⌥⇧S` again to finish.
4. From Scrawl's review window, copy the capture or export an `.mp4`, then paste it on the PR thread or attach it to a GitHub issue with the PR number (shown on the Dock icon badge).
