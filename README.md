# DSSA — Mac mini M4 restore from Windows

**A Mac mini M4 restored from Windows, without a second Mac.** On 24 October 2026, **Stein Aune / DSSA** completed a macOS restore on a Mac mini M4 (2024, Mac16,10) with an empty Expand Mac mini 2 TB replacement SSD. The Mac booted into macOS Setup Assistant.

The restore installed macOS Sequoia 15.6.1 (24G90), took **10 minutes 55 seconds** excluding preparation and download, and completed all **133 reported checkpoints with result 0**.

**[Read the technical procedure](docs/PROCEDURE.md)** · **[Inspect the documented result and source evidence](docs/VERIFIED-CASE.md)**

This repository contains the generalized source for further technical work. The successful physical case used the original device-specific build; the generalized build still needs its own hardware validation.

## How the two repositories fit together

| Repository | Purpose |
| --- | --- |
| This repository: `DSSA-Mac-mini-M4-Restore` | Main entry point: generalized source, build instructions, technical procedure and selected evidence of the successful case. |
| [Original restore archive](https://github.com/SteinOA/DSSA-restorekit-macmini-m4) | Original device-specific executable, detailed operational records and history of the successful attempt. |

The main evidence is included here, with references to exact files and a fixed revision of the original archive. Readers do not need access to that archive to read the procedure or the included evidence. Archive links require access while that repository is private.

**Security review required:** dependency scans report known advisory matches. Read the [actual scan results and remaining work](docs/SECURITY-REVIEW-2026-10-25.md) before building or distributing a new customer release.

## Before opening the Mac: backup, Activation Lock, and data loss

**This procedure is intended to restore macOS onto an empty replacement SSD. It is not a data-preserving upgrade, cloning tool, or data-recovery procedure. A complete DFU restore erases all data on the target Mac's installed SSD. If the original SSD is installed as the target, its data will also be erased. Back up and verify anything you need before shutting down or replacing the SSD.**

The [supplier's DIY guide](https://expandmacmini.com/pages/diy-guide) warns that the procedure erases all data on the Mac mini and that data on the original SSD will be inaccessible after replacement and completion of the restore. Do not rely on reinstalling the original SSD as a backup or as a way to recover Apple Account details.

Before opening the Mac, the supplier instructs the owner to know the exact Apple Account email address and to sign out in System Settings. Confirm privately that you can sign in to that account; never send passwords to the supplier or include them in the repository.

[Apple explains Activation Lock and how to disable it](https://support.apple.com/en-ie/102541): turn off Find My Mac in System Settings → your name → iCloud → See All → Find My Mac, authenticating yourself when requested. Activation Lock is separate from FileVault disk encryption. The cited supplier guide does not state that FileVault must be disabled. SSD replacement and this restore tooling cannot bypass Activation Lock.

Complete these checks before shutting down and dismantling the Mac.

Engineering source and documentation, maintained by **Stein Aune / DSSA**.

## For developers and technically experienced users

**[Start here](docs/START-HERE.md)** for the reading order and the path from source review to an operator-assisted hardware test. The detailed engineering documentation is retained:

| Document | What it covers |
| --- | --- |
| [Technical procedure](docs/PROCEDURE.md) | Preparation, firmware verification, target/driver prerequisites, DFU, CLI invocation, outcome checks and cleanup. |
| [Build instructions](docs/BUILD.md) | MSYS2 UCRT64, Rust GNU host toolchain, native build configuration, release build command and pure-data tests. |
| [Technical notes](docs/TECHNICAL-NOTES.md) | Apple-native USB drivers, PID1905 WinUSB transport, native C mux routing, identity parsing and USB-mode transitions. |
| [Validation](docs/VALIDATION.md) | Which executable or source revision was tested, compiler/runtime coverage, guard tests and the limits of each result. |
| [Verified hardware case](docs/VERIFIED-CASE.md) | Machine, storage module, Apple Devices version, firmware, restore outcome and cleanup from the successful case. |
| [Engineering evidence](evidence/engineering-validation.json) | Source blob IDs, executable hash, build/test exit codes and recorded toolchain findings. |
| [Guided Windows package](docs/STORAGE-TEST-AND-USER-PACKAGE.md) | The proposed user-facing application and the separate post-restore storage measurements. |

The generalized CLI takes an explicit controller ECID and target SoC ECID for each run; the operator must verify that both belong to the same Mac. Read the build instructions and technical notes before attempting a hardware test. Automatic target discovery and driver deployment/cleanup are still development tasks.

A future Windows wizard would guide less experienced users through the same sequence. The technical source, evidence and build instructions remain useful independently of that interface.

## What is being shared

This source package supports technical evaluation by developers, experienced users and SSD suppliers. It builds on [RestoreKit](https://github.com/fcjr/restorekit) and the libimobiledevice stack. DSSA's work addresses the Windows USB-mode transitions, strict restore identity handling and native private-mux connection used in this particular case. Existing upstream work and licenses are retained.

- `engine/`: flattened source, including the required native libraries.
- `docs/TECHNICAL-NOTES.md`: the fixes and their limits.
- `docs/VALIDATION.md`: evidence separated by tested artifact and test environment.
- `docs/BUILD.md`: build and pure-data test instructions.
- `evidence/`: compact results without device serials, ECIDs or PC inventories.
- `tests/` and `.github/workflows/`: synthetic identity tests; no physical restore in CI.

The original successful build was restricted to one owner's device. This new evaluation source replaces those personal values with an explicit per-run target policy. **The new generalized source has not been used for a physical restore.** The earlier hardware success does not validate it on additional PCs or Macs.

## Evaluation boundary

Target: **Mac mini M4, Mac16,10**, with the firmware version above. M4 Pro, Mac Studio/Ultra, other capacities and other macOS versions have not been validated by DSSA.

This is an engineering pilot, not a consumer installer. It does not include a ready-to-install driver package, a signing certificate, a private key, a firmware image or the original personalized executable. Windows driver deployment, cleanup after interruptions and first-use behavior on other PCs still need product testing. Read the technical notes before running any restore command: restore erases the target Mac.

The original device-specific build and operational history are maintained in a separate archive. This repository contains the generalized source and compact evidence. There is no automatic release or publication workflow.

## Credits and licensing

RestoreKit is by Frank Chiarulli Jr. (`fcjr`). See [NOTICE](NOTICE), [the original notice](engine/NOTICE), and the license files retained with every native dependency. RestoreKit's source is Apache-2.0; Windows executables statically linking usbmuxd are combined works conveyed under GPL-3.0. DSSA branding does not replace upstream copyrights. No compiled executable is distributed in this evaluation package.

## Post-restore storage test and beginner package

[One storage measurement session and proposed guided Windows package](docs/STORAGE-TEST-AND-USER-PACKAGE.md) records the installed 2 TB Expand Mac mini module, all three measured disks and the limits of the test. A beginner-friendly package with a complete guide is a product goal, not an already validated one-click installer; other SSD modules remain unverified.

## Security reporting and checks

See the [security policy](SECURITY.md), [scan coverage and limitations](docs/SECURITY-CHECKS.md), and actual [GitHub Actions results](https://github.com/SteinOA/DSSA-Mac-mini-M4-Restore/actions). Configured checks are not evidence of a clean result. Dependency updates are proposed in pull requests and are not automatically merged.
