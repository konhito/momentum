# Momentum

> A private desktop time-blocking system for doing the next right thing.

<p align="center">
  <img src="icon.svg" width="112" alt="Momentum icon" />
</p>

**Momentum is a deliberately small Windows app for planning today, tomorrow, your week, and your month—without an account, browser tab, cloud backend, or productivity theatre.**

![Tauri](https://img.shields.io/badge/Desktop-Tauri-FFC131?logo=tauri&logoColor=111)
![Local first](https://img.shields.io/badge/Data-local--only-211c17)
![Windows](https://img.shields.io/badge/Platform-Windows-0078D4?logo=windows)

## Why it exists

Most planners let you collect tasks. Momentum asks a more useful question:

> **What will you do in this hour?**

It keeps the day visible from 06:00 to 23:00, protects gym/work/deep-work anchors, leaves breathing room, and makes it easy to move a block instead of pretending it never happened.

<p align="center">
  <img src="https://media.giphy.com/media/g0yitbeISWrw6HRDgr/giphy.gif" width="340" alt="Procrastinating to-do list meme" />
</p>

## The loop

| Layer | What it does |
| --- | --- |
| **Today** | Hourly board, exact tasks, completion, skip, move, and a minimum viable day. |
| **Tomorrow** | Plan the next day before sleep, while reality is still fresh. |
| **Week** | Pick up to five outcomes and review what really happened. |
| **Month** | Set one outcome and milestones for career, body, freelance, and personal life. |

## Built to stay out of your way

- Runs locally as a compact Tauri Windows app—no Electron/Chromium bundle.
- No sign-in, telemetry, sync, analytics, ads, notifications, or network requirement.
- Starts hidden in the system tray when Windows starts.
- Double-click the tray icon to open it; closing the window hides it.
- Use **Quit Momentum** in the tray menu to fully exit and release memory.
- Your planning data stays on this device.

## Install

Download and run the Windows installer from the repository releases.

After installation, Momentum opens from the tray. You never need to start a development server.

## Build from source

Requirements: Windows, Node.js, Rust, and WebView2 (included with current Windows versions).

```powershell
npm.cmd install
npm.cmd run tauri:build
```

The installer is created under:

```text
src-tauri\target\release\bundle\nsis\Momentum_0.1.0_x64-setup.exe
```

## Principles

1. **Plan reality, not fantasy.**
2. **One evening growth focus.** Build, AI, LLD, or DSA—not all four.
3. **Move missed work.** Do not hide it.
4. **A minimum day counts.** Return tomorrow.

---

Made for showing up again.
