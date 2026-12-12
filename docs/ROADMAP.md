# Roadmap

Implementation stages for [Architecture](ARCHITECTURE.md). Checked tasks are implemented in the
Linux prototype, which already provides Slint software rendering, SPC startup and worker checks,
protected input buffers, carrier previews and the hide and recover actions.
[Implementation status](ARCHITECTURE.md#implementation-status) lists its limits.

## 1. Approved screen changes

The look approved on 2026-12-12 in the Figma design file.

- [x] Help markers with a short explanation and a link to a settings guide for every unclear
      setting; remove the helper text under fields.
- [x] Settings guide document: each setting, its range, default, effect and recommendation; UERD
      marked as outdated and not recommended.
- [x] Payload rate as a number, 0.001–1.000 in steps of 0.001, default 0.050.
- [x] Every `Tuning` key in Advanced, with one "Reset tuning to defaults" for all of them; "Reset all
      to defaults" in the settings.
- [x] Automatic worker threads from cores and free memory, with a manual value in Advanced.
- [x] Copy and paste of the profile line.
- [x] Full self-test in the Tools menu, with a result list and a copyable report.
- [x] "Add or replace a carrier photo" on the Recover screen, using `stego_core::extend`.
- [x] A text for every core notice, including the camera RAW companion file and its reason.

Acceptance: every control above reaches the core with its full range; resets restore the values a
fresh start shows; the window matches the approved frames in all three themes.

## 2. Complete core coverage

- [x] Connect all core operations and parameters: inspect, capacity, hide/read, reading behind a
      decoy, extension/replacement and both self-tests; text/file payloads for both layers.
- [x] Numeric PIM **0–1023**; all **30 memory levels, 0–29**, labelled with MiB/GiB/TiB. Ranges and
      amounts come from `WorkFactor`, not shortened GUI lists.
- [ ] Separate secret/decoy passwords and work factors; linked by default, independently editable
      in Advanced. Reading behind a decoy takes both pairs.
- [ ] Refuse insufficient memory with an explanation; never silently lower selected settings.
- [ ] Configurable recovery threshold, file-size units and capacity from the core's complete
      configuration, including both payloads and overhead.
- [ ] Audit secret rendering and cleanup; remove or explicitly bound ordinary plaintext copies.
- [x] Remove the dialogs and widgets that no screen uses any more.

Acceptance: UI requests cover every operation, parameter boundary, distinct password settings and
text/file path. Reading uses the original PIM/memory values; photos do not store them.

## 3. Modules and process isolation

- [ ] Freeze dependent core format/API contracts.
- [ ] Prototype IPC endpoint transfer and authenticated worker readiness before splitting processes.
- [ ] Add launcher, file broker and isolated media worker; isolate the window after setup.
- [x] Use a new core worker per operation.
- [ ] Publish recovered files through a pre-granted directory only.
- [x] Move the screen into a library that both StegoCode and Medley use.

Acceptance: Linux tests cover admission failure, stale/substituted reports, cancellation, crashes,
replacement and publication failure. Secrets never reach the media worker or the file broker.

## 4. Session

- [x] Check protections at startup before any secret field exists; offer memory preparation.
- [x] Close session clears private state and checks again; unsaved input asks first.
- [ ] Close on inactivity, minimization, screen lock and exit; reject stale replies.
- [ ] Request screenshot exclusion where supported; document its limits.

Acceptance: test every close path, cancellation and publication.

## 5. Desktop distribution

- [ ] Linux executable: runtime dependencies and supported-host tests.
- [ ] AppImage: pinned runtime, bundled dependencies, reproducible payload and signatures.
- [x] Windows and macOS builds: the system's own file dialogs and guide viewer, every protection
      SPC 0.4.1 offers there turned on, and CI formatting, lints and tests on Linux, Windows and
      macOS.
- [ ] Windows and macOS secret entry: waits for the window protections SPC lacks there
      ([Windows and macOS](ARCHITECTURE.md#windows-and-macos)).
- [ ] Encrypted swap as the person's choice on Windows and macOS: offered after a warning once SPC
      reads back that the page file or swap is encrypted, never the default, lasting one window and
      shown in the passport, a notice and the reports like the locked-memory choice
      ([Encrypted swap as a choice](ARCHITECTURE.md#encrypted-swap-as-a-choice-planned)).
- [ ] Windows executable and macOS application bundle: native IPC, input, protection, cleanup,
      signing and packaging tests.
- [ ] Interface translations: English source plus German, Chinese, Russian, French, Italian and
      Spanish through Slint's bundled catalogs (build.rs with slint-build); parked work in
      tmp/stegocode-i18n-wip; the hosted window takes the language from Appearance.
- [ ] Shared widgets with Medley: the theme and the common widgets kept once in `ui/common` and
      given to Medley as a Slint library path (`links = "stegocode"`, `cargo:ui=`). The shared
      theme takes Medley's extra tokens and lets the host add its own skins; Medley keeps its own
      widgets, menus and gallery. It lands before accessibility, in the release where Medley
      switches to it, and Medley's layout renders stay the same in Graphite, Light and Night.
- [ ] Accessibility for screen readers, keyboard-only use and colour-blind people, released
      together with Medley's. The shared widgets get it once. Secret texts, passwords and generated
      passwords have no node in the accessibility tree, so nothing can read, focus or write them
      through it; a test walks the whole tree in the standalone and the hosted window to prove it.
      Parked work in tmp/stegocode-a11y-wip.
- [ ] Flatpak and Snap packages for Linux, each designed for its sandbox before release (see below).

Inside a Flatpak or Snap sandbox the program cannot do what it does on the host today:

- File dialogs go through the XDG FileChooser portal instead of `/usr/bin/zenity`, and the settings
  guide opens through the OpenURI portal instead of `xdg-open`.
- The no-swap scope: SPC asks systemd for a scope, which a sandbox blocks unless it is given access
  to systemd on the session bus, a broad permission to weigh per CORE-55.
- Locked-memory preparation: `pkexec` is not reachable from inside, and the sandbox inherits the
  host's limit, so the package must explain how to raise it on the host.
- Worker processes, dump protection and the trace check are verified again inside each sandbox.

Where a protection cannot be met, operations are refused as on any host; the package says so
instead of weakening the check.

Acceptance: verified artifacts per OS/architecture; runtime evidence separate from cross-compilation.
Refuse operations without required protections. Test Linux binary portability before claiming it.
Flatpak and Snap builds pass the same protection checks as the native build, or their limits are
stated before installation.

## 6. Mobile platforms

- [ ] Evaluate Android isolated services and an iOS design without desktop child processes.
- [ ] Specify input protection, file access and background/lock cleanup.

Acceptance: platform-specific threat models, lifecycle tests and measured protection reports.

## Cryptographic extensions

Separate core work; not yet GUI options.

- [ ] Keep XChaCha20-Poly1305 as default; evaluate AES-256-GCM-SIV and an independently keyed
      XChaCha20/AES-256 cascade. Resolve nested AEAD versus encrypt-then-HMAC-SHA-512, key labels,
      reader selection, capacity and format version before implementation.
- [ ] Add RFC/Wycheproof vectors and startup self-tests per suite. Link decoy cipher/work factors
      by default; warn before weakening them.
- [ ] Detached ML-DSA-87 and SLH-DSA signatures over `SHA256SUMS`; specify parameter sets and
      verification tools alongside platform signatures/provenance.

Excluded: keys above 256 bits, Threefish, Serpent, Twofish, Camellia, Kuznyechik, triple cascades and
post-quantum KEMs in password records. Source-backed research belongs in core documentation.

## Planned core features

- [ ] Several files in one secret, with their names, extensions and contents restored (stego-core).
- [ ] Other carrier formats after JPEG.
