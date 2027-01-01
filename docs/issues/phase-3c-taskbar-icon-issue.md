# Issue Report — Windows Taskbar Still Displays Old Tauri Icon on `v0.2.0`

> **Status**: Investigated (Pending User Decision — No Code Modified)  
> **Affected Release**: `v0.2.0` (upgrade over `v0.1.0` on Windows)  
> **Symptom**: After installing `UmaHowa 0.2.0`, the new custom icon renders correctly on `uma-howa.exe` (File Explorer), the Window Title Bar, and the System Tray, **but the Windows Taskbar still shows the old default Tauri icon**.

---

## 1. Investigation & Evidence

1. **Embedded Icon Assets Verified (`src-tauri/icons/`)**:
   - `src-tauri/icons/icon.ico` (`60,586` bytes) contains all **6 valid PNG frames** (`16×16`, `24×24`, `32×32`, `48×48`, `64×64`, `256×256` @ 32bpp), freshly generated from `icon-main.png`.
   - `src-tauri/icons/32x32.png` and `src-tauri/icons/128x128.png` are both verified to be the new green turf `H` icon.
   - `src-tauri/tauri.conf.json` properly lists `"icons/32x32.png"`, `"icons/128x128.png"`, `"icons/128x128@2x.png"`, `"icons/icon.icns"`, `"icons/icon.ico"`.
   - `uma-howa.exe` (`C:\Users\Ray\AppData\Local\UmaHowa\uma-howa.exe`, `12,803,072` bytes) and the Window Title Bar both display the new icon, proving the PE `RT_GROUP_ICON` resource and Tauri `default_window_icon` were compiled cleanly into `v0.2.0`.

2. **Start Menu Shortcut Verified**:
   - `C:\Users\Ray\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\UmaHowa.lnk` points to `C:\Users\Ray\AppData\Local\UmaHowa\uma-howa.exe` with `IconLocation: ,0` (reads icon index 0 from the `.exe`).

---

## 2. Root Cause

**Windows Shell Icon Cache (`explorer.exe`) Stale Entry from `v0.1.0`**:
- On Windows 10/11, the **Taskbar** caches app icons in `%LOCALAPPDATA%\Microsoft\Windows\Explorer\iconcache_*.db` keyed by the executable path (`C:\Users\Ray\AppData\Local\UmaHowa\uma-howa.exe`) and the Start Menu shortcut's `AppUserModelID` (`com.zns.uma-howa`).
- Because **`v0.1.0`** (which shipped with the **default Tauri icon**) was previously installed/run at the exact same path and `AppUserModelID`, `explorer.exe` cached the old Tauri icon.
- Upgrading in-place to `v0.2.0` overwrote `uma-howa.exe` and `UmaHowa.lnk`, which immediately updated the Window Title Bar (`WM_SETICON`) and System Tray, but Windows Explorer did **not** invalidate its Taskbar icon cache for `com.zns.uma-howa`.
- **Fresh-install impact**: On any machine that installs `v0.2.0` fresh (never ran `v0.1.0`), Windows will cache the new green `H` icon immediately on the Taskbar.

---

## 3. Candidate Remediation Options

### Option A — Local Windows Cache Flush (User Machine Only, Zero Code Change)
Reset Windows Explorer's icon cache on machines upgrading from `v0.1.0`:
- Run `ie4uinit.exe -show` (or restart `explorer.exe` after clearing `%LOCALAPPDATA%\Microsoft\Windows\Explorer\iconcache_*.db` / unpinning & re-pinning if pinned).

### Option B — Proactive Runtime & NSIS Fix (For All Future Upgrades)
1. **Runtime (`src-tauri/src/lib.rs` / `tray.rs`)**: Explicitly set `window.set_icon(Image::from_bytes(include_bytes!("../icons/128x128.png")))` on the `"main"` window at startup/recreation so Windows receives a fresh high-res `WM_SETICON(ICON_BIG)` handle directly instead of relying solely on the cached Shell shortcut icon.
2. **NSIS Installer Hook (Optional)**: Add a tiny NSIS post-install hook calling `System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'` (`SHCNE_ASSOCCHANGED`) so Windows Shell refreshes cached icons automatically whenever a new installer updates the app icon.
