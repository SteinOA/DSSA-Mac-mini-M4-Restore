# Validation scope

## Original successful, personalized build

The original Windows executable identified by SHA-256 in `evidence/verified-case.json` completed one physical restore on the stated Mac mini M4 and 2 TB module. The owner subsequently reached normal macOS Setup Assistant and started language/user setup. PC cleanup was verified separately.

Before that physical success, three Windows Server 2022 cloud replicas checked the original native C private-mux connection under different inherited environment settings. A negative-control build reproduced the connection failure; the corrected build passed. These were no-device connection tests, not simulated Mac restores. The historic executable and detailed private operational records are retained separately by the owner.

## Clean generalized evaluation source

The synthetic tests exercise descriptor shape, bounded decoding, optional separator, zero-padding rules, wrong-target rejection and output-buffer canaries against two invented identities. The independent oracle runs 60,000 deterministic cases. No real serial or ECID is needed.

The GitHub workflow runs the fixtures and oracle on Ubuntu 24.04 with GCC and Clang (AddressSanitizer/UndefinedBehaviorSanitizer) and Windows Server 2022 with MSVC. Each job repeats the same deterministic corpus under a different compiler/runtime. This validates those pure-data routines; it does not validate the USB state machine, driver installation or hardware compatibility.

Build and test results for the clean source are recorded under `evidence/`. A result must name its artifact or revision; do not treat a test of the original executable as a test of the generalized one.

**No physical restore has been performed with the generalized evaluation source.** No second restore of the now-working owner's Mac is scheduled. Driver deployment on other Windows PCs and additional capacities/models/firmware remain unvalidated.
