<a href="https://zetasoft.fr/"><img src="assets/zetasoft-96.png" width="48" height="48" align="right" alt="zetaSoft, zetasoft.fr"></a>

# RSC · Rust Serial Console

**A desktop serial console for boards, sensors and modems: several ports at once, profiles, curves and a full terminal mode.**

[![CI](https://github.com/zetaSoftTeam/rsc/actions/workflows/ci.yml/badge.svg)](https://github.com/zetaSoftTeam/rsc/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zetaSoftTeam/rsc)](https://github.com/zetaSoftTeam/rsc/releases/latest)
![Licence: EPL-2.0](https://img.shields.io/badge/licence-EPL--2.0-blue)
![Windows, macOS, Linux](https://img.shields.io/badge/platforms-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-informational)

![RSC showing a board's start-up log in colour, a line sent and its answer](docs/screenshots/console-dark.png)

RSC is a desktop serial terminal for Windows, macOS and Linux. Pick a port, read what the device sends, send it lines or files, watch its readings as curves, or use it as a full terminal. Several ports at once, nothing to set up to begin.

## Download

Take the archive of your system from the [latest release](https://github.com/zetaSoftTeam/rsc/releases/latest):

| System | Archive | Then |
|---|---|---|
| Windows, x86-64 | `rsc-<version>-windows-x86_64.zip` | extract it and run `rsc.exe` |
| macOS, Apple silicon | `rsc-<version>-macos-arm64.zip` | extract it and move `RSC.app` to Applications |
| Linux, x86-64 | `rsc-<version>-linux-x86_64.tar.gz` | extract it and run `./install.sh`: RSC is in your menus |
| Linux, arm64 (Raspberry Pi OS 64-bit) | `rsc-<version>-linux-arm64.tar.gz` | the same |

RSC's executables are not signed with a paid certificate: the first time, Windows SmartScreen or [macOS](https://support.apple.com/guide/mac-help/mh40616/mac) may say their publisher is unknown. Each release publishes the SHA-256 of its archives (`SHA256SUMS.txt`) and an attestation that they were built here, from the tagged sources: `gh attestation verify <archive> --repo zetaSoftTeam/rsc`.

Under Linux, serial ports belong to a group: `sudo usermod -aG dialout $USER` (`uucp` on Arch), then log out and in again.

## Build from source

With [Rust](https://rustup.rs) 1.100 or later:

| System | Command | Result |
|---|---|---|
| Windows | `.\build.ps1 -Install` | RSC installed for you, in the Start menu |
| macOS | `./build.sh` | `build/macos/RSC.app` |
| Linux | `./build.sh --install` | RSC installed for you, in your menus |

## Getting started

1. Plug the device in, pick it in the first list of the bar, set the baud rate, then **Connect**. What the device sends shows in the console.
2. Type a line at the bottom, then Enter; the up and down arrows bring back the lines already sent.
3. For other settings, click the **General profile** pill in the bar: create a profile from it, and give it to the device with **Name this device…**. RSC finds the device again on any port, with its profile.

## Features

- **Several ports at once**, one per tab; a USB device you name is found again on any port.
- **A console** in colour or in hexadecimal, with timestamps, copy, export and a log written as it goes.
- **A plot** of the readings a device writes (`temp=21.5 hum=40`, the Arduino plotter's format): curves in one or two charts, exported as CSV.
- **A full terminal mode**: shells, vi, menus, 256 and direct colours, line drawing.
- **A library of profiles**, each with all its link and display values.
- **Keyboard and screen readers**: checked against WCAG 2.2 AA by automated tests.
- **French or English**, light or dark.
- **The network for updates only**: at each start, and when you click **Check for updates** in About, RSC sends one request to GitHub for its latest version. A switch in About turns the check at start off. Nothing else goes out.
- **No `unsafe`** in RSC's own code.

| The plot of the readings, in two charts | The terminal mode: a device's menu |
|---|---|
| ![The curves temp, hum and wind in two charts under the console](docs/screenshots/curves.png) | ![A device's setup menu in a frame, a line chosen, a strip of colours](docs/screenshots/terminal.png) |
| **The profile pill: a profile per device** | **The light theme** |
| ![The profile menu open on Board 3: General, ESP32 921600, GPS 9600, a new profile](docs/screenshots/profile-menu.png) | ![The console in the light theme](docs/screenshots/console-light.png) |

## Why RSC

RSC started from what PuTTY does for a serial port, the session written to a file included, and is built around boards that come and go:

- a port that goes away closes nothing: the tab says so and, by default, opens it again as soon as the device is back;
- a profile is one click away, on the pill of the bar; a named device takes its profile on any port;
- the log of a session starts and stops with one button, written as it goes.

It adds ideas of its own: several ports at once, one per tab; a plot of the readings a device writes, in the Arduino plotter's format, under the console; a console in hexadecimal, with a minimap; and a full terminal mode, its screen checked against tmux's on six recorded programs (bash, vi, less, nano, a menu, 256 colours).

## Documentation

- [User guide](docs/guide.md): the window, the terminal mode, profiles and settings, the settings file, security.
- [Development](docs/development.md): building, tests, measurements, releases, the files, dependencies and licences.
- [Contributing](CONTRIBUTING.md): the rules of the code, and the gate to pass before a commit.
- [Security policy](SECURITY.md): the versions followed, and how to report a vulnerability in private.

Something does not work? [Open an issue](https://github.com/zetaSoftTeam/rsc/issues/new/choose), with RSC's version, your system and the device. A vulnerability goes through the security policy instead.

## Platforms

| Platform | State |
|---|---|
| Windows 11, x86-64 | tested: test suite, the real window, real devices |
| Linux x86-64 | tested: test suite, the real window; under WSL, install `libxkbcommon-x11` (`libxkbcommon-x11-0` on Debian and Ubuntu): without it, [a defect of WSL's display](https://github.com/microsoft/wslg/issues/1386) can close the window as it starts |
| macOS, Apple silicon | test suite; `RSC.app` built and started |
| Linux arm64 | built, never run |

## Licence

RSC © 2026 Jean-François Erdelyi, under the [Eclipse Public License 2.0](LICENSE). The licences of the components it is made of are in RSC itself (Settings, About) and in each archive. zetaSoft's logo, in RSC's window, in About and at the top of this page, is not covered by that licence: it belongs to Jean-François Erdelyi EI.
