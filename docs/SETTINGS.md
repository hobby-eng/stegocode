# Settings guide

What each setting in StegoCode does, its range and default, what it changes in room and
detectability, and what to choose. The help markers (?) in the window link to these sections.

StegoCode is a prototype. The core's defaults are provisional until the detectability measurements
name the best choices. StegoCode starts with the With decoy mode under J-UNIWARD and grow1;
**Reset all to defaults** in the settings dialog brings back that start-up state.

Where each setting is in the window:

<!-- features:index -->
<!-- Written by `cargo xtask features` from src/features.rs; edit that file, not this. -->

- [Memory level](#memory-level): Password work factors, in Secret and Decoy cards.
- [Record mode](#record-mode): Record, in Stego settings; settings dialog.
- [Distribution](#distribution): Distribution, in Stego settings; settings dialog.
- [Cost model](#cost-model): Cost model, in Stego settings, Advanced; settings dialog.
- [Site rule](#site-rule): Site rule, in Stego settings, Advanced; settings dialog.
- [Payload rate](#payload-rate): Payload rate α, in Stego settings, Advanced; settings dialog.
- [JPEG length policy](#jpeg-length-policy): JPEG length policy, in Stego settings, Advanced; settings dialog.
- [J-UNIWARD sigma exponent](#j-uniward-sigma-exponent): Cost tuning, in Settings dialog, Advanced.
- [Cipher](#cipher): Cipher, in Settings dialog.
- [Worker threads](#worker-threads): Worker threads, in Settings dialog, Advanced.
- [Profile](#profile): Profile, in Settings dialog.
- [Locked memory](#locked-memory): Prepare memory…, in Tools menu; startup memory dialog.

<!-- /features:index -->

## Record mode

How a photo carries the records.

- **Standard**: one record, written with ±1 changes chosen by a syndrome-trellis code. The most
  room; one password opens it.
- **With decoy**: a decoy message with its own password; the secret hides in the directions of the
  decoy's changes. The secret is small: about 5 % of the decoy's bits, at most 8,192 bits per
  photo. The decoy is padded to the photo's recommended room.
- **Decoy with a secret inside**: the decoy is a standard record whose padding of at least a quarter
  holds the secret, sealed under its own password. The secret is up to about two thirds of the
  decoy's size; a short decoy has no room for one.
- **Decoy and a separate secret**: two records, each opened by its own password; the secret may be
  of any size the photo holds.

With decoy is designed so that whoever has only the decoy password cannot tell that a secret
exists; its proof is still to be written. With a secret inside, the decoy password can tell the
nested form but not whether a secret is in it. With a separate secret, whoever holds the original
photo can count more changes than the decoy needs.

Default: StegoCode starts with With decoy; the core's own default is Standard. Choose Standard when
you do not need a password you can give away.

## Distribution

How one message is spread over several photos.

- **All photos**: the message is cut into parts in proportion to each photo's room. Reading needs
  every photo, in any order. Up to 256 photos.
- **Any k of n**: the message is encrypted once; the ciphertext is cut into n Reed–Solomon pieces,
  any k of which rebuild it, and the key is split with Shamir's secret sharing. Fewer than k photos
  say nothing about the key. For 2 to 16 photos.

With any k of n, each photo carries about 1/k of the message, and the smallest photo bounds the
room, since the pieces are of equal size. Only such a set can be given another photo later; a set
that needs every photo cannot grow.

Default: all photos. Choose any k of n when a photo may be lost.

## Cost model

Decides where a change is least visible: each site gets a price, and the coder finds the changes of
least total price. The reader never needs the model, and the model does not change the room.

- **J-UNIWARD** (Holub, Fridrich and Denemark, 2014): wavelet residuals of the decoded image.
- **J-MiPOD** (Cogranne, Giboulot and Bas, 2021): a statistical model of the photo's noise.
- **J-CRFW** (Pan et al., 2024): J-MiPOD with the correlation between neighbouring blocks.
- **UERD** (Guo et al., 2015): block energy; the fastest. It is outdated, easier to detect and not
  recommended.

J-MiPOD and J-CRFW take more memory while they price, about 40 bytes per site against 30.

Default: J-UNIWARD, provisional until the measurements. Keep it.

## Site rule

Which luminance coefficients may change, and how.

- **frozen1**: coefficients of magnitude 2 or more change both ways; ones and zeros never do.
- **grow1**: every non-zero coefficient may change; a 1 only grows to 2.
- **keep2**: only coefficients of magnitude 2 or more; a 2 only grows.
- **full**: every coefficient changes both ways, zeros included, as J-UNIWARD was published.
- **hfz6**, **hfz8**, **hfz10**: as full, but a zero changes only at frequencies with u + v below
  6, 8 or 10.
- **shrink1**: zeros never grow; a 1 may grow, and in each block the cheapest 1 may become 0.
- **ones10**: zeros never change; at most a tenth of each block's ones change, either way.

The rules that change zeros (full, the hfz rules, shrink1 and ones10) need a photo whose Huffman
tables code every run and size, as the standard tables do; a photo with tables made for its own
symbols refuses them. A rule over every AC position needs more memory and time.

Default: the core's is frozen1; StegoCode starts with grow1, the only rule the With decoy mode
uses. Which rule hides best is not measured yet; keep the default.

## Payload rate

The planned rate α: record bits per non-zero AC coefficient. The recommended room is the largest
message at this rate; in the With decoy mode the decoy is padded to it. The maximum room is 0.25
bits per site that the record may change, and writing refuses above 0.5.

Range 0.001 to 1.000 in steps of 0.001. Default 0.050, provisional until the measurements set it.

A higher rate gives more room and makes the photo easier to detect. Published results find
J-UNIWARD hard to detect around 0.05 bits per non-zero coefficient and much easier at 0.2 to 0.4.
Use up to 0.05; above 0.1 is riskier, and above 0.2 is not recommended.

## J-UNIWARD sigma exponent

E of J-UNIWARD's stabilizing constant σ = 2^E, in place of the published 2^−6. It changes which
coefficients the coder picks, never what a reader needs. Only J-UNIWARD uses it; with another cost
model the window leaves it out.

Range −12 to −2. Default −6, the published value. The measurements test −8 and −4; keep −6 unless
you follow a measurement.

## Zero transitions (mul0)

How many times dearer a change that makes or removes a zero is. It acts only under a rule that
lets zeros change or ones reach zero.

Range 0.001 to 1000, with at most three decimals. Default 1, which changes nothing. Any value other
than 1 for mul0, mul12 or mul21 takes about 38 bytes per site against 30. The measurements test
mul0=4 under full and the hfz rules; keep 1 unless you follow a measurement.

## Magnitude 1 to 2 (mul12)

How many times dearer a change from one to two is.

Range 0.001 to 1000, with at most three decimals. Default 1, which changes nothing. The
measurements test mul12=1.5 with eight balancing rounds in the With decoy mode; keep 1 unless you
follow a measurement.

## Magnitude 2 to 1 (mul21)

How many times dearer a change from two to one is.

Range 0.001 to 1000, with at most three decimals. Default 1, which changes nothing. Keep 1 unless
you follow a measurement.

## Block penalty (comp)

K: a change out of magnitude class 0, 1 or 2 in a block that holds n coefficients of that class
costs 1 + K / max(1, n) times more, so a class that a block holds little of is dear to leave.

Range 0 to 1000. Default 0, which changes nothing. The measurements test comp=2; keep 0 unless you
follow a measurement.

## Balancing rounds (loop)

Rounds that hold the count of every magnitude class, 0 to 5 one by one and 6 and more together, at
every frequency. The costs of the round with the lowest expected shift are kept, so the rounds
never make it worse.

Range 0 to 32. Default 0. Rounds take about 51 bytes per site against 30, and more time: four
rounds took 0.52 GB at 9 megapixels against 0.21 GB without. The measurements test eight rounds;
keep 0 unless you follow a measurement.

## JPEG length policy

Whether a written photo keeps the original's exact file size, so that nothing after the image
moves: previews, gain maps, vendor data and the memory some cameras leave in the file.

- **plain**: only a plain JPEG with nothing but its image; any other photo is refused.
- **strict**: nothing outside the image changes but a true table of restart places; the size is
  kept only where something must stay in place, and photos with data kept as found are refused.
- **always**: every photo keeps its size; data the core does not know is kept as it is.
- **auto**: the size is kept where a new size would give the change away or stop writing.
- **free**: the size may change; a photo that needs it kept is refused. For measurements.

Keeping the size moves some colour coefficients by one; what that costs in detectability is still
to be measured. Default auto. Keep it.

## Worker threads

Threads a job may use. **Auto** takes the processor's cores, capped by free memory and by 64: each
thread beyond the first takes about 1 MiB in the coder and a 1 MiB protected stack, and together
they may take at most a tenth of the free memory. A manual value from 1 to 64 is in Advanced.

The written files are the same for any value; more threads finish sooner. Default Auto. Keep it.

## Cipher

XChaCha20-Poly1305 encrypts each record. Argon2id turns the password into a root key, and
HKDF-SHA-256 derives a key for each layer. The cipher is fixed by the record format; the window
shows it for reference.

## PIM

Multiplies the Argon2id passes: 3 × (PIM + 1). Each password has its own.

Range 0 to 1023. Default 0, which gives 3 passes. Twice the passes takes about twice as long, for
every guess and for every honest read alike; a factor of 1,024 adds only ten bits while it turns
seconds into hours. The PIM is not stored in the photo: whoever reads must enter the same one.

## Memory level

The Argon2id memory: 128, 192, 256, 384, 512 and 768 MiB, 1 GiB and so on, up to 3 TiB at level 29.
Each password has its own.

Range 0 to 29. Default 0. A higher level makes every guess dearer and needs that memory to read.
Level 0 opens on phones and in browsers; a browser cannot go past about 2 GiB (level 8). The level is
not stored in the photo: whoever reads must enter the same one. Choose the highest level that every
device that must read can afford.

## Locked memory

StegoCode keeps every secret, and the key stretch's memory (128 MiB at level 0), in pages locked in
RAM. Linux allows a process to lock only up to its locked-memory limit, often 8 MiB. When the limit is
too low, the startup dialog offers three ways:

- **Continue to StegoCode** (the default): StegoCode raises the limit for one run and opens a new
  window. If the limit cannot be raised by StegoCode itself, the system asks for your password
  (`pkexec`, or `sudo` from a terminal). System settings stay unchanged.
- **Continue without locked memory**: no password is asked. Secrets and the key stretch's memory then
  need not be locked; StegoCode still locks what the limit allows. Every other protection stays on:
  the no-swap scope, core dumps off, no reading by other programs, the startup trace check, a fresh
  isolated worker for each job and wiping after use. What is lost: locking as a second barrier
  should swap ever be allowed for StegoCode, and secrets beyond the limit lie in ordinary pages, not
  in Linux's secret memory, which the kernel keeps out of its own map. Hibernation writes locked
  memory too, so it does not change. Higher memory levels can run, as their memory no longer has to
  be locked. The window and the reports of hiding, recovering, capacity and adding a photo say that
  locked memory is off. The choice lasts until the window closes; the next window asks again, also
  inside Medley. Linux only: on Windows and macOS secret entry is closed, so neither choice is shown.
- **Close**: secret entry stays closed.

To skip the question for good, an administrator can raise your limit once, in a file such as
`/etc/security/limits.d/stegocode.conf`, with your user name and the limit in KiB (here 4 GiB):

```text
yourname  -  memlock  4194304
```

Log out and in again. Desktops that start programs through the systemd user manager may also need
`DefaultLimitMEMLOCK=4G` in a file under `/etc/systemd/system.conf.d/`. StegoCode then starts
without asking.

## Profile

The method as one line, `MODE/RULE/MODEL[,KEY=VALUE…]`, such as `decoy/grow1/juniward`: the tuning
keys, `rate=` and `length=`, each only when it differs from the default. Distribution and threads
belong to a job and are left out, and the line holds no passwords or work factors.

**Copy** puts the line on the clipboard. **Paste** sets every control it names. A line with an
unknown mode, rule or model, a rule its mode does not use, a rate or tuning out of range, or σ under
another cost model is refused and changes nothing.

**Measured profile** lists the 37 profiles the detectability measurements test: every site rule
under J-UNIWARD, every cost model, the tunings screened and every mode. Choosing one sets the method,
with the rate and length at the core's defaults. **Custom** means the settings in force are none of
them.
