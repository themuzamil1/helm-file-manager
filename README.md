<div align="center">
  <img src="packaging/icons/helm.png" alt="Helm icon: a white ship's wheel on black" width="128">
  <h1>Helm</h1>
  <p>A fast, native file manager for Windows. A community fork of <a href="https://github.com/neondeex/atlas-filemanager">Atlas File Manager</a>.</p>
</div>

Helm is a modified version of **Atlas 0.3.0**, first changed on 2026-12-14. Almost all of the code is the work of the Atlas contributors. Helm is not made, endorsed or supported by the Atlas team, so please report Helm problems [here](https://github.com/themuzamil1/helm-file-manager/issues), not to them.

> **Alpha software.** It moves and deletes real files. Try it on copies first and keep backups.

## What is different from Atlas 0.3.0

| Change | Why |
|---|---|
| **Keeps the right drive** | Opening a search result's folder in a new window could switch to another drive (`F:\clips` became `D:\clips`) and show an empty folder. |
| **Selects the file you clicked** | The new window or split opens with that file selected. |
| **Own name and icon** | Atlas's name and logo are not covered by its open-source licence. |
| **Hover cards your way** | Settings > Files > Hover cards: files only (default), files and folders, or off. The card also follows the pointer now; in Columns, Grid and List view it could show the previous item's name. |
| **Thin scrollbars** | A thin line at rest that widens when the pointer is on it. |
| **Details panel remembered** | The preview panel's Details section stays open after a restart (also in Settings > Files). |
| **Video and audio in the preview** | Press Play on a video or audio file in the preview panel; click the bar to jump. |
| **"Show only" filter** | Funnel button in the bottom bar: show only some kinds (Images, Videos…) or extensions (.md, .txt…). Folders stay visible. Works in every view. |
| **Search that shows you things** | In the search bar (Alt+W) the preview panel follows the highlighted result; chips filter to Folders, Files, Images, Videos, Audio or Documents; Hide clutter drops system, cache and backup folders. |
| **Video controls** | Click the video to play or pause; mute and volume are remembered. |
| **Your own sidebar sections** | Right-click a section title, or Settings > Layout > Sidebar sections: new section, rename, reorder, hide. |
| **Drag from Columns** | Press on a file name and move to drag it; Ctrl + press and move (or press after the name) draws a selection box. |
| **Fewer hints** | No window-frame hints; Settings > Files > Button hints turns the rest off. Recent folders can be removed one by one. |
| **No license menu** | Activate license and Atlas Premium are gone from the menu. |
| **No crash uploads** | "Send Crash Report" opens this repo's issue page and the report folder. Nothing is sent by itself. |
| **Own links** | Source, releases and website links point here. |

For the full feature list, see the [Atlas README](https://github.com/neondeex/atlas-filemanager#features).

## Install

1. Download **Helm-…-windows-x64.zip** from the [latest release](https://github.com/themuzamil1/helm-file-manager/releases/latest).
2. Right-click it > **Extract All**, open the folder and double-click **Install Helm**.
3. If Windows says "Windows protected your PC", click **More info** > **Run anyway** (Helm is not signed with a paid certificate).

Helm installs for your user only (no admin rights), adds itself to the Start menu and the desktop, and can be removed from Settings > Apps.

## Build it on Windows

To build Helm yourself instead:

1. Install [Rust](https://rustup.rs/), the [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the Windows SDK, and LLVM (`winget install LLVM.LLVM`).
2. Run:

```powershell
git clone https://github.com/themuzamil1/helm-file-manager.git
cd helm-file-manager
powershell -ExecutionPolicy Bypass -File scripts\build-helm.ps1
```

3. Open `dist\Helm\helm.exe`.

The first build takes about 15 minutes and needs about 5 GB of free space. Helm keeps its settings in `dist\Helm\data`, so it does not touch an installed Atlas. Cloud drives also need [`rclone.exe`](https://rclone.org/downloads/) next to `helm.exe`.

The script builds the Free edition, with the same limits as Atlas from the Microsoft Store. See [Build editions](docs/build-editions.md) for the other option. "Get Premium" in the app sells an Atlas licence, and that money goes to the Atlas team.

Linux code is still here, but Helm has only been tried on Windows.

## Help make it better

1. Fork this repo, or ask to be added as a collaborator.
2. Make a branch from `helm`, change something, and test it.
3. Open a pull request into **`helm`** on this repo. GitHub may suggest the original Atlas repo as the target, so check that first.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks to run and [ARCHITECTURE.md](ARCHITECTURE.md) for how the code is organised.

**Good first tasks**
- Change "Atlas" to "Helm" in the other languages (`crates/atlas-ui/locales/`). Only English is done.
- Test copy, move, delete and undo, and report what breaks.

**Branches:** `helm` is our version. `main` is an untouched copy of Atlas, used to bring in its updates.

## License

[GNU AGPL v3.0 or later](LICENSE), the same as Atlas. If you share a changed version, you must share its source under the same licence.

The Atlas name, logo and some original artwork are **not** covered by that licence; see [NOTICE](NOTICE). Helm's builds use its own artwork instead (`scripts/make-helm-art.py`); the original files remain in this fork's history.
