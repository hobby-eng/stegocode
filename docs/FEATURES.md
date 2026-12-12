# Features

<!-- Written by `cargo xtask features` from src/features.rs; edit that file, not this. -->

Every function of StegoCode: where it is, its keys, the view it shows in, the systems it works on, and what it does. The [settings guide](SETTINGS.md) explains each setting in depth.

- [Photos](#photos)
- [Hide](#hide)
- [Recover](#recover)
- [Passwords](#passwords)
- [Stego settings](#stego-settings)
- [Tools](#tools)
- [View](#view)
- [Help](#help)
- [Session](#session)
- [Keys in fields and dialogs](#keys-in-fields-and-dialogs)

## Photos

### Add files…

Carriers panel; File menu · keys Ctrl+O (⌘O on macOS) · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Adds carrier photos, or in Recover the photos of a set, through the system's file dialog. Each photo is read, checked and shown with its room; the same photo added twice counts once.

Also shown as: Carriers, Input files.

Core: `Cover`, `Capacity`, `memory_estimate`, `CARRIERS_MAX`.

### Drop files

Carriers panel, Secret File and Decoy File · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Photos dropped on the carrier list join it; a file dropped on a File tab becomes that record's payload. Paths never reach a password field.

### Photo details

Below the carrier list · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

The selected photo's size, coding, quality, scans, restart interval, what follows the image, camera memory and every notice the core gives for it, each with its own text.

Core: `PhotoInfo`, `AfterImage`, `Notice`, `RawReason`, `Damage`.

### Remove selected

Below the carrier list · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Takes the selected photo off the list. The file stays where it is.

### Capacity

Below the carrier list, Hide tab · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Estimates the room for the secret and the decoy in the selected photos, with the used and free bytes, from the core's own calculation for the payloads, mode and threshold. The Units picker switches between bits, bytes, kB, MB, KiB and MiB.

Also shown as: Units.

Core: `fit`, `Fit`, `Room`.

## Hide

### Hide

The Hide tab · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Writes the secret, and in a decoy mode the decoy, into the photos, each as text or one file.

### Text or File

Secret and Decoy cards · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Each record takes text typed into a protected field or one file, whose name is stored with it.

Also shown as: Secret, Decoy, Outer record.

Core: `Content`, `Kind`, `FILE_NAME_MAX`.

### One record only

Secret card, Advanced or when set · Advanced · Linux; Windows and macOS once secret entry opens there

Writes just the main message in a mode that normally takes two; the second message stays in the form for later.

### Save and verify

Bottom of the cards · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Runs the operation in a fresh isolated worker, reads every new photo back with each password, and saves the result under a new name; Stop operation cancels at the next checkpoint. A report lists each photo's changes and the memory checks.

Also shown as: Stop operation, Save to…, Choose output file…, Choose output folder….

Core: `hide`, `hide_monitored`, `Secret`, `HideResult`, `HideReport`, `FileReport`, `RecordReport`, `Layer`, `Digest`, `hex`, `Locking`, `Monitor`, `Progress`, `Step`, `Random`, `strict`, `protect`, `StegoError`.

## Recover

### Recover

The Recover tab · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Reads a record from the photos of a set and saves it as a new file: recovered text as message.txt, a file under its stored name. Nothing existing is replaced.

Also shown as: Recover & verify, Recovery.

Core: `reveal`, `reveal_monitored`, `Reading`, `Revealed`, `ReadReport`.

### Read behind an outer record

Recover tab · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Reads the secret behind a decoy, with both passwords and both work-factor pairs.

Core: `reveal_behind`, `reveal_behind_monitored`.

### Add a photo to a set

Recover tab · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Writes one more part of a k-of-n set into a fresh photo, or a stand-in for a lost part with Replace a numbered photo and its number. The secret does not change; a report gives the number, the parts at hand and the highest issued.

Also shown as: Replace a numbered photo, Add & verify, Replace & verify, Choose a new JPEG…, Include the secret behind the decoy.

Core: `extend`, `extend_monitored`, `Addition`, `Place`, `ExtendReport`, `Membership`, `SetError`.

## Passwords

### Password

Secret and Decoy cards · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

A protected field, masked unless revealed, checked against the core's rules before a job: its length, its characters, and two equal passwords refused.

Also shown as: Password & parameters.

Core: `Password`, `PASSWORD_MIN`, `PASSWORD_MAX`, `Password::same_as`.

### Password work factors

Secret and Decoy cards · Simple and Advanced · Linux; Windows and macOS once secret entry opens there · guide: [Memory level](SETTINGS.md#memory-level)

The PIM, 0 to 1023, and the memory level, 0 to 29 (128 MiB to 3 TiB), of each password. Reading needs the same two; the photo does not store them.

Also shown as: PIM, Memory, Secret PIM, Decoy PIM, Secret memory level, Decoy memory level.

Core: `WorkFactor`.

### Password generator

Generate password… beside a password · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Makes a random password of EFF words or characters straight into the protected field, with its strength in bits; Copy puts it on the clipboard.

Also shown as: Generate password…, Generate and use, Copy, Clear, Lowercase letters, Uppercase letters, Digits, Special characters, Exclude similar characters · O o 0 I l 1.

## Stego settings

### Stego settings

Hide tab, beside the cards · Simple and Advanced · Linux, Windows, macOS

The record mode and distribution, and in Advanced the cost model, site rule, payload rate and length policy, each with a help marker.

Core: `Settings`, `Mode`, `CostModel`, `SiteRule`, `Length`, `Rate`.

### Record

Stego settings; settings dialog · Simple and Advanced · Linux, Windows, macOS · guide: [Record mode](SETTINGS.md#record-mode)

Standard, With decoy, Decoy with a secret inside or Nested.

Also shown as: Record mode, Record and distribution.

Core: `Mode`.

### Distribution

Stego settings; settings dialog · Simple and Advanced · Linux, Windows, macOS · guide: [Distribution](SETTINGS.md#distribution)

All photos, or any k of n photos with Required k.

Core: `THRESHOLD_MAX`.

### Cost model

Stego settings, Advanced; settings dialog · Advanced · Linux, Windows, macOS · guide: [Cost model](SETTINGS.md#cost-model)

J-UNIWARD, J-MiPOD, J-CRFW or the outdated UERD.

Also shown as: Embedding method.

Core: `CostModel`.

### Site rule

Stego settings, Advanced; settings dialog · Advanced · Linux, Windows, macOS · guide: [Site rule](SETTINGS.md#site-rule)

Which coefficients may change; With decoy always uses grow1.

Core: `SiteRule`.

### Payload rate α

Stego settings, Advanced; settings dialog · Advanced · Linux, Windows, macOS · guide: [Payload rate](SETTINGS.md#payload-rate)

A number from 0.001 to 1.000; a refused value keeps the rate in force and says why.

Also shown as: Payload rate.

Core: `Rate`.

### JPEG length policy

Stego settings, Advanced; settings dialog · Advanced · Linux, Windows, macOS · guide: [JPEG length policy](SETTINGS.md#jpeg-length-policy)

Whether a written photo keeps its exact file size.

Core: `Length`.

### All settings…

Stego settings · Simple and Advanced · Linux, Windows, macOS

Opens every writing setting in one dialog: mode and distribution, cost model, site rule, rate, each cost-tuning key, the length policy, worker threads and both work-factor pairs. Done keeps the changes; Cancel restores what was in force.

Also shown as: Done, Cancel, Container and execution, Password work factors.

Core: `Settings::PROFILES`.

### Cost tuning

Settings dialog, Advanced · Advanced · Linux, Windows, macOS · guide: [J-UNIWARD sigma exponent](SETTINGS.md#j-uniward-sigma-exponent)

Every tuning key of the cost models with its range: sigma, mul0, mul12, mul21, comp and loop.

Also shown as: J-UNIWARD sigma exponent, J-UNIWARD σ exponent E, mul0, mul12, mul21, comp, loop, Zero transitions · mul0, Magnitude 1 → 2 · mul12, Magnitude 2 → 1 · mul21, Block penalty · comp, Balancing rounds · loop, Defaults.

Core: `Tuning`, `TuningKey`.

### Reset tuning to defaults

Settings dialog · Advanced · Linux, Windows, macOS

Brings every tuning key back to its default.

### Reset all to defaults

Settings dialog · Simple and Advanced · Linux, Windows, macOS

Brings every writing setting and both work-factor pairs back to what a fresh start shows.

### Cipher

Settings dialog · Simple and Advanced · Linux, Windows, macOS · guide: [Cipher](SETTINGS.md#cipher)

XChaCha20-Poly1305, fixed by the record format; shown, not chosen.

### Worker threads

Settings dialog, Advanced · Advanced · Linux, Windows, macOS · guide: [Worker threads](SETTINGS.md#worker-threads)

Auto, from the cores and free memory, or 1 to 64. Written files do not depend on it.

### Profile

Settings dialog · Simple and Advanced · Linux, Windows, macOS · guide: [Profile](SETTINGS.md#profile)

Every writing setting as one line of text. Copy puts it on the clipboard and Paste sets every control from a copied line; Measured profile applies one of the profiles the core's measurements test. It holds no passwords or work factors.

Also shown as: Paste, Measured profile, Profile text.

## Tools

### Prepare memory…

Tools menu; startup memory dialog · Simple and Advanced · Linux · guide: [Locked memory](SETTINGS.md#locked-memory)

Opens StegoCode again with a higher locked-memory limit for that run; the system asks for a password only where StegoCode cannot raise the limit itself. Continue without locked memory instead asks for none and keeps every other protection.

Also shown as: Prepare locked memory, Continue to StegoCode, Continue without locked memory, Or continue without locked memory.

### Inspect selected photo…

Tools menu · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Shows the selected photo's container report: format, coding, segments and notices.

Core: `inspect`, `Inspection`, `Format`, `Coding`, `Segment`.

### Capacity report…

Tools menu, Hide tab · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

How many bytes each message needs, the recommended and maximum estimates, and which photo limits the set.

### Full self-test…

Tools menu · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Runs every check of the core in a fresh worker and lists each result with its time; Copy report copies the list. The startup self-test runs at every start and opens the fields.

Also shown as: Full self-test, Copy report, Run again.

Core: `full_self_test`, `startup_self_test`, `SelfTest`, `Check`.

## View

### Simple

View menu; header · keys Ctrl+1 (⌘1 on macOS) · Simple and Advanced · Linux, Windows, macOS

Shows the essential controls and notices.

### Advanced

View menu; header · keys Ctrl+2 (⌘2 on macOS) · Simple and Advanced · Linux, Windows, macOS

Adds the full settings, every notice and the passport.

### Passport

Bottom of the window, Advanced · Advanced · Linux, Windows, macOS

The method, the set, the key stretch, keys, cipher, check, self-test and protection, with every notice of the selected photo.

Core: `parameters`, `Parameters`, `KDF_LANES`.

### Graphite

View menu · Simple and Advanced · Linux, Windows, macOS

The window's look: Graphite, Light or Night.

Also shown as: Light, Night.

### Hide menu

View menu; header · keys Ctrl+M (⌘M on macOS) · Simple and Advanced · Linux, Windows, macOS

Hides or shows the menu bar.

Also shown as: Show menu.

## Help

### Help markers

A round ? beside a setting · Simple and Advanced · Linux, Windows, macOS

A few lines on the setting, its recommended range and a link to its section of the settings guide.

### Settings guide

Help menu · keys F1 · Simple and Advanced · Linux, Windows, macOS

Opens docs/SETTINGS.md with the system's own viewer.

### Keyboard shortcuts

Help menu · Simple and Advanced · Linux, Windows, macOS

Lists the keys of this guide's shortcuts.

### Report a bug…

Help menu · Simple and Advanced · Linux, Windows, macOS

Opens the project's issue form in the browser, starting the report with the version, the system and the processor alone; the dialog shows the address first.

Also shown as: Open in browser.

### Check for updates…

Help menu · Simple and Advanced · Linux, Windows, macOS

Shows the running version and opens the releases page in the browser to compare. StegoCode makes no network request itself.

### About StegoCode

Help menu · Simple and Advanced · Linux, Windows, macOS

The version, the licence, the project link and the Slint credit.

Also shown as: StegoCode.

## Session

### Clear session

File menu; bottom of the cards · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Wipes every input and result and checks the protections again, without a question; Close session does the same after asking about unsaved work.

Also shown as: Close session.

### Unsaved changes

A dialog before leaving · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

Asks before unsaved input or a running job is wiped by closing, leaving or exiting.

Also shown as: Discard and leave, Stop and leave, Save and leave, Recover and leave.

### Operation did not complete

A dialog after a job · Simple and Advanced · Linux; Windows and macOS once secret entry opens there

The core's own message when an operation stops, such as a wrong password or a damaged photo.

### Exit

File menu · keys Ctrl+Q (⌘Q on macOS) · Simple and Advanced · Linux, Windows, macOS · the standalone window

Asks about unsaved work, wipes the session and ends every worker.

### Back to Medley

File menu, inside Medley · keys Ctrl+F5 (⌘F5 on macOS) · Simple and Advanced · Linux, Windows, macOS · inside Medley

Asks about unsaved work, wipes the session and returns to the viewer.

## Keys in fields and dialogs

### Select all

Text and password fields · keys Ctrl+A (⌘A on macOS) · Simple and Advanced · Linux, Windows, macOS

Selects all of a field.

### Paste

Text and password fields · keys Ctrl+V (⌘V on macOS) · Simple and Advanced · Linux, Windows, macOS

Pastes into a field; clipboard copies are outside SPC's protection.

### Close

Dialogs · keys Esc · Simple and Advanced · Linux, Windows, macOS

Closes the settings, self-test or memory dialog.

### Next control

Everywhere · keys Tab · Simple and Advanced · Linux, Windows, macOS

Moves to the next control.
