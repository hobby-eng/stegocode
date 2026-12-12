# StegoCode

> [!WARNING]
> StegoCode is a prototype, not a production release. Keep the original photos and a separate copy
> of anything you need to recover.

StegoCode is a highly configurable steganography tool. A non-exhaustive review found no direct
competitor documenting the same combination of features; see the
[reviewed tools and comparison](docs/COMPARISON.md).

It encrypts text or a file and hides it in JPEG photos. A record can carry a decoy with its own
password, and one secret can be spread over several photos, recoverable from all of them or from
any **k of n**. JPEG is the carrier format today; other formats are planned. The same StegoCode
screen is also built into the [Medley](https://github.com/hobby-eng/medley) photo viewer.

[Features](docs/FEATURES.md) · [Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) ·
[Settings guide](docs/SETTINGS.md) ·
[Run on Linux](#run-on-linux) · [Run on Windows](#run-on-windows) · [Run on macOS](#run-on-macos)

| Feature                                        | What it does                                                                                |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------- |
| [Hide and recover](#hiding-and-recovery)       | Hide text or one file per record in four Core modes; recover files with their stored names. |
| [Capacity and threshold](#hiding-and-recovery) | Estimate secret and decoy capacity for the selected photos, including k-of-n recovery.      |
| [Password settings](#passwords-and-protection) | Enter or generate passwords and choose independent PIM and memory settings for each record. |
| [Settings and help](#settings-and-help)        | Every writing setting in one dialog, each explained by a help marker and a settings guide.  |
| [Checks and reports](#settings-and-help)       | A full self-test, a photo inspection and a capacity report from the Tools menu.             |
| [Protection](#passwords-and-protection)        | Check the process and memory protections before any secret is entered or processed.         |

## Run on Linux

StegoCode takes [stego-core](https://github.com/hobby-eng/stego-core) from GitHub at the exact
commit named in `Cargo.toml`, and `rust-toolchain.toml` selects Rust 1.100.1:

```sh
git clone https://github.com/hobby-eng/stegocode
cd stegocode
cargo run --locked --release
```

To build against a local copy of stego-core while changing both, add a `[patch]` entry for it in
your own Cargo configuration rather than editing `Cargo.toml`.

The window opens straight on the Hide and Recover screen. Add carrier photos with **Add files…**,
by dropping them on the list, or by giving their paths after `--`. File dialogs on Linux require
Zenity.

## Run on Windows

The same commands build StegoCode on Windows with Rust's MSVC toolchain; CI builds it, lints it
and runs its tests there. The window has not yet been tried by hand on Windows.

Secret entry stays closed on Windows for now. StegoCode cannot yet keep the window's memory out of
the page file and crash reports, or keep other programs from reading it, so it refuses rather than
run without that; [Windows and macOS](docs/ARCHITECTURE.md#windows-and-macos) lists what is
missing.

## Run on macOS

The same commands build StegoCode on macOS; CI builds it, lints it and runs its tests there on Apple
silicon (GitHub's `macos-latest`); Intel Macs are not checked. The window has not yet been tried by
hand on macOS. Secret entry stays closed on macOS for now, for the same reasons as on Windows.

## Hiding and recovery

Choose a record mode, add JPEG carriers, and select the **Text** or **File** tab for each record.
In **Advanced**, select **One record only** to write just the main message in a mode that
normally takes two. The second message stays in the form for reuse if you turn the option off.
In **With decoy**, Core always uses the **grow1** site rule.

**Tools → Inspect selected photo** shows the carrier report. **Tools → Capacity report** shows
how many bytes each message needs, the recommended and maximum estimates, and which photo limits
the set. Fill in the active messages first.

The capacity display updates when the payload or settings change. The modes use space differently;
a decoy does not simply divide the available capacity in half.

Stego Core encrypts records with XChaCha20-Poly1305 and derives keys using Argon2id. For **k-of-n**
recovery, Reed–Solomon coding splits the encrypted message and Shamir sharing splits its key.

Each record currently accepts one file. Multiple files in one secret are planned. Hiding creates
new JPEGs; recovery writes new files using the names stored in the records. Existing destinations
are never overwritten.

To add a photo to a **k-of-n** set, open **Recover**, load at least **k** photos on the left and
choose **Add a photo to a set**. Include the most recently issued photo so the next part number
is current. To recreate a lost part, choose **Replace a numbered photo** and enter its number.
Choose a fresh JPEG on the right. StegoCode writes a new file and leaves the input set intact.
Two photos with the same number count as one part.

For **With decoy**, one password extends the decoy alone. To extend both records, select
**Include the secret behind the decoy**, enter the secret password first and the decoy password
below it. Core cannot extend the inner secret in **Nested** or **Separate** sets.

The standalone program and Medley both use the [desktop library](src/lib.rs). Changes to this
library, including its Slint views, reach both programs when you rebuild them.
Inside Medley the window runs in Medley's own process, so Medley must install SPC's zeroing
allocator and call `Desktop::start` before any thread starts, and its own code shares the protected
process. [Hosted mode](docs/ARCHITECTURE.md#hosted-mode) lists what the host must do.

## Settings and help

**All settings…** in the Stego settings panel opens every writing setting in one dialog: mode and
distribution, cost model and site rule, the payload rate as a number from 0.001 to 1.000, each
cost-tuning key, the JPEG length policy, worker threads and both work-factor pairs. **Reset all to
defaults** brings back what a fresh start shows; **Cancel** puts back what was in force when the
dialog opened. The profile line copies every writing setting as one line of text and pastes it
back; it holds no passwords or work factors. **Measured profile** applies one of the 37 profiles the
core's detectability measurements test.

A round **?** beside a setting explains it in a few lines and links to the
[settings guide](docs/SETTINGS.md), which opens with the desktop's own viewer. StegoCode looks for
`docs/SETTINGS.md` beside the program or one folder up, then for
`share/doc/stegocode/SETTINGS.md` one folder up; it says so when the guide is not there. Only a
debug build also looks in the source tree it was built from.

**Tools → Full self-test** runs every check of the core in a fresh worker and lists each result,
with a report to copy. **Help** lists the keyboard shortcuts and shows **About StegoCode** with the
version, the licence and the Slint credit.

StegoCode makes no network request itself, as a tool that called home would show that it is used.
**Help → Report a bug…** opens the project's issue form in your browser, starting the report with
the version, the system and the processor alone; the dialog shows the address before it opens.
**Help → Check for updates…** shows the running version and opens the releases page to compare.

## Passwords and protection

Each password has PIM **0–1023** and **30 memory levels**, from **128 MiB to 3 TiB**. Recovery needs
the same settings. The desktop worker checks available memory and limits its operation budget to
**65,535 MiB**; levels above that budget cannot run in this prototype.

At startup StegoCode checks the Linux process protections and the start of its Secret Protection
Core (SPC) 0.4.1 worker. Each hide or recovery operation runs in a fresh worker with strict
protected-memory checks. If a required protection is unavailable, the operation is refused.

If the locked-memory limit is too low, StegoCode offers to prepare memory. Preparation may ask for
system authorization. A replacement window opens, and the previous one closes only when the new one
is ready. This raises the limit for that process tree without changing system configuration. It
does not reserve RAM.

The same dialog also offers **Continue without locked memory**, which asks for no password. Secrets
and the key stretch's memory then need not be locked in RAM; every other protection stays on, and
the window and the reports of hiding, recovering, capacity and adding a photo say that locked memory
is off. The choice lasts until the window closes; the next window asks again, also inside Medley.
The [settings guide](docs/SETTINGS.md#locked-memory) says what it loses and how an administrator can
raise the limit once for good, so that StegoCode starts without asking.

Passwords are masked unless explicitly revealed. Entered secret text remains visible. Clipboard
operations are explicit and outside SPC's protection guarantees.

## Audits

[Audit and verification records](docs/audits/README.md) contain the build and test history.
Line coverage has not been measured; the first measurement is due with the first release.

CI checks the formatting, runs clippy with warnings as errors and runs the tests on Linux,
Windows and macOS, and runs `cargo xtask features --check`: it fails when [Features](docs/FEATURES.md),
the settings index of the guide or the core coverage table differ from `src/features.rs`, or when
a titled control of the window has no entry there.

## License

Either the [MIT license](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your
option. The [third-party notices](THIRD_PARTY_NOTICES.md) list the dependencies; Slint is used under
its royalty-free license.
