<h1 align="center">Toontrack Rock Foundry Sdx - Drum Sample Expansion on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2563eb?style=flat" alt="Version v1.0"></p>
​
<p align="center"><i>Toontrack Rock Foundry Sdx - drum sample expansion, rock room kits, processed shell layers, mixer presets</i></p>

<p align="center"><img src="./assets/cover.png" alt="Toontrack Rock Foundry Sdx on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://syncdeploysea.github.io/toontrack-rock-foundry-sdx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a shell-layer blend slider to the Mixer panel so room and processed shells can be balanced per kit piece without reloading the expansion.
* Fixed a crash when auditioning room kit samples from the Kit Browser while a second instance of the plugin was open.
* Improved sample streaming so full 24-bit room kits load roughly 30 percent faster from SSD libraries.
* Removed the legacy 16-bit shell set from the default kit list; it remains available from the Optional Content menu in the installer.
* Updated the bundled mixer presets to use the new bus naming, and existing user presets are converted on first load.

## Recent releases

| Version | Date | Highlights |
|---------|------|------------|
| 2026.2 | 2026-02-18 | Shell-layer blend slider, faster kit loading, preset bus rename |
| 2025.11 | 2025-11-04 | New room kit, fixed audition crash, 32-bit float export |
| 2025.7 | 2025-07-22 | Mixer preset browser, kit piece solo, installer cleanup |
| 2025.3 | 2025-03-09 | Processed snare layers, velocity curve editor, CPU fixes |
| 2024.12 | 2024-12-01 | Initial Rock Foundry Sdx release, raw room kits, shell layers |

## Core features

* Raw room kits recorded in a large live room with multiple close and room microphone positions.
* Processed shell layers for kick, snare and toms, switchable per kit piece.
* Mixer presets covering rock, hard rock and metal balances, editable and savable.
* Kit Browser with per-piece auditioning, choke settings and microphone bleed control.
* Velocity curve editor for shaping dynamics on individual kit pieces.
* Multi-output routing to separate host channels for kick, snare, toms, overheads and room.
* 24-bit sample library with SSD streaming and configurable preload buffer.
* Standalone and plugin operation inside common Windows host formats.

## Migration from previous versions

Version 2026.2 renames the mixer bus layout, so user presets saved under 2025.x bus names are converted automatically the first time they are opened. The legacy 16-bit shell set is no longer installed by default and must be selected from Optional Content. Project files that referenced the old bus names still load, but resaving them writes the new names.

Before upgrading, back up your user preset folder under `Documents\Toontrack\Rock Foundry Sdx\Presets` and export any custom kit setups from the Kit Browser. Run the 2026.2 installer over the existing installation, then open the Mixer panel and confirm that your presets appear in the browser; use the import option if any were stored outside the default folder.

## FAQ

### Can I keep using my 2025.x mixer presets after updating?

Yes. Presets are converted on first load, and the originals are left untouched in the backup folder you create before upgrading.

### Where does Rock Foundry Sdx store custom kit setups?

Kit setups and mixer presets live under `Documents\Toontrack\Rock Foundry Sdx`, with separate Presets and Kits subfolders that survive reinstalls.

### Does the expansion work alongside other Toontrack drum libraries?

Yes, it installs as its own library entry and can be loaded in the same host session as other libraries without conflicts.

### Why is the legacy 16-bit shell set missing after the update?

It was moved to Optional Content in the installer. Re-run the installer, choose Optional Content, and select the 16-bit shell set to restore it.
​
## Notes
​
Toontrack and Rock Foundry Sdx are trademarks of Toontrack Music AB. This page describes the Windows release of the expansion and is not affiliated with or endorsed by Toontrack. Sample library sizes and feature availability follow the official product documentation.

<!-- m:da312cdc4f -->
