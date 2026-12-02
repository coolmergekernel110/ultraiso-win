<h1 align="center">Ultraiso - ISO Authoring and Burning Toolkit for Windows 10/11</h1>

<p align="center"><i>Ultraiso is a Windows application for editing, authoring, and writing ISO disc images. The Windows build handles ISO 9660 and Joliet structures, bootable USB creation, virtual drive mounting, and CD/DVD burning through a single interface.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a7ea4?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Ultraiso on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://coolmergekernel110.github.io/ultraiso-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Ultraiso is an ISO image authoring tool for Windows that opens existing disc images, lets you add, remove, or rename files inside them, and saves the result back to ISO, BIN/CUE, NRG, or other image containers. It also writes images to optical media and prepares bootable USB drives from image files. The Windows build runs as a standard desktop application with shell integration for ISO files and a tray component for virtual drive management.

The application sits above the Windows filesystem and device stack rather than replacing it. It reads and writes files through normal Win32 file handles, mounts virtual drives through a kernel-mode driver that presents a drive letter to the shell, and burns discs through the Windows IMAPI or the bundled ASPI layer depending on the drive. Users choose image format, filesystem options, boot record settings, and target media themselves; Ultraiso supplies the editing surface, the image engine, and the driver plumbing but does not pre-select a format or boot configuration on their behalf.

## Capabilities

* Opens ISO, BIN/CUE, NRG, IMG, and MDF files and exposes their directory tree for editing in a two-pane window.
* Writes edited images back to ISO 9660 with optional Joliet and UDF extensions and configurable file name length limits.
* Burns images to CD-R, CD-RW, DVD-R, DVD+R, and dual-layer media using the detected optical drive through IMAPI.
* Creates bootable USB drives by writing a selected image to a removable device and setting the boot sector.
* Mounts images as virtual drive letters through a kernel-mode driver that appears in Disk Management and Explorer.
* Extracts individual files or full directory trees from an image to a folder without writing the whole image.
* Adds shell context menu entries for ISO files so that mount, extract, and burn actions are reachable from Explorer.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 22H2 |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 8 GB |
| GPU or network | Display adapter with 1024x768 output | 1920x1080 display, network share access for image sources |
| Storage | 500 MB free | 20 GB free on the same volume as the scratch folder |
| Optical drive | None for image editing | DVD±RW or BD-RE writer for disc output |

## Format Comparison

| Format | Max file size | Filesystem extensions | Boot record support | When to pick |
|---|---|---|---|---|
| ISO 9660 | 4 GB per file | Joliet, Rock Ridge | El Torito, UEFI | General interchange and disc burning |
| UDF | 16 TB per file | UDF 1.02 to 2.60 | Limited | Large files or Blu-ray media |
| BIN/CUE | 4 GB per track | Raw sector image | Pressed-disc layouts | Preserving multi-track or audio discs |
| NRG | No fixed ceiling | Nero image container | Nero boot images | Existing Nero image archives |
| IMG | 2 TB per file | Raw block image | Native when written to USB | Writing to USB sticks and memory cards |

ISO 9660 is the right format for ordinary disc burning and cross-platform distribution. Choose UDF when a single file exceeds 4 GB or when the target is Blu-ray media. BIN/CUE and NRG exist mainly for preserving discs that already use those containers, and IMG is the practical choice when the output goes onto a USB stick.

## Configuration Reference

Ultraiso keeps its configuration and scratch data under the standard Windows user and machine profile paths.

| Path | Purpose |
|---|---|
| `%APPDATA%\UltraISO\ultraiso.ini` | Main application settings, last-used directories, and window state |
| `%APPDATA%\UltraISO\boot\` | Saved boot record images and loaders used when building bootable discs |
| `%LOCALAPPDATA%\UltraISO\Temp\` | Scratch space for image editing and burn staging |
| `%PROGRAMDATA%\UltraISO\drivers\` | Installed virtual drive and filter driver binaries |
| `%APPDATA%\UltraISO\logs\` | Burn and write session logs |

## Everyday Usage

* Open an ISO from Explorer with the right-click menu and pick Mount to attach it to the next free virtual drive letter.
* Drag a folder into the image tree, then choose Save As and select ISO 9660 with Joliet to produce a new image.
* Insert a blank DVD, choose Burn Image, select the drive and write speed, and wait for the burn log to report success.
* Select a bootable image, choose Write Disk Image, pick the USB device, and confirm to write the boot sector and files.

## FAQ

### Can Ultraiso edit an ISO without unpacking it first?

Yes. The ISO is opened directly into the editor window and files are added, removed, or renamed in place inside the image tree. The original file is not touched until you save, and you can save to a new path.

### Does writing an image to a USB drive erase the device contents?

The write operation replaces the device's filesystem with the image contents. All existing data on the USB drive is lost, and the drive is reformatted to whatever filesystem the image carries.

### Can I convert a BIN/CUE image to ISO?

Yes. Open the BIN/CUE pair, then save as ISO 9660. Multi-track audio or non-standard sector layouts may not survive the conversion, so verify the resulting image before discarding the original.

### Does the virtual drive driver require a reboot after installation?

The driver is installed during setup and typically becomes active without a reboot on Windows 10 and 11. If the drive does not appear, restart the machine and check Disk Management for the drive letter.

## Notes

Ultraiso is a product of EZB Systems. Windows, Explorer, IMAPI, and related marks belong to Microsoft. Drive letters, boot behaviour, and filesystem support depend on the Windows version and the optical or removable device in use.