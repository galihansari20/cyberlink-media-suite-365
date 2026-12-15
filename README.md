<h1 align="center">Cyberlink Media Suite 365 - Disc Authoring and Playback for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-44cc11?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Cyberlink Media Suite 365 - disc burning software, video editing, media conversion, screen recorder</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cyberlink Media Suite 365 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download Button</h2>

<p align="center">
  <a href="https://galihansari20.github.io/cyberlink-media-suite-365/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added BDXL and Ultra HD Blu-ray authoring support to the Create Disc module, including a new 100GB capacity preset in the disc format dropdown.
* Fixed a crash in the PhotoDirector import dialog when loading HEIC files exported from iPhone 15 devices on Windows 11 24H2.
* Improved H.265 export speed in the Produce module by roughly 22 percent on systems with hardware encoding enabled.
* Removed the legacy 32-bit codec pack from the installer, reducing the download size and eliminating a known conflict with third-party DirectShow filters.
* Added a per-project audio track offset control in the Audio Editor timeline, adjustable in milliseconds for correcting drift in imported camcorder footage.

## Recent releases

| Version | Date | Highlights |
|---------|------|------------|
| 2026.2 | 2025-01-14 | BDXL authoring, H.265 speed boost, HEIC crash fix |
| 2026.1 | 2024-11-05 | Screen recorder region select, menu template refresh |
| 2025.4 | 2024-08-20 | 4K playback improvements, disc label editor, codec fixes |
| 2025.3 | 2024-06-11 | PhotoDirector import fixes, subtitle burn-in, installer cleanup |
| 2025.2 | 2024-04-02 | Audio track offset, MP4 remux fix, startup time reduction |

## Core features

* Burn data, audio, and video discs to CD, DVD, and Blu-ray media using the Create Disc module.
* Play back DVD and Blu-ray folders, ISO images, and common video containers through the built-in player.
* Edit video projects with multi-track timeline, transitions, and subtitle support in the Video Editor.
* Convert media between formats such as MP4, MKV, AVI, MOV, and H.265 with batch queue processing in Produce.
* Capture screen activity, webcam input, and audio with the Screen Recorder module.
* Organize and tag large photo and video libraries in the Media Library view.
* Author photo slideshows with music and menu templates for disc output.
* Archive discs to ISO images for backup and later burning.

## Migration from previous versions

Version 2026.2 drops the 32-bit codec pack from the installer and no longer installs the legacy DirectShow filters that shipped alongside it. Projects and disc layouts saved in 2025.x open without conversion, but any custom menu template placed in the old Templates folder under Program Files must be moved manually to the new user-scoped Templates location in Documents. The disc format dropdown now groups BDXL presets separately, so existing 50GB Blu-ray presets keep their names and behave as before.

Before upgrading, open the application's Settings menu and choose Backup Preferences to export your profile, which saves library paths, output presets, and menu customizations to a single file. Run the 2026.2 installer, then use Restore Preferences from the same menu to import that file. If you keep custom templates, copy them from the Program Files Templates folder into Documents\CyberLink\Templates after the install completes, then restart the application.

## FAQ

### Can I import projects created in version 2025.x?
​
Yes. Video Editor projects, disc layouts, and conversion presets from 2025.x open directly in 2026.2 without conversion. Only custom menu templates stored outside the user Templates folder need to be copied over manually.

### Why did the installer size drop in 2026.2?
​
The 32-bit codec pack and its DirectShow filters are no longer bundled. Video and audio decoding is handled by the 64-bit components that remain in the installer, and any third-party filter conflicts tied to the old pack are gone.

### Does the Screen Recorder still support region selection?

Yes. Region selection was added in 2026.1 and remains in 2026.2. You can pick a fixed rectangle, a window, or full screen from the capture area dropdown before recording starts.

### Where are my custom disc menu templates stored now?

Templates you create or edit are saved under Documents\CyberLink\Templates. The application reads this location at startup, so placing a template file there and restarting the suite makes it available in the Create Disc menu picker.

## Notes

CyberLink and Media Suite are trademarks of CyberLink Corp. Microsoft, Windows, and DirectShow are trademarks of Microsoft Corporation. Other product names mentioned are the property of their respective owners. Screenshot and menu details may differ between builds of the suite installed from different regional sources.

<!-- m:94365026cc -->

