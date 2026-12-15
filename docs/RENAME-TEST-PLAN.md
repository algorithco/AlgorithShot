# Rename test plan: AlgorithShot → Doty

Manual checklist for clean VMs. The rename must preserve screenshots,
library, settings and a single installed app on every platform.

> LEGACY(rename-to-doty): test builds use a temporary higher version
> (e.g. `0.3.1`) that is **never committed**. Signed-feed tests (true
> in-app updater runs) need a maintainer-signed renamed release; the
> flag-driven installer runs below approximate updater mode locally.

## 0. Build the renamed test artifacts (Windows workstation)

1. On the `rename/doty` branch, temporarily set version `0.3.1` in
   `desktop/package.json`, `desktop/src-tauri/Cargo.toml` and
   `desktop/src-tauri/tauri.conf.json`; sync lockfiles with
   `pnpm.cmd install` and `cargo check --manifest-path desktop/src-tauri/Cargo.toml`.
2. `pnpm.cmd desktop:build:local` → `desktop/src-tauri/target/local/release/doty.exe`.
3. `pnpm.cmd release:build:unsigned` → NSIS installer `Doty_0.3.1_x64-setup.exe`
   under `desktop/.local/release/0.3.1/windows-x86_64/`.
4. Revert the version edits (`git checkout --` the three files + lockfiles).
5. Download the real signed `v0.3.0` installers/packages from the
   `algorithco/AlgorithShot` GitHub releases (verify with `SHA256SUMS.txt`).
6. Snapshot each VM before installing anything.

## 1. Common baseline (every OS, before upgrading)

1. Install the real 0.3.0 build. Launch, finish setup (hotkey `Ctrl+Shift+A`).
2. Create data: region + window + full-screen captures; edit one capture
   (crop) and save; pin one; favorite one; rename one; record a short
   Windows video; search the library by a word from inside a screenshot.
3. Settings: set language ≠ system, change one hotkey, enable
   **launch at login**, leave the other defaults.
4. Quit the windows but leave the app in the tray (Windows/Linux) —
   variant B (below) closes it completely instead.
5. Record evidence: recursive file list + hashes of the default pictures
   folder (`Pictures\AlgorithShot`), screenshots of the Apps/Settings
   entries, and exports of the OS registration state:
   - Windows: `reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Run"`,
     `reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\AlgorithShot"`,
     `reg query "Software\Algorithco\AlgorithShot"` (via `reg query HKCU\Software\Algorithco\AlgorithShot`)
   - macOS: `ls /Applications`, `ls ~/Library/LaunchAgents`
   - Linux: `dpkg -l | grep -i shot` / `rpm -qa | grep -i shot`,
     `ls ~/.config/autostart`, `ls -l ~/Pictures`

## 2. Windows — updater mode (passive/silent `/UPDATE`)

Approximation flags parsed by the template: `/P` passive, `/UPDATE`,
`/S` silent, `/NS` no shortcuts.

| Case | Setup | Run |
|---|---|---|
| 2.1 | Baseline, app **running in tray** | `Doty_0.3.1_x64-setup.exe /P /UPDATE` |
| 2.2 | Baseline, app **closed** | `Doty_0.3.1_x64-setup.exe /P /UPDATE` |
| 2.3 | 0.3.0 installed to a **custom dir** (directory page), app closed | `/P /UPDATE` |
| 2.4 | Autostart **off** variant of 2.1 | `/P /UPDATE` |
| 2.5 | True updater path (maintainer-signed renamed release feed) | In-app **Update now** from 0.3.0 |

Verify for every case:

- [ ] Installer completes without hanging (old app closed by prompt in
      interactive-equivalent flows; silent/passive kills it).
- [ ] Exactly **one** entry in Settings → Apps: **Doty**. No `AlgorithShot` entry
      (`reg query ...\Uninstall\AlgorithShot` returns *ERROR*).
- [ ] Exactly one Start-menu shortcut `Doty.lnk` → `doty.exe`; no
      `AlgorithShot.lnk` (Start menu or Desktop) remains.
- [ ] Install folder contains `doty.exe` + `uninstall.exe`; **no**
      `algorithco-shot.exe`. Custom-dir case (2.3): Doty installed into the
      *same* custom folder.
- [ ] `HKCU\...\Run`: value `Doty` present iff autostart was on (2.4: absent);
      **no** `AlgorithShot` value either way.
- [ ] Launch Doty: library shows all baseline screenshots; OCR search by
      inside-text still works; edited capture still offers *Revert*; 
      favorites, languages, hotkeys and folder setting preserved;
      pictures folder hashes identical to §1 step 5; new capture lands in
      the same folder as before.
- [ ] Tray shows one Doty icon; launching again focuses the same instance.
- [ ] Recordings folder intact and reachable.

## 3. Windows — manual installer mode (interactive)

Repeat 2.1 (running in tray) and 2.2 (closed), plus:

| Case | Setup | Run |
|---|---|---|
| 3.1 | Baseline default dir, app running | Double-click installer (interactive), accept defaults |
| 3.2 | Baseline **custom dir**, app closed | Interactive; change the directory page to a *new* custom folder |
| 3.3 | Baseline default dir | Interactive; keep the suggested directory |

Verify the §2 list, plus:

- [ ] 3.1: close-old-app prompt appears and Doty replaces AlgorithShot
      (no maintenance-page confusion, no duplicate Apps entry).
- [ ] 3.2: Doty installs to the newly chosen folder; legacy install is
      still removed; data preserved.
- [ ] 3.3: suggested directory is the *previous* AlgorithShot folder.

## 4. Windows — failure injection (must never block the install)

| Case | Sabotage after baseline | Expected |
|---|---|---|
| 4.1 | Rename old `uninstall.exe` → `uninstall.exe.bak` in the install folder | Install completes; log/details show the legacy removal was skipped; Doty works; stale `AlgorithShot.lnk`/registry keys cleaned by post-install hook |
| 4.2 | Delete old `algorithco-shot.exe` only (keys remain) | Install completes and works |
| 4.3 | Delete the whole legacy `HKCU\Software\Algorithco\AlgorithShot` key (uninstall key remains) | Install completes and works |

## 5. Windows — fresh install (no legacy state)

1. Clean VM, install renamed build only.
2. [ ] One Apps entry (Doty), shortcuts point to `doty.exe`.
3. [ ] First capture creates `Pictures\Doty`; `settings.json` keeps
       `saveDir` empty (implicit default).
4. [ ] Uninstall (with and without *Remove settings and the library index*):
       screenshots in `Pictures\Doty` survive byte-for-byte.

## 6. macOS

6.1 Manual DMG path:

1. Install signed 0.3.0 `AlgorithShot.app`; baseline per §1 (incl. login item).
2. Open renamed DMG, drag **Doty.app** to `/Applications`.
3. [ ] Doty launches; same library/settings/screenshots (bundle ID unchanged).
4. [ ] Screen Recording / Accessibility: record whether the old grants carry
       over or macOS re-prompts (new bundle path); capture + snapping work
       after granting.
5. [ ] Login Items shows Doty after first launch (autostart migration);
       the old `AlgorithShot` login item/plist is gone.
6. [ ] Old `AlgorithShot.app` still exists as a separate copy (documented
       updater/manual behaviour). Remove it manually → data intact.

6.2 Updater path (maintainer-signed renamed feed):

1. From 0.3.0, **Update now** to the renamed release.
2. [ ] Still exactly one app bundle, at the `AlgorithShot.app` path, whose
       `Contents/MacOS/` contains `doty`; Finder shows the name **Doty**.
3. [ ] Auto-restart after update may fail (old binary path); reopening
       manually works and shows the new version.
4. [ ] Library/settings/screenshots preserved; permissions state recorded;
       login item migrated to Doty after first launch.

## 7. Linux (deb)

1. Ubuntu VM (X11 session), install 0.3.0 `.deb`; baseline per §1.
2. `dpkg -i Doty_0.3.1_amd64.deb` (and the `apt` equivalent).
3. [ ] `dpkg -l | grep -i shot` → `algorith-shot` **gone**, `doty` present
       (conflicts+replaces). `dpkg-deb -f <new.deb> Package` prints `doty`.
4. [ ] `dpkg-deb -c <new.deb>` lists `/usr/bin/doty` **and**
       `/usr/bin/algorithco-shot` (compat wrapper, executable).
5. [ ] `/usr/share/applications/Doty.desktop` exists; `AlgorithShot.desktop` gone.
6. [ ] Legacy binding still works: `algorithco-shot --capture` opens Doty
       capture (wrapper execs `doty`). New binding uses `doty --capture`.
7. [ ] Autostart: `~/.config/autostart/Doty.desktop` present (if enabled),
       `AlgorithShot.desktop` absent; reboot/login launches Doty once.
8. [ ] Library/settings/screenshots preserved; new captures keep the old folder.

## 8. Linux (rpm)

1. Fedora/RHEL VM, install 0.3.0 `.rpm`; baseline per §1.
2. `dnf install ./Doty-0.3.1-1.x86_64.rpm` (or `rpm -Uvh`).
3. [ ] `rpm -q algorith-shot` → not installed (obsoleted); `rpm -q doty` present.
4. [ ] `rpm -ql doty` lists `/usr/bin/doty` and `/usr/bin/algorithco-shot`.
5. [ ] Functional checks identical to §7.6–7.8.

## 9. Linux AppImage self-update

1. Run the 0.3.0 AppImage from a fixed path; baseline per §1.
2. Update via the signed feed (maintainer build), or replace the file at
   the same path with the renamed AppImage.
3. [ ] App still launches from the same path (updater replaces in place);
       internal name/version shows Doty.
4. [ ] Autostart entry updated to the current path after launch; data intact.

Wayland addendum: portal screenshot + GlobalShortcuts binding created with
`algorithco-shot --capture` (pre-rename) still fires via the wrapper on
deb/rpm; a fresh binding uses `doty --capture`.

## 10. Rollback sanity

1. Uninstall the renamed build (screenshots must survive on all OSes).
2. Reinstall real 0.3.0: it reads the preserved legacy folder/settings.
   Note: captures made *only* under a fresh `Pictures\Doty` default are not
   indexed by 0.3.0 until that folder is chosen in its Settings — expected,
   documented limitation of rolling back across the rename.
