# Verified case

| Item | Confirmed value |
| --- | --- |
| Target computer | Apple Mac mini M4 (2024), Mac16,10 / j773gap |
| Internal replacement | Empty 2 TB removable SSD expansion module |
| Product name on invoice | SSD expansion module for Mac mini M4, 2 TB |
| Supplier | Expand Mac mini |
| Supplier operator | Fyde Innovations LTD |
| Host | Windows x64 PC, native Windows restore executable |
| Apple Devices package observed | 1.1540.24088.0, x64; this is the tested configuration, not a minimum-version claim |
| Firmware | UniversalMac_15.6.1_24G90_Restore.ipsw |
| Installed macOS | Sequoia 15.6.1, build 24G90 |
| Restore date | 24 October 2026, Europe/Oslo |
| Native restore interval | 21:13:03–21:23:58, 10 minutes 55 seconds |
| Program result | Exit 0; device reported Restore Finished |
| Completed checkpoints | 133; all reported result 0 |
| Normal boot | Owner's photos showed keyboard/mouse Setup Assistant; owner then began language/user setup |
| PC cleanup | Temporary RestoreKit driver package, certificate trust and private key removed; Apple drivers and service retained |

The module uses the Mac mini's proprietary removable-module format. The invoice does not identify the NAND manufacturer or a separate manufacturer part number; neither is inferred here. The seller describes the M4 module as incompatible with M4 Pro. Its [product page](https://expandmacmini.com/collections/all/products/ssd-m4) and [DIY guide](https://expandmacmini.com/pages/diy-guide) provide the seller's current specifications and restore guidance.

The 10:55 figure measures the final native restore process only. It excludes troubleshooting, firmware download, preparation, cleanup and macOS user setup. No storage performance, long-term reliability or other-capacity claim is made.

The successful executable's SHA-256 is recorded in `evidence/verified-case.json` for traceability. That personalized executable and the private historical archive are not part of this clean evaluation repository. The generalized source is a subsequent engineering revision and requires its own hardware validation.
