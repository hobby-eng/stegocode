# Reviewed steganography tools

Reviewed on 2026-12-11 and checked again on 2026-12-12 against each project's documentation and,
where it is published, its source code. The review covers established tools for Windows, macOS
and Linux and newer projects with relevant features. It is a non-exhaustive source review, not a
popularity ranking, compatibility test or comparative security audit.

**✓** means the documentation or source confirms the feature. **✗** means the reviewed modes
lack it. For user controls, this covers the published interface and API. **?** means the available
sources leave an internal detail unresolved. A checkmark says nothing about security guarantees.

## Platforms and carriers

“Supported OS” records the project's stated platforms or distribution, not a successful test here.
Browser, Java and Wine delivery are identified separately. “JPEG” means JPEG output carrying the
payload, not merely accepting a JPEG and exporting a PNG.

| Tool                                      | Supported OS / delivery                                                               | JPEG | Other carriers or outputs                                 | Main use                                                       |
| ----------------------------------------- | ------------------------------------------------------------------------------------- | :--: | --------------------------------------------------------- | -------------------------------------------------------------- |
| [StegoCode](../README.md)                 | Linux, Windows, macOS                                                                 |  ✓   | ✗ currently; other formats planned                        | Advanced steganography tool, also built into the Medley viewer |
| [Phasm / phasmcore][phasm] *              | Windows, macOS, Linux CLI; browser/WASM and mobile apps                               |  ✓   | Video paths, build-dependent                              | Adaptive JPEG hiding and independently keyed shadows           |
| [Steghide 0.5.1][steghide]                | Windows, Linux/Unix CLI                                                               |  ✓   | BMP, WAV, AU                                              | Encrypted file hiding and extraction                           |
| [OutGuess 0.4][outguess]                  | Linux, OpenBSD, Solaris, AIX documented; other OS unverified                          |  ✓   | PPM/PNM                                                   | JPEG embedding with statistical correction                     |
| [OpenPuff 4.01][openpuff]                 | Windows; Linux through Wine                                                           |  ✓   | Other images, audio, video, PDF                           | Carrier chains and a decoy stream                              |
| [OpenStego][openstego]                    | Java; Windows/Linux tested by project; macOS portability expected, unverified         |  ✗   | PNG / lossless image output                               | Data hiding and a separate watermarking plugin                 |
| [SilentEye][silenteye]                    | Windows, macOS, Linux; historical native packages                                     |  ✓   | BMP, WAVE                                                 | Graphical text/file hiding                                     |
| [Steg / FabioNet][steg]                   | Windows, macOS, GNU/Linux native Qt; Linux AppImage                                   |  ✓   | PNG and TIFF                                              | Graphical hiding with symmetric/asymmetric cryptography        |
| [DeepSound][deepsound]                    | Windows (.NET)                                                                        |  ✗   | Audio; see the project's format list                      | File hiding in audio and CD tracks                             |
| [Pictograph][pictograph]                  | macOS, iOS; historical native project                                                 |  ✗   | PNG output, pixel LSB                                     | Hidden text/images and optional encryption                     |
| [PassLok-stego][passlok]                  | Browser on desktop OS; no native desktop package in this review                       |  ✓   | PNG                                                       | F5-derived hiding with an optional second message              |
| [StegX 2.0][stegx]                        | Python; Linux/Windows CI documented; macOS code paths, compatibility untested here    |  ✗   | PNG                                                       | Adaptive LSB, decoys, threshold sharing                        |
| [StegoForge][stegoforge]                  | Windows, macOS, Linux binaries/Python; local web UI                                   |  ✓   | Images, audio, video, documents, binaries, network traces | Multiple embedding methods and analysis tools                  |
| [Stegcore (The-Malware-Files)][othercore] | Windows, macOS, Linux CLI and GUI packages                                            |  ✓   | PNG, BMP, lossless WebP, WAV, FLAC                        | Dual-payload hiding and steganalysis                           |
| [Steganographer][steganographer]          | Python 3.12+; browser/Pyodide; native OS matrix unverified                            |  ✓   | Lossless images; mode-dependent                           | File hiding, optional signatures and robust mode               |
| [VOID][void]                              | Browser                                                                               |  ✗   | PNG; encrypted text strings                               | Text hiding with a decoy slot                                  |
| [Stegosuite 0.9.4][stegosuite]            | Java GUI and CLI; Debian and Kali packages; Windows/macOS build profiles, no binaries |  ✓   | BMP, GIF, PNG                                             | AES-encrypted text and file hiding, avoiding flat areas        |
| [JPHS][jphs]                              | Windows 0.5 executables (1999); Linux 0.3 source; original site offline               |  ✓   | ✗ JPEG only                                               | Passphrase-keyed hiding in JPEG coefficients                   |

StegoCode lists its target platforms; Windows/macOS builds are planned, and the current build runs
on Linux. The [Medley](https://github.com/hobby-eng/medley) viewer includes the same StegoCode screen.

OpenStego's [LSB writer][openstego-lsb] filters for lossless output; its [CLI examples][openstego-cli]
use PNG. Pictograph [writes PNG][pictograph-png].

SilentEye's [linked packages][silenteye-download] target older Windows, Snow Leopard and Ubuntu
releases; this is not a claim that they work on today's systems. Pictograph's README likewise
describes an older Xcode build. Stegosuite's [repository][stegosuite] has build profiles for Linux,
Windows and macOS but publishes no release binaries; Debian and [Kali][stegosuite-kali] package it.
The JPHS links are third-party mirrors of the [Linux source][jphs] and the [Windows readme][jphs-win];
the author's page no longer answers. DeepSound's converter format list is broader than its hiding
formats. The unrelated **Stegcore** project above is not StegoCode's **stego-core** library.

## Decoys and recovery

An **additional message** has its own record. A note or extra file bundled with the main message
counts as part of that message. **Independently keyed records** each open with their own password
alone. A **nested secret** sits in the outer record's padding and needs both passwords, outer first.
A tool can earn checkmarks in different modes.

**Shamir recovery** means the tool uses Shamir shares to recover the data or its encryption key.
In a 2-of-3 set, recovery takes any two different shares from that set and the required credentials.
Two copies of the same share count once.
A **chain or split** can require every photo. Repeating a complete message in each photo counts
as a batch.

| Tool                             | Decoy / additional message | Independently keyed records | Nested secret | Multi-carrier chain or split | Shamir recovery |
| -------------------------------- | :------------------------: | :-------------------------: | :-----------: | :--------------------------: | :-------------: |
| [StegoCode][core]                |             ✓              |              ✓              |       ✓       |              ✓               |        ✓        |
| [Phasm][phasm] *                 |             ✓              |              ✓              |       ✗       |              ✗               |        ✗        |
| [Steghide][steghide-usage]       |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [OutGuess][outguess-manual]      |             ✓              |              ✓              |       ✗       |              ✗               |        ✗        |
| [OpenPuff][openpuff]             |             ✓              |              ✓              |       ✗       |              ✓               |        ✗        |
| [OpenStego][openstego-cli]       |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [SilentEye][silenteye-cli]       |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [Steg][steg] †                   |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [DeepSound][deepsound]           |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [Pictograph][pictograph]         |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [PassLok-stego][passlok]         |             ✓              |              ✗              |       ✗       |              ✗               |        ✗        |
| [StegX][stegx]                   |             ✓              |              ✓              |       ✗       |              ✓               |        ✓        |
| [StegoForge][stegoforge]         |             ✓              |              ✓              |       ✗       |              ✗               |        ✗        |
| [Stegcore][othercore]            |             ✓              |              ✓              |       ✗       |              ✗               |        ✗        |
| [Steganographer][steganographer] |             ✓              |              ✓              |       ✗       |              ✗               |        ✗        |
| [VOID][void-decoy]               |             ✓              |              ✗              |       ✗       |              ✗               |        ✗        |
| [Stegosuite][stegosuite]         |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |
| [JPHS][jphs]                     |             ✗              |              ✗              |       ✗       |              ✗               |        ✗        |

- **StegoCode** offers a single record, a secret in the directions of decoy changes, a nested secret
  and two separate records. In separate mode either password opens its own record. Capacity depends
  on the mode, both payloads and the carriers. For [threshold recovery][core-shares], Shamir splits
  the encryption key and Reed–Solomon coding distributes the ciphertext. The all-photos mode
  simply divides the message into parts.
- **Phasm:** keyed coefficient regions and STC shadows; each shadow opens with its own passphrase.
  Every encode call takes one JPEG; large photos are split into lanes inside that one image.
- **OutGuess:** two keys, locking of earlier modifications and Golay error correction. Its manual
  calls this mode experimental. One image per run.
- **OpenPuff** uses space in the whitening noise for the decoy. Recovery requires every carrier
  in its original order ([manual, pp. 31–32][openpuff]).
- **OpenStego:** several cover files each receive the same whole message, a batch rather than a split.
- **PassLok-stego:** the library can place a second message after the first, but the second
  message's positions are [seeded from where the first one ends][passlok-second], so reading it needs
  both passwords. The app itself offers one password.
- **StegX** stores separately keyed messages in different regions. Its [Shamir mode][stegx-split]
  splits the file itself and protects each share in a separate PNG. [Recovery][stegx-combine]
  opens the shares before combining them.
- **StegoForge:** two equal-size, headerless encrypted slots. Its batch command puts a full copy in
  each carrier, not a threshold set.
- **Stegcore and Steganographer:** two records side by side, each under its own password; neither is
  nested in the other.
- **VOID** stores [a second encrypted record][void-decoy]. Its JavaScript API can open the decoy
  with the same password as the main message. The [app][void-app] tries the main message first.
  A wrong password fails for both records, despite the claim in the [README][void].
- **Steghide, SilentEye, DeepSound, Pictograph, Stegosuite and JPHS:** one cover, one message or
  archive and one password per run.

† **Steg** hides one archive in one image. Its optional note of up to 256 characters shares the
archive's encryption settings. One extraction returns both the archive and a text file
([Steg help, §§5.1, 8 and 11][steg]).

## Password work factors and memory protection

**Work control** means a user/API setting for password-derivation effort, including an equivalent to
PIM under another name. **Memory control** means configurable KDF working memory, not file capacity,
image size or AES key length. Memory-hard derivation and locked memory are separate properties.

| Tool                                              | Memory-hard KDF | Work control / PIM equivalent | KDF memory control | Secret/key memory locking | Dump suppression | Refuse if required memory protection fails |
| ------------------------------------------------- | :-------------: | :---------------------------: | :----------------: | :-----------------------: | :--------------: | :----------------------------------------: |
| [StegoCode][protection]                           |        ✓        |               ✓               |         ✓          |             ✓             |        ✓         |                     ✓                      |
| [Phasm][phasm-kdf]                                |        ✓        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [Steghide][steghide-kdf]                          |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [OutGuess][outguess-kdf]                          |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [OpenPuff][openpuff-kdf]                          |        ✗        |               ✗               |         ✗          |             ?             |        ?         |                     ?                      |
| [OpenStego][openstego-crypto]                     |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [SilentEye][silenteye-crypto]                     |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [Steg][steg]                                      |        ?        |               ✗               |         ✗          |             ?             |        ?         |                     ?                      |
| [DeepSound][deepsound]                            |        ?        |               ✗               |         ✗          |             ?             |        ?         |                     ?                      |
| [Pictograph][pictograph] / [RNCryptor][rncryptor] |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [PassLok-stego][passlok-kdf]                      |        ✓        |               ✓               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [StegX][stegx-kdf]                                |        ✓        |               ✓               |         ✓          |             ✓             |        ✗         |                     ✗                      |
| [StegoForge][stegoforge-kdf]                      |        ✓        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [Stegcore][othercore-kdf]                         |        ✓        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [Steganographer][steganographer-kdf]              |        ✓        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [VOID][void-decoy]                                |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [Stegosuite][stegosuite-kdf]                      |        ✗        |               ✗               |         ✗          |             ✗             |        ✗         |                     ✗                      |
| [JPHS][jphs-dump]                                 |        ✗        |               ✗               |         ✗          |             ✗             |        ✓         |                     ✗                      |

The last column asks whether the operation stops if a required protection fails. A tool that
continues without protection gets ✗.

- **StegoCode:** Argon2id, separate settings per password. PIM 0–1023 selects `3 × (PIM + 1)` passes;
  30 memory levels span 128 MiB–3 TiB. The desktop currently caps an operation's total memory budget
  at 65,535 MiB, so the full protocol range is not executable there. PIM and memory level are not
  stored in the carrier; recovery requires the same values.
- **Fixed memory-hard derivation:** Phasm uses Argon2id at 19 MiB, 2 passes; StegoForge Argon2id at
  64 MiB with 2 or 3 passes; Stegcore Argon2id at 128 MiB, 4 passes; Steganographer scrypt with
  N = 2^15. None of them offers a setting for either value.
- **Not memory-hard:** Steghide derives its key with MD5 through mhash; OutGuess seeds ARC4 with MD5;
  OpenPuff's KDF4 is one pass of four hash functions; OpenStego and VOID use PBKDF2 with fixed counts
  (7 and 100,000); Pictograph's RNCryptor uses PBKDF2 at 10,000 rounds; Stegosuite uses
  PBKDF2-SHA1 at 65,536; JPHS feeds the passphrase straight into Blowfish. SilentEye hashes the
  password into the cipher's IV only.
- **PassLok-stego:** scrypt only in its optional Privacy Bar compatibility mode, with a cost derived
  from the password's strength; the library's `iter` setting adds work but not memory.
- **StegX:** its Python API (`EmbedOptions.kdf_params`) takes Argon2 time and memory costs and
  stores them in the header; the command line offers only the KDF choice. It documents
  `mlock`/`VirtualLock` for master keys and subkeys, and continues with wiping alone if locking fails.
- **JPHS:** sets the core-dump limit to zero but does not check the result. **SilentEye:** only
  temporary copies inside its crypto library may be locked, silently falling back; the password
  and message are not.
- **Steg** offers four encryption modes. The [settings in §§5 and 14][steg] expose no controls
  for password derivation time or memory. The manual leaves the derivation method and process
  protections unspecified.
- **DeepSound:** the cryptography is in a closed library. Version 2.0 [used the password directly as
  the AES key][deepsound-2]; version 2.1 changed the format, and no description of the new one was
  found. **OpenPuff:** closed program; its manual says nothing about memory protection.

At startup on Linux, StegoCode checks a no-swap process scope, disables core dumps, makes the
process non-dumpable and checks that startup is untraced. Secret buffers require locking, dump
exclusion and exclusion from child processes. Hide/recovery jobs run in fresh workers under SPC
strict checks; protected job stacks, KDF workspace and secret buffers must meet the requirements.
Buffers are wiped on release. Missing mandatory protection refuses the operation.
Sources: [entry checks](../src/security/linux.rs), [buffer requirements](../src/security.rs),
[job boundary](../src/jobs/operations.rs), [Core protection contract][protection].

These protections do not defeat a compromised kernel or privileged memory acquisition. Clipboard
contents, deliberately revealed text and external copies are outside SPC's guarantees. Inspection
and capacity calculations are not all separate strict cryptographic jobs. Windows/macOS protection
capabilities in the underlying library do not establish working StegoCode desktop support there.

## Embedding mechanism and JPEG writing

| Example                               | Embedding mechanism                                                                                                             | JPEG writing behavior                                                                                                                                                                                                                                  |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [StegoCode / stego-core][core]        | Coefficient ±1 changes with STC; J-UNIWARD, J-MiPOD, J-CRFW or UERD costs. Nine selectable site rules, payload rate and tuning. | Accepts supported sequential JPEGs only after an unchanged read/write reproduces the original bytes. Retains tables and supported camera structures; explicit length policies can preserve byte length or refuse. No decode-to-pixels/recompress step. |
| [Phasm Ghost][phasm] *                | J-UNIWARD/STC; SI-UNIWARD path and keyed-region shadows.                                                                        | Baseline output, including from progressive input; original Huffman tables with fallback. Metadata retained unless optimized away. Exact-length camera-container contract not established.                                                             |
| [Steghide 0.5.1][steghide-jpeg]       | Graph matching exchanges compatible samples, then modifies unmatched values; nonzero quantized DCT coefficients for JPEG.       | New libjpeg compressor, critical-parameter copy and `jpeg_write_coefficients`. The inspected writer does not copy arbitrary APP segments or trailing bytes. Coefficient writing is not pixel recompression.                                            |
| [OutGuess][outguess-jpeg]             | Redundant coefficient bits plus corrective changes to preserve frequency counts.                                                | The inspected handler reads raster scanlines and writes through a new compressor with quality settings. It reconstructs JPEG; no arbitrary APP/trailer copying path was found there.                                                                   |
| [Original F5][f5]                     | Permuted matrix coding and coefficient-magnitude reductions.                                                                    | Original Java implementation decompresses and recompresses input. This is an implementation property, not a requirement of matrix coding; see [F5 analysis, §5][f5-analysis].                                                                          |
| [J-UNIWARD reference method][uniward] | Wavelet-derived distortion costs for coefficient changes; practical coding minimizes that cost.                                 | An algorithm, not a desktop product or container-preservation promise. APP, trailer and camera-offset handling belongs to the implementation. [Reference code][f5].                                                                                    |
| [OpenPuff][openpuff]                  | Documented adaptive nonlinear embedding and whitening; decoy occupies noise space.                                              | Manual promises copying extra tags, chunks and bytes. Exact total length and validation/repair of camera offsets are not established; embedding engine is closed source.                                                                               |
| [Steg][steg]                          | JPEG “smart distribution” and component controls.                                                                               | Optional APPn and comment copying; exact-length output and camera-specific trailer repair unverified.                                                                                                                                                  |
| [PassLok-stego][passlok]              | F5-derived coefficient hiding; second-message support.                                                                          | Browser image input is encoded to a new JPEG or PNG; no camera-container preservation contract established.                                                                                                                                            |
| [Stegcore][othercore]                 | Documents JSteg-style JPEG embedding.                                                                                           | JPEG output supported; original camera-container and exact-length guarantees unverified.                                                                                                                                                               |
| [StegoForge][stegoforge]              | JPEG DCT method among several carrier-specific methods.                                                                         | JPEG output; exact original structure/length guarantees unverified.                                                                                                                                                                                    |
| [Steganographer][steganographer]      | Pixel LSB, appended data or robust DCT mode.                                                                                    | LSB mode refuses JPEG output; append mode keeps the input format; robust mode can output JPEG. These are different writing paths.                                                                                                                      |
| [Stegosuite][stegosuite-jpeg]         | F5 embedding.                                                                                                                   | Writes through the bundled pixel encoder from the original F5 code, so the image is compressed anew.                                                                                                                                                   |
| [JPHS][jphs]                          | Passphrase-keyed changes of quantized DCT coefficients.                                                                         | Writes coefficients through libjpeg's `jpeg_write_coefficients`; copying of APP segments and trailing data unverified.                                                                                                                                 |

Keeping dimensions, copying EXIF, retaining the original coefficient tables and preserving exact
byte length are different properties. APP-marker copying alone does not establish correct handling
of trailing previews, gain maps or their offsets. [libjpeg-turbo's usage guide][jpeg-usage] describes
coefficient processing and optional marker copying separately.

StegoCode's strict length policy is a layout contract, not validation of every unknown metadata
field. Unsupported structures are refused. Current limitations include progressive JPEG, Motion
Photo video and authenticated camera/C2PA files. Exact-length writing can fail; it does not prove
undetectability. Recompression and resizing can destroy records. See [Core limitations][core-limits].

## What distinguishes StegoCode in this review

No reviewed tool was found documenting the complete combination below. Individual features have
counterparts, as the tables show; this is not a claim of exhaustive novelty or security superiority.

| Capability                                                          | StegoCode | Closest documented overlap / remaining difference                                                                                   |
| ------------------------------------------------------------------- | :-------: | ----------------------------------------------------------------------------------------------------------------------------------- |
| Four record layouts, including a nested secret                      |     ✓     | Other tools offer decoys/additional messages; none of the reviewed ones nests a secret inside another record.                       |
| Selectable JPEG cost models, site rules and payload rate            |     ✓     | Phasm has adaptive UNIWARD/STC; algorithm choice alone is not unique.                                                               |
| Original-byte JPEG admission and explicit container/length policies |     ✓     | OpenPuff copies extra blocks; Phasm retains metadata; Steg copies selected markers. These are narrower documented contracts.        |
| All-carrier splitting and Shamir recovery                           |     ✓     | StegX shares the file itself. OpenPuff requires every carrier in order.                                                             |
| Independent PIM and memory profiles per password                    |     ✓     | StegX takes Argon2 time and memory costs through its Python API; PassLok has an effort setting. Separate decoy settings: not found. |
| Strict secret-memory and process checks for desktop hide/recovery   |     ✓     | StegX falls back to wiping if locking fails. JPHS tries to suppress core dumps. No other reviewed tool documents mandatory refusal. |
| Per-record capacity estimates and a technical job passport          |     ✓     | Competitors also expose capacity/analysis; this is part of the combined workflow, not a uniqueness claim.                           |

StegoCode still lacks features some competitors offer: non-JPEG carriers, verified Windows/macOS
releases, browser delivery, multifile records and a recompression-robust mode. StegX and Stegosuite
put several files in one record; Phasm documents robust modes; Steganographer documents signatures
and robust DCT mode; OpenPuff, DeepSound and StegoForge cover additional media. Their robustness
claims were not reproduced here. Other carrier formats and multifile records are planned for StegoCode.

## * Phasm detection result and evidence limits

The author's [Phasm Ghost paper][phasm-paper], §§VI-D and VII, evaluates the older direct-LSB
cost-pool shadow construction. With the primary password disclosed, a classifier distinguishes
one from two additional shadows with **AUC 0.870 [0.864, 0.877]**, on 1,496 grayscale examples.
AUC is not accuracy: this does not mean “87% of every Phasm file is detectable.” The paper also
reports detectors of message presence for its evaluated construction; presence and shadow count
are different tests. This is a reported result, not an experiment reproduced here or an independent
audit. The current README describes keyed-region STC shadows, so the old result must not be
presented as a measured break of that newer construction.

A decoy checkmark does not establish that another message remains undetectable after disclosing one
password. StegoCode also has no established statistical-undetectability or post-disclosure-deniability
proof. Its current Core is a research prototype; models and defaults remain subject to measurement.

## Scope of the review

Mutable project pages were consulted as retrieved on 2026-12-11 and 2026-12-12; the source code of
open projects was read at their main branches on 2026-12-12. The rows do not certify particular
release binaries. Xiao Steganography, S-Tools and QuickStego were also searched, but accessible
primary documentation was insufficient for feature rows. iSteg is a front end for OutGuess, which
has its own row. Text-only tools such as stegsnow, and analysis-only tools such as stegseek, zsteg
and Aletheia, are outside this embedder comparison; F5 and J-UNIWARD are included separately as
algorithm/implementation references. No software was installed or benchmarked for this review.

[core]: https://github.com/hobby-eng/stego-core#what-it-does
[core-shares]: https://github.com/hobby-eng/stego-core/blob/main/docs/TECHNICAL.md#any-k-of-n-photos
[core-limits]: https://github.com/hobby-eng/stego-core#limits
[protection]: https://github.com/hobby-eng/stego-core/blob/main/docs/TECHNICAL.md#protection
[phasm]: https://github.com/cgaffga/phasmcore
[phasm-kdf]: https://github.com/cgaffga/phasmcore/blob/main/src/stego/crypto.rs
[phasm-paper]: https://phasm.app/papers/phasm-ghost-paper.pdf
[steghide]: https://steghide.sourceforge.net/
[steghide-usage]: https://sources.debian.org/src/steghide/0.5.1-15/src/Session.cc/#L256
[steghide-kdf]: https://sources.debian.org/src/steghide/0.5.1-15/src/MCryptPP.cc/#L92
[steghide-jpeg]: https://sources.debian.org/src/steghide/0.5.1-5/src/JpegFile.cc/
[outguess]: https://github.com/resurrecting-open-source-projects/outguess
[outguess-manual]: https://raw.githubusercontent.com/resurrecting-open-source-projects/outguess/master/man/outguess.1
[outguess-kdf]: https://github.com/resurrecting-open-source-projects/outguess/blob/master/src/arc.c
[outguess-jpeg]: https://github.com/resurrecting-open-source-projects/outguess/blob/master/src/jpg.c
[openpuff]: https://www.embeddedsw.net/doc/OpenPuff_Help_EN.pdf
[openpuff-kdf]: https://github.com/tweqx/libObfuscate/blob/master/src/Multi.c
[openstego]: https://www.openstego.com/features
[openstego-crypto]: https://raw.githubusercontent.com/syvaidya/openstego/master/src/main/java/com/openstego/desktop/OpenStegoCrypto.java
[openstego-lsb]: https://raw.githubusercontent.com/syvaidya/openstego/master/src/main/java/com/openstego/desktop/plugin/lsb/LSBPlugin.java
[openstego-cli]: https://www.openstego.com/cmdline.html
[silenteye]: https://achorein.github.io/silenteye/
[silenteye-cli]: https://github.com/achorein/silenteye/blob/0.4/src/main.cpp
[silenteye-crypto]: https://github.com/achorein/silenteye/blob/0.4/src/modules/secryptoaes256/secryptoaes256.cpp
[silenteye-download]: https://achorein.github.io/silenteye/download/
[steg]: https://www.fabionet.org/content/description-and-features
[deepsound]: https://github.com/Jpinsoft/DeepSound
[deepsound-2]: https://ryan.govost.es/2018/deepsound/
[pictograph]: https://github.com/MrAdamBoyd/Pictograph
[pictograph-png]: https://github.com/MrAdamBoyd/Pictograph/blob/master/Project/Shared/PictographImageCoder.m
[rncryptor]: https://rncryptor.github.io/spec/
[passlok]: https://github.com/fruiz500/PassLok-stego
[passlok-second]: https://github.com/fruiz500/PassLok-stego/blob/master/lib/plstego.js
[passlok-kdf]: https://github.com/fruiz500/PassLok-stego/blob/master/lib/main.js
[stegx]: https://github.com/Delta-Sec/StegX
[stegx-split]: https://github.com/Delta-Sec/StegX/blob/main/src/stegx/cli.py#L759-L817
[stegx-combine]: https://github.com/Delta-Sec/StegX/blob/main/src/stegx/cli.py#L1136-L1167
[stegx-kdf]: https://github.com/Delta-Sec/StegX/blob/main/src/stegx/kdf.py
[stegoforge]: https://github.com/Nour833/StegoForge
[stegoforge-kdf]: https://github.com/Nour833/StegoForge/blob/main/core/crypto/kdf.py
[othercore]: https://github.com/The-Malware-Files/Stegcore
[othercore-kdf]: https://github.com/The-Malware-Files/Stegcore/blob/main/crates/engine/src/crypto.rs
[steganographer]: https://github.com/priyansh-anand/steganographer
[steganographer-kdf]: https://github.com/priyansh-anand/steganographer/blob/main/src/steganographer/crypto.py
[void]: https://github.com/ahmed-joma/VOID
[void-decoy]: https://github.com/ahmed-joma/VOID/blob/main/src/crypto.js#L47-L70
[void-app]: https://github.com/ahmed-joma/VOID/blob/main/src/app.js#L249-L254
[stegosuite]: https://codeberg.org/tob/stegosuite
[stegosuite-kali]: https://www.kali.org/tools/stegosuite/
[stegosuite-kdf]: https://sources.debian.org/src/stegosuite/0.9.4-1/src/main/java/org/stegosuite/util/CryptoUtils.java/
[stegosuite-jpeg]: https://sources.debian.org/src/stegosuite/0.9.4-1/src/main/java/org/stegosuite/image/embedding/jpg/JPGF5.java/
[jphs]: https://github.com/h3xx/jphs
[jphs-dump]: https://github.com/h3xx/jphs/blob/master/jphide.c
[jphs-win]: https://github.com/jjnzzz/jphide/blob/main/Readme.txt
[f5]: https://dde.binghamton.edu/download/stego_algorithms/
[f5-analysis]: https://ws.binghamton.edu/fridrich/Research/f5.pdf
[uniward]: https://link.springer.com/article/10.1186/1687-417X-2014-1
[jpeg-usage]: https://github.com/libjpeg-turbo/libjpeg-turbo/blob/main/doc/usage.txt
