<div align="center">

# LetRecovery

**A Source-Available Windows Reinstallation Tool Free for Noncommercial Use**

English | [简体中文](README.md)

[![License](https://img.shields.io/badge/License-PolyForm%20NC-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-lightgrey.svg)](https://www.microsoft.com/windows)

<img width="803" height="561" alt="image" src="https://github.com/user-attachments/assets/72720b82-416d-4fdc-9fbe-b2a63f906e73" />

</div>

---

<!-- LR-NOTICE:BEGIN (managed by update-readme.ps1; re-running replaces this whole block) -->

> [!CAUTION]
> ### 🚨 Security warning: malware distributed via an impostor repository (impostor repo taken down)
>
> **Update (2026-12-25):** Following our report to GitHub on **December 12, 2026**, the impostor GitHub organization `letrecovery` and its repository `github.com/letrecovery/LetRecovery` **were taken down on December 13, 2026**. However, the impostor may return under a different name, and any files already downloaded or executed remain dangerous.
>
> That repository had nothing to do with this project. The `LetRecovery_x64.exe` offered in its Releases was confirmed by static analysis to be a **trojan downloader**: it weakens Windows Defender, opens ports in the firewall, downloads and runs other programs, and specifically checks for the Ledger cryptocurrency wallet. **If you previously downloaded it, delete it immediately and do not run it.**
>
> The only official channels for LetRecovery are this repository, **[github.com/NORMAL-EX/LetRecovery](https://github.com/NORMAL-EX/LetRecovery)** (downloads under [Releases](https://github.com/NORMAL-EX/LetRecovery/releases)), and the website **[letrecovery.net](https://letrecovery.net)**.
>
> If you have already run the fake program, expand the section below and follow the steps as soon as possible.

<details>
<summary><b>What happened · How to tell real from fake · What to do if you ran it (click to expand)</b></summary>

#### What happened

In December 2026 we found that someone had registered the GitHub organization `letrecovery`, created a repository with the same name as this project, and published a trojanized program in its Releases. We reported it to GitHub on December 12, 2026, and the impostor organization and repository were taken down on December 13, 2026. The findings below come from static analysis and deobfuscation of the sample (the sample was not executed):

- The archive contains a single `LetRecovery_x64.exe` (about 89 MB). Its file properties show the product name **Helios Framework** and the original file name **HeliosFramework.exe**; it has nothing to do with this project's source code.
- It rebuilds an obfuscated PowerShell script, runs it in a hidden window, and requests administrator rights.
- The script adds `C:\Users`, `C:\Windows`, temporary folders and other paths to the Defender exclusions, and turns off cloud protection, behavior monitoring and other protections.
- It allows inbound TCP ports **57001, 57002 and 56001** through the firewall.
- It includes anti-sandbox checks, fetches remote configuration from Pastebin, snippet.host and hkdk.events, then downloads, extracts and runs a second-stage program.
- It checks whether `%APPDATA%\Ledger Live` exists and chooses a different payload depending on the result.

We have not obtained a sample of the second-stage program, so the real impact may be worse. Treat any computer that ran it as compromised.

#### How to tell real from fake

- **Check the source.** Genuine builds are published only in this repository's Releases and on the official website. The impostor may come back under another name after being taken down, so before downloading make sure the address is `github.com/NORMAL-EX/LetRecovery`.
- **Check the files.** Official Releases ship `LetRecovery.7z` and `LetRecovery-Setup-x64.exe`; the main program is `LetRecovery.exe`, and Right-click → Properties → Details shows the product name **LetRecovery**. Anything that shows Helios Framework or HeliosFramework.exe is fake.
- **An administrator prompt proves nothing.** A reinstallation tool needs administrator rights anyway. The genuine LetRecovery only touches Defender when you explicitly select "Remove Defender and Windows Security" in the advanced options, and then only on the **target system being installed**. It never adds Defender exclusions or opens inbound ports on your current system, and never fetches configuration from services like Pastebin.

#### What to do if you ran it

1. **Disconnect from the network right away**, and do not sign in to any account on that computer until you are done.
2. **Restore Defender.** Open Windows Security → Virus & threat protection → Manage settings and turn real-time protection, cloud-delivered protection and Tamper Protection back on. Under Exclusions, remove every entry you did not add yourself (especially `C:\Users`, `C:\Windows` and temp folders). You can also list them in an elevated PowerShell with `Get-MpPreference | Select-Object Exclusion*`.
3. **Delete the firewall rules.** In an elevated PowerShell, run the command below to list the rules that allow these three ports. After checking the output, append `| Remove-NetFirewallRule` to the command and run it again to delete them.
   ```powershell
   Get-NetFirewallPortFilter | Where-Object { $_.LocalPort -match '^(57001|57002|56001)$' } | Get-NetFirewallRule
   ```
4. **Scan the whole system.** Once protection is back, run a Microsoft Defender Offline scan or a full scan with another trusted antivirus. Because the second stage is unknown, **the safest option is to back up your data and do a clean reinstall of Windows**.
5. **Change your passwords** for important accounts (email, payment, gaming, GitHub, etc.) from another, clean device, and turn on two-factor authentication.
6. **Crypto wallets:** Ledger will never ask you to type your 24-word recovery phrase on a computer or phone. If you ever entered it on that computer, or your wallet app showed anything unusual, assume the phrase is compromised: create a new wallet with a new recovery phrase and move your assets immediately.

If you find other fake repositories or websites, please tell us in [Issues](https://github.com/NORMAL-EX/LetRecovery/issues), or report them to GitHub directly ([how to report](https://docs.github.com/en/communities/maintaining-your-safety-on-github/reporting-abuse-or-spam)).

</details>

> [!NOTE]
> ### 📢 About future updates
>
> This repository may **go a long time without updates**. The project is not abandoned: we are preparing a major release, **LetRecovery (Next)**:
>
> - **A brand-new Fluent interface**, rebuilt on our own Rust UI library and nearly 1:1 with WinUI 3 (Fluent 2);
> - **The same compatibility**: still supports Windows 7 – 11 and runs in WinPE;
> - **A license change**: Next will be licensed under **Apache License 2.0 with additional terms** (the LICENSE shipped with the new version governs). Versions already released remain licensed under their original terms (PolyForm Noncommercial 1.0.0 and the [User Terms](USER_TERMS.md)).
>
> Next will be announced in this repository when it is officially released. Until then, do not trust downloads elsewhere that claim to be "LetRecovery Next", a "new version" or a "beta".

<details open>
<summary><b>🖼️ Sneak peek: the LetRecovery (Next) interface (screenshots of an internal test build; the final release may differ)</b></summary>
<br>
<p align="center">
  <img src="docs/images/next/home.png" width="49%" alt="LetRecovery (Next) Home">
  <img src="docs/images/next/install.png" width="49%" alt="LetRecovery (Next) System Install">
</p>
<p align="center">
  <img src="docs/images/next/toolbox.png" width="49%" alt="LetRecovery (Next) Toolbox">
  <img src="docs/images/next/about.png" width="49%" alt="LetRecovery (Next) About">
</p>

</details>

<!-- LR-NOTICE:END -->

> 💡 **LetRecovery is source-available and free to use within the PolyForm Noncommercial 1.0.0 terms.** This is not an OSI-approved open-source license, and commercial use is prohibited. Obtain releases only from the official channels below.

> ⚠️ **Using this project in any manner that violates the [User Terms](USER_TERMS.md) is strictly prohibited.** The author reserves the right to pursue legal remedies for infringement, unauthorized distribution, unauthorized commercial customization, and other violations. Subject to applicable law and licenses already granted, the author also reserves the right to change the licensing of future versions or cease publishing their source code at any time.

> 📢 **Maintenance transition:** The original author has started high school, and ongoing maintenance will be continued by [**hwyyds-skidder-team**](https://github.com/hwyyds-skidder-team). Existing authorship, licensing, and user terms remain unchanged.

## ✨ Features

### 🖥️ System Installation
- **Multi-format images** - WIM / ESD / SWM / GHO / ISO (including Windows XP / 2003 i386 text-mode setup), auto mount & parse, multi-edition selection
- **Desktop & WinPE** - One-click deploy from desktop; when reinstalling the current system drive it auto-writes boot and reboots into WinPE to finish
- **BitLocker-encrypted system reinstall** - Automatically unlocks/decrypts the BitLocker-encrypted system drive before deployment
- **Unattended install** - Built-in generated or custom unattend.xml, and auto-detects answer files embedded in the source image / install media to default the checkbox accordingly
- **Boot mode** - UEFI / Legacy auto-detected, manually selectable

### 💾 System Backup
- **Full / incremental backup** - Back up the system partition to WIM / ESD / SWM / GHO
- **Custom name & description**

### 🌐 Online Download
- **System images / common software** - Fetched online, accelerated by multi-threaded Aria2
- **PE integrity and customization** - Online downloads prefer SHA-256 while preserving legacy MD5 compatibility; packaged files in `bin/pe` remain user-customizable and are not blocked by remote hashes after local modification

### 🔧 Advanced Options
- Format partition, boot repair (UEFI / Legacy)
- Driver export (DISM API) / import, storage-controller driver injection
- Registry injection, remove preinstalled UWP apps, OOBE bypass, disable Update / Defender and other tweaks
- WiFi profile migration

### 🛠️ Toolbox
- **BitLocker management** - unlock / decrypt / suspend·resume protection / view recovery key
- **Password reset** - clear account password online (current system) or offline (other systems)
- **Image verify / file hash verify** - check image integrity before deployment
- **Quick partition / partition clone / batch format**
- **Losslessly expand C: drive** - losslessly expand the current system C: drive: auto-downloads WinPE if missing, installs PE boot, then reboots into WinPE to resize
- **Driver backup & restore, import storage drivers**
- **Remove APPX apps, NVIDIA driver uninstall, time sync, view GHO password, SpaceSniffer disk analysis, one-click boot repair**

---

## 🚀 Quick Start

### System Requirements

- Normal system application: Windows 7–11 (64-bit, one universal build)
- WinPE application: the 64-bit WinPE shipped with the release package
- Administrator privileges
- At least 4GB available memory
- UEFI or Legacy BIOS boot support

The set of deployable target images is broader than the supported host environment and includes the Windows XP/2003 and newer Windows paths listed above. Successful boot on older systems still depends on hardware, firmware mode, and driver support.

### Usage

1. **Download** - Get the latest version from [Releases](https://github.com/NORMAL-EX/LetRecovery/releases)
2. **Run as Administrator** - Right-click the program and select "Run as administrator"
3. **Select Image** - Choose local or online image in "System Install" page
4. **Select Target Partition** - Choose the target partition for system installation
5. **Start Installation** - Click the "Start Install" button

> ⚠️ **Warning**: System installation will format the target partition. Please backup important data first!

---

## 📁 Project Structure

```
LetRecovery/
├── lr-core/             # Shared pure logic and Windows adapters
├── 正常系统端/          # Windows desktop application
├── PE端/                # WinPE application
├── 官网/                # React/Vite website
├── assets/              # Language and release assets
├── docs/                # Design and binary provenance records
├── Cargo.toml           # Rust workspace
├── Cargo.lock           # Locked application dependency graph
└── LICENSE              # PolyForm Noncommercial 1.0.0
```

---

## 🛠️ Tech Stack

| Technology | Purpose |
|------------|---------|
| **Rust** | Primary programming language |
| **Native Win32 / windows-rs** | Desktop and PE interfaces plus Windows API boundaries |
| **tokio** | Async runtime |
| **aria2** | High-speed download engine |
| **wimlib / WIMGAPI / DISM** | Image deployment, capture, and driver servicing |
| **Ghost** | GHO image restoration |
| **React / TypeScript / Vite** | Website and documentation site |

---

## 🏗️ Building from Source

### Prerequisites

- Rust 1.88.0 with that toolchain's `rust-src` component (the normal-endpoint Win7 build and CI are pinned to this version)
- Visual Studio Build Tools 2022 with Desktop development with C++ and a Windows 10/11 SDK
- Node.js 22 and npm for the website
- Full release packaging additionally needs 7-Zip and Windows DISM/ADK tooling

### Build Steps

```bash
# Clone the repository
git clone https://github.com/NORMAL-EX/LetRecovery.git
cd LetRecovery

# Rebuild the standard library for the Win7 normal endpoint and verify its imports
rustup toolchain install 1.88.0 --component rust-src
powershell -ExecutionPolicy Bypass -File .github/scripts/build-win7-normal.ps1

# The PE endpoint runs only in modern WinPE and is built separately with the normal MSVC target
cargo +1.88.0 build -p letrecovery-pe --release --locked --target x86_64-pc-windows-msvc

# Build the website
cd 官网
npm ci
npm run lint
npm run type-check
npm run build
```

> Do not use `cargo build --workspace --release` to produce the normal endpoint for Windows 7. That command uses the host `x86_64-pc-windows-msvc` standard library and can statically import Windows 8+ APIs. Local and Release builds must both use `build-win7-normal.ps1`, which produces and verifies `target/x86_64-win7-windows-msvc/release/LetRecovery.exe`.

Run these checks before submitting changes:

```bash
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked --features "LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests" -- -D warnings -A clippy::uninlined_format_args
cargo test --workspace --no-run --locked --features "LetRecovery/non-elevated-tests,letrecovery-pe/non-elevated-tests"
cargo test -p lr-core --locked
cargo test -p letrecovery-pe --locked --features non-elevated-tests
cargo test -p LetRecovery --locked --features non-elevated-tests
```

CI compiles all test targets, runs deterministic unit tests, and builds the website for pull requests and pushes to `main`. CI never performs real formatting, partitioning, BCD changes, DISM writes, or reboots; those workflows require a separate isolated VM and dedicated test disk. See [Third-Party Binary Provenance](docs/THIRD_PARTY_BINARIES.md) for the bundled `libwim-15.dll` version, license, and hashes.

---

## 📄 License

This project is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE).

This is a source-available license, not an OSI-approved open-source license, and the project should not be described as traditional open-source software without that qualification.

- ✅ Personal learning, research, and non-commercial use allowed
- ✅ Modification and distribution allowed (with copyright notice)
- ❌ Commercial use prohibited

Report security issues privately as described in [SECURITY.md](SECURITY.md). See [CONTRIBUTING.md](CONTRIBUTING.md) before contributing.

---

## 🙏 Acknowledgments

- PE download services provided by **Cloud-PE**
- Thanks to **[电脑病毒爱好者](https://github.com/HelloWin10-19045)** for providing WinPE

---

## 👥 Author and Maintainers

- **Original author:** [NORMAL-EX](https://github.com/NORMAL-EX) (also known as dddffgg)
- **Current maintenance team:** [hwyyds-skidder-team](https://github.com/hwyyds-skidder-team)

Thanks to everyone who contributes code, testing, and feedback.

---

## 🔗 Links

- 🌐 **Website**: [sysre.cn](https://sysre.cn)
- 📦 **Releases**: [GitHub Releases](https://github.com/NORMAL-EX/LetRecovery/releases)
- 🐛 **Issues**: [GitHub Issues](https://github.com/NORMAL-EX/LetRecovery/issues)

---

<div align="center">

**If you find this project helpful, please give it a ⭐ Star!**

</div>
