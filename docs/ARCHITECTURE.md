# Architecture

Target specification. Implementation gaps are listed in [Implementation status](#implementation-status);
work is sequenced in [Roadmap](ROADMAP.md). Requirements below do not imply completed support.

## Product scope

| Area              | Requirement                                                                                       |
| ----------------- | ------------------------------------------------------------------------------------------------- |
| Application       | A standalone steganography tool that opens straight on its Hide and Recover screen.               |
| Related program   | The [Medley](https://github.com/hobby-eng/medley) viewer includes the same screen as a workspace. |
| Startup           | Check the process and memory protections before any secret field exists or any photo is loaded.   |
| Desktop platforms | Linux executable and AppImage; Windows executable; macOS application bundle.                      |
| Mobile platforms  | Android and iOS require separate lifecycle and isolation designs; deferred.                       |
| UI stack          | Rust, Slint, software renderer. No web view, TypeScript or JavaScript.                            |
| Distribution      | Official builds per OS and architecture; no password embedded at build time.                      |

The program does not hide that it is a steganography tool. Signatures, release metadata and device
inspection identify it. A live operating system does not establish that execution leaves no traces.

## Components

| Component                      | Responsibility                                                                          |
| ------------------------------ | --------------------------------------------------------------------------------------- |
| `stego-core`                   | Record format, embedding, extraction, JPEG container parsing, capacity and `inspect()`. |
| `secret-protection-core` (SPC) | Protected buffers, process isolation, worker transport and file publication.            |
| `stegocode`                    | Application lifecycle, the Hide and Recover screen, file selection, jobs and packaging. |

The screen exists once: StegoCode keeps it, its jobs and its protections as a library (`src/lib.rs`:
`Desktop`, `Workspace`, `Appearance`). Its own window and Medley's Ctrl+F5 mode run the same screen.

Current source layout:

```text
src/
  lib.rs                      the desktop library: startup, process roles and the shared window
  main.rs                     the standalone program
  jobs.rs, jobs/              core requests, responses, progress and cancellation
  files.rs, files/            file dialogs, bounded job input and new-path publication
  security.rs, security/      Linux startup checks and locked-memory preparation over SPC
  workspaces/stegocode.rs     window state, photo list and passport
  workspaces/stegocode/       admission and session (entry), protected fields, passwords,
                              capacity, tasks, settings, help, self-test, reports,
                              drops (desktop), layout checks and tests
ui/
  app.slint                   the window: header, menus, Hide/Recover screen and dialogs
  common/                     theme, controls, carrier list, protected text fields, help markers
                              and the settings and self-test dialogs
```

## Screen and controls

- Expose every supported core operation; Simple mode reduces visible detail, not backend capability.
- Provide separate secret and decoy cards: text/file input, password and work factors.
- Support the complete `WorkFactor` range: PIM **0–1023**, memory levels **0–29**. Read limits and
  memory amounts from the core API, not a shortened GUI list.
- Use numeric PIM entry and a memory selector showing both level and required MiB/GiB/TiB.
- Default the decoy to the secret's settings; allow independent settings in Advanced mode.
  Reading behind a decoy requires both passwords and both work-factor pairs.
- Check available memory before execution. Refuse an unsupported configuration with its reason;
  never silently lower a selected work factor. Reading requires the original values.
- Show capacity using the core's calculation for the selected payloads, mode and recovery threshold.
- Put a help marker beside every setting whose meaning is not obvious. It opens a short explanation
  with the recommended range and a link to the settings guide, which describes each setting in
  detail. Helper text under fields is not used.
- Payload rate is a number from 0.001 to 1.000 in steps of 0.001, default 0.050.
- Cost tuning shows every `Tuning` key (`sigma` for J-UNIWARD, `mul0`, `mul12`, `mul21`, `comp`,
  `loop`); one "Reset tuning to defaults" resets them all. "Reset all to defaults" brings every
  writing setting and both work-factor pairs back to what a fresh start shows.
- Worker threads default to automatic, chosen from processor cores and free memory; a manual value
  stays available in Advanced. Written files do not depend on it.
- The profile line can be copied and pasted to reproduce every writing setting at once.
- UERD stays in the model list, marked as outdated and not recommended.
- Tools offers the full self-test, with a result list and a copyable report.
- "Add or replace a carrier photo" writes a part of an existing set into a new photo: one more
  carrier, or a stand-in for a lost one. The secret and its settings do not change.
- Every core notice has its own text, including the camera RAW companion file and its reason.

The approved look is the "Proposed · 2026-12-12" section of the Figma design file.

## Process boundaries

Desktop target: five process roles.

| Process      | Authority                                                                                      | Excluded data and work                                           |
| ------------ | ---------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| Launcher     | Start/replace children, transfer IPC endpoints, retain AppImage mount descriptors for the run. | No media parsing or secrets.                                     |
| File broker  | File dialogs, selected carrier reads and system wake requests.                                 | No passwords or recovered secret bytes.                          |
| Window       | Software rendering, protected secret input and session state; isolate after window setup.      | No unrestricted file access or process creation after isolation. |
| Media worker | Isolated carrier thumbnails and inspection.                                                    | No secrets; restart after a crash.                               |
| Core worker  | SPC isolation; one core operation, including carrier parsing.                                  | No display decoding; no reuse for another operation.             |

Core worker lifecycle:

1. Launcher supplies an idle worker at startup.
2. For each operation, bind its dedicated channel and protection report to the new worker and
   request identifiers. A nonce rejects stale reports; it does not authenticate a process alone.
3. Window sends secrets only after all required protections are confirmed through that channel.
4. End and replace the worker after every operation, including failure and cancellation. Also
   replace it on session close, hang, protocol error or unconfirmed cleanup.
5. Retain private state in the protected window between operations, never in the reusable worker.

### Hosted mode

Inside a host such as Medley, the window is a view in the host's own process. Its protection then
rests on the host as well:

- The host installs SPC's zeroing allocator as its global allocator and calls `Desktop::start`
  before it starts any thread, toolkit or file reader. The library cannot check either: SPC 0.4.1
  has no way to confirm the global allocator.
- The protected window process also runs the host's own code, its image decoders and editor
  included, in one address space. A flaw there reaches the secret fields as a flaw in StegoCode
  would.
- The Core worker is still a fresh process for each operation, started from the host's executable.
- Closing the window, by its × or through the window manager, goes back to the host after the
  unsaved-work question. It never ends the host.

### Linux locked-memory admission

- At startup the program checks the default work factor before creating secret fields and offers
  memory preparation when the limit is too low. Preparation opens a new ordinary-user instance; the
  current window stays until the new one is ready. No photos, passwords or job requests cross this
  boundary.
- The same executable handles `--prepare-memory MIB` and the internal bootstrap. No separately
  installed helper is required. Ordinary root GUI/worker startup is refused.
- Raise a child process's soft limit without authorization when its inherited hard limit permits.
  Otherwise use the host's `pkexec` (desktop) or `sudo` (interactive terminal). Refusal or a missing
  authorization facility leaves the current window unchanged. No silent privilege fallback.
- Validate 256 MiB–1 TiB, at most 80% of currently available RAM; set and read back both limits to
  the requested size. This is permission to lock memory, not allocation or a guarantee of fit.
- Privileged bootstrap resolves the authenticated caller, disables dumps, sets its own limit,
  restores that account's supplementary groups, drops real/effective/saved UID and GID, and checks
  that effective/permitted/inheritable/ambient capabilities are zero. Regaining root must fail.
- Only then restore the allowlisted desktop environment and re-exec the same program as that
  account. There are no arbitrary executable, PID or media-path parameters. Linux/SPC startup,
  no-swap scope and fresh isolated Core worker checks still apply in the new instance.
- Before a job, reject a memlock limit smaller than the selected KDF allocation plus 32 MiB. This
  lower-bound check does not account for every buffer; SPC still checks allocations.
- No global configuration, installed policy, setuid bit or file capability is written. A live
  system must provide the host authorization and no-swap facilities.

The launcher controls replacement; neither the isolated window nor the file broker selects a process
to receive secrets. A fresh worker limits persistence across operations; it does not prevent
compromise within an operation or conceal process creation from the OS.

Recovered secret files bypass the file broker: the protected window publishes them through a
`WritableFolder` capability granted before isolation. Results use new paths without overwriting.

## Session

| Event         | Required transition                                                                            |
| ------------- | ---------------------------------------------------------------------------------------------- |
| Startup       | Check protections and memory; only then create the secret fields and accept photos.            |
| Operation     | Use a new core worker; associate requests and responses with the session and operation.        |
| Close session | Ask about unsaved input or a running job; then stop work, clear private state and check again. |
| Clear session | The same without the question.                                                                 |
| Exit          | Ask about unsaved input or a running job; then clear private state and end every worker.       |

Planned: close on inactivity, screen lock and minimization; request screenshot exclusion where
available, without presenting it as a capture guarantee. Cleanup must cover cancellation and errors.
Publish a completed result atomically or publish none; clear fields, results and private previews;
end the worker. A missing cleanup confirmation requires worker replacement, not reuse.

## Carrier comparison limits

An exact original carrier permits coefficient comparison with the written photo. Removing metadata,
changing Huffman tables or restart markers, or converting between sequential and progressive JPEG
does not remove that comparison. Two written versions of the same original reveal each other the
same way. Keep originals private, and use a photo that has never been written for a replacement
carrier. Recompression and resizing destroy records.

## Desktop distribution

| Platform      | Planned artifacts                                | Release condition                                                                      |
| ------------- | ------------------------------------------------ | -------------------------------------------------------------------------------------- |
| Linux         | Native executable and AppImage.                  | Document runtime dependencies; test the AppImage and protections on supported systems. |
| Windows       | Native `.exe`; installer and portable to select. | Verify protection, IPC, cleanup and signing on Windows.                                |
| macOS         | Native `.app` bundle containing the executable.  | Verify protection, IPC, cleanup, signing and distribution requirements on macOS.       |
| Android / iOS | Deferred mobile applications.                    | Separate process/service, lifecycle, input and storage design, with native tests.      |

Official release targets: reproducible build payloads per platform, versioned manifests, SHA-256,
release attestations and detached signatures.

AppImage requirements:

- Pin the type2 runtime by SHA-256; verify FUSE requirements on supported hosts.
- Bundle required display/input libraries and fonts; document host ABI/system dependencies. Build
  against the oldest supported glibc baseline. Software rendering avoids a bundled GPU driver.
- Fix squashfs timestamps/order and `SOURCE_DATE_EPOCH`; compare the default artifact byte for byte.
- Keep mount descriptors in the launcher; close unrelated inherited descriptors in every child.
- Do not recommend extract-and-run for private use without accounting for its temporary files.

## Implementation status

Current prototype: Linux, Slint 1.19.1, SPC 0.4.1. Windows and macOS secret-entry paths are unavailable.

| Area             | Current code                                                                                                                                                                                                                                  |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Startup          | `Desktop::start` in `src/lib.rs` dispatches the worker role; `src/security/linux.rs` checks the no-swap scope, disables dumps, checks `TracerPid` and forks before UI threads. Admission runs when the worker reports ready.                  |
| Core integration | `src/jobs/` implements requests, progress, cancellation and the backend operations. The window offers inspection, capacity reports, writing, reading with one or two passwords, set extension and replacement, and both self-tests.           |
| File I/O         | `src/files.rs` provides bounded job input and new-path publication. File dialogs use Zenity.                                                                                                                                                  |
| Fields           | Passwords are masked by default; explicit reveal and clipboard commands are available. Backing buffers use SPC; OS clipboard copies are outside its guarantees. Displayed secret text is an ordinary string.                                  |
| Work factors     | Independent PIM 0–1023 and memory levels 0–29 for each password.                                                                                                                                                                              |
| Window           | Frameless Slint window with its own header and menus with keyboard shortcuts; three themes; Simple and Advanced. A settings dialog with help markers and the settings guide; About with the Slint credit. The same window runs inside Medley. |
| Process model    | The window reads and decodes carrier thumbnails; the launcher, file broker and media worker are absent. A fresh Core worker serves each operation. Inside Medley the window shares Medley's process (Hosted mode).                            |
| Session          | Opens at startup after admission; Close session clears and checks again. Inactivity and lock handling are not implemented.                                                                                                                    |

## Core coverage

Each public item of stego-core and where the window uses or shows it.

| Core item                                                         | Where the window covers it                                                                                                                                                                                 |
| ----------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `hide`, `hide_monitored`, `Secret`, `HideResult`                  | Hide tab: Save runs a monitored hide in a fresh worker; Stop cancels it; the file broker publishes the photos.                                                                                             |
| `reveal`, `reveal_behind` and their monitored forms               | Recover tab: one password reads; "Read behind an outer record" reads the secret behind a decoy.                                                                                                            |
| `Reading` (all variants), `Revealed`                              | Each answer has its own text; a complete reading is saved and reported.                                                                                                                                    |
| `Content`, `Kind`, `FILE_NAME_MAX`                                | Secret and decoy as text or a file. Recovered text is saved as message.txt, not shown; a recovered file is saved under its stored name, kept in protected pages. The wire bounds names by `FILE_NAME_MAX`. |
| `extend`, `extend_monitored`, `Addition`, `Place`                 | Recover tab: Add (`Place::Next`) and Replace (`Place::Number`, 1–16), with "Include the secret behind the decoy" as `behind`.                                                                              |
| `ExtendReport`, `Membership`                                      | Report after Add or Replace: the number, how many open the set, the numbers at hand, the highest issued, a number already at hand, and the secret's set behind a decoy.                                    |
| `fit`, `Fit`, `Room`                                              | Capacity under the photos and Tools → Capacity report, with the photos a set may lose.                                                                                                                     |
| `Cover`, `Capacity`, `memory_estimate`                            | Each photo's room, status and memory in the carrier list and passport; memory checked before each job.                                                                                                     |
| `PhotoInfo`, `AfterImage`                                         | Passport photo cells: size, coding (greyscale named), quality, scans, restart interval, non-zero AC, what follows the image in words, extra images, camera memory.                                         |
| `inspect`, `Inspection`, `Format`, `Coding`, `Segment`            | Tools → Inspect selected photo.                                                                                                                                                                            |
| `Notice`, `RawReason`                                             | Every notice and reason has its own title and text: frames for the selected photo, a mark and a line for every photo before writing, the reports after.                                                    |
| `Handling`                                                        | Not called; the window follows it: Simple shows the essential notices, the Advanced passport lists every notice.                                                                                           |
| `HideReport`, `ReadReport`, `FileReport`, `RecordReport`, `Layer` | Report after Hide and Recover: each photo's changes, chroma changes, bits per non-zero AC, each record's layer, rule, part, size and key stretch, free changes, other sets found.                          |
| `Digest`, `hex`                                                   | The message's SHA-256 in the Hide and Recover reports, to compare; never logged.                                                                                                                           |
| `Locking`                                                         | The "Core memory checks" line of every report.                                                                                                                                                             |
| `parameters`, `Parameters`, `KDF_LANES`                           | Passport: key stretch name and lanes, cipher, trellis height and segment size.                                                                                                                             |
| `full_self_test`, `startup_self_test`, `SelfTest`, `Check`        | The startup self-test opens admission; Tools → Full self-test lists each check; a failure of either closes writing.                                                                                        |
| `strict`, `protect`                                               | The worker runs each job in `strict`; the window keeps passwords and secret text in SPC buffers.                                                                                                           |
| `Password`, `PASSWORD_MIN`, `PASSWORD_MAX`                        | Checked in the window before a job: length and characters of each password the job takes.                                                                                                                  |
| `Password::same_as`                                               | Two equal passwords are refused before a job that takes two.                                                                                                                                               |
| `WorkFactor`                                                      | PIM 0–1023 and memory levels 0–29 for each password; the worker refuses values outside.                                                                                                                    |
| `Rate`                                                            | Payload rate field, 0.001–1.000, through `Rate::parse`.                                                                                                                                                    |
| `Tuning`, `TuningKey`                                             | Every key with its range from `Tuning::KEYS`, through `Tuning::parse`; one reset for all.                                                                                                                  |
| `Mode`, `CostModel`, `SiteRule`, `Length`                         | Pickers in the settings panel and dialog, each explained by a help marker.                                                                                                                                 |
| `Settings`, `Settings::PROFILES`                                  | Profile line Copy and Paste, the measured-profile picker, distribution (all photos or any k), worker threads Auto or 1–64.                                                                                 |
| `CARRIERS_MAX`, `THRESHOLD_MAX`                                   | Photos per job; k of n up to 16; part numbers 1–16.                                                                                                                                                        |
| `StegoError`, `Damage`, `SetError`                                | The core's own message in error dialogs and in the passport's Status note.                                                                                                                                 |
| `Monitor`, `Progress`, `Step`                                     | Progress bar with the step's name; Stop.                                                                                                                                                                   |
| `Random`                                                          | The worker's system random source.                                                                                                                                                                         |
| `algorithm::*`                                                    | Not offered: research building blocks (cost models, trellis coding, site policies) that the jobs above use inside the core.                                                                                |

## Open decisions

1. Persistent settings, and if so their encrypted storage.
2. Descriptor transfer and authenticated worker readiness on each desktop OS.
3. Optional readback in a separate fresh worker. It adds key derivation cost and limits reliance on
   the writer's process state; it does not provide an independent parser implementation.
4. Desktop package details and mobile isolation. Android isolated services require evaluation;
   iOS must use a design without the desktop child-process model.
5. A native window frame instead of the current frameless window with its own header.
