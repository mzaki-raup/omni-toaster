# Spec — In-app updater

**Status:** approved · **Last updated:** 2026-12-02 · **ADR:** [ADR-010](../08-decisions.md)
**Owner crates:** `ot-core`, `ot-platform`, `ot-ui` · **Phase:** 9

## 1. Purpose

The app is portable: no installer, no package manager, nothing that would
update it from outside. The owner requires an in-app updater rather than asking
users to re-download a zip, so the updater is a **required Phase 9
deliverable**, not a nice-to-have.

## 2. User stories

- As **anyone**, I want the app to tell me a new version exists and to install
  it for me.
- As **the tinkerer**, I want an update to leave my `OmniToasterData/` folder
  untouched.
- As **anyone**, I want a failed update to leave me with a working app, not a
  half-replaced one.

## 3. The asset contract

Every release publishes exactly these, and the updater reads them **by name**
([09-ci-cd-and-releases.md](../09-ci-cd-and-releases.md)):

| Asset | The updater uses it for |
|---|---|
| `manifest.json` | The version, the channel, `min_supported_version`, `data_schema`, and each asset's size and SHA-256 |
| `manifest.json.minisig` | The minisign signature over `manifest.json` — checked **first**, against the public key embedded in the exe (`keys/minisign.pub`) |
| `OmniToaster.exe` | The bare executable it downloads and stages (the manifest's `assets["windows-x64"]`) |
| `OmniToaster-<version>-windows-x64.zip` | Not used by the updater; the manual path |
| `SHA256SUMS.txt` | Not used by the updater; the manual path |
| `CHANGELOG-<version>.md` | Not fetched; `notes_url` in the manifest is what the UI links to |

A release missing the first three reads as **"no installable release"** and the
user stays where they are. Renaming an asset is a breaking change needing a new
ADR.

## 3.1 Where a copy looks (FEAT-0077, ADR-024)

A copy updates from the forge it was built for: the release script bakes the
repository into the exe (`OMNITOASTER_RELEASE_REPO`), so a GitHub download looks at
GitHub's releases and a git.zacx.net download at git.zacx.net's, and a local build
at git.zacx.net. It is not a setting. `ot_update::check::Client` asks
`releases/latest` (stable only), reads the release in the one shape both forges
answer, compares its version with the running one **by semver**, and says whether it
is up to date, available, or newer but not installable (a release lacking the
manifest, its signature or the exe). It trusts nothing it reads: the answer is an
offer for the user to see, and what is installed is decided by the signed manifest
(§4, FEAT-0078).

## 3.2 What is built (FEAT-0078)

`ot-update` now carries steps 1 to 6 of the flow below, none of which installs
anything. `Client::verified_manifest` fetches the release's `manifest.json` and its
signature (each size-capped), verifies the signature with the embedded key **first**,
and only then reads the manifest strictly (schema 1, product, an https `windows-x64`
asset named `OmniToaster.exe` with a size up to 64 MB and a 64-digit lower-case
SHA-256); it then insists the manifest is for the release's version, **newer than the
running one** (a replayed old release is refused) and that the running copy is at
least `min_supported_version` (else the zip). `Downloader::download` reads the exe in
chunks into `cache/update/OmniToaster-<version>.exe.part`, checking the cancel flag
between chunks, abandoning it past the manifest's size, and renaming it only when its
length and digest both match; anything else deletes it. `stage` copies it to
`OmniToaster.exe.new` beside the running exe (through a `.part` name, re-checking the
digest of the copy) and says `NotWritable` when it cannot, so the pane can offer the
zip; it never elevates and never touches the running exe or `OmniToasterData/` beyond
`cache/update/`.

## 3.3 What is built (FEAT-0079): the swap, by an update helper

The crash supervisor of Phase 8 does not exist yet, so §5's "the supervisor swaps" is
built as a **one-shot helper**: the running (old) exe, started as
`OmniToaster.exe --apply-update --expect <version> --data-dir <d> -- <original args>`
by the program that staged the update, which then quits. The helper holds neither
single-instance name; it waits until both are free, renames itself to
`OmniToaster.exe.old`, renames `.new` into place, starts the new exe hidden with the
original arguments, and waits up to 30 seconds for `cache/update/confirmed` to name the
expected version. The new program writes that file at the end of start-up
(`update_helper::after_startup`) and then deletes `.old`. If it exits early, never
confirms, or confirms another version, the helper kills it, renames it to `.failed`,
puts `.old` back, starts the old program again and leaves `cache/update/rolled-back`
with the reason (read once). If the old program cannot be put back the outcome is
`Stuck` and the log names the two files to rename by hand. Nothing outside the exe's
own folder and `cache/update/` is touched; `OmniToasterData/` is otherwise untouched.
When Phase 8 builds the supervisor, it takes this role over and the helper goes.

## 3.4 What is built (FEAT-0080): Settings ▸ Updates

`ot-ui` carries the pane (`update_pane`) and the thread behind it (`update_service`).
The pane shows the running version, the forge this copy was built for (not editable),
**Check for Updates** (`[updates] enabled`, default on; off means the service sends
nothing, whatever was pressed a moment before), **Check automatically once a day**
(`automatic`, default off), **Check Now**, the last check's age, and what it found:
up to date, available (Download and Install, with the release's page as Release
Notes), not installable from here (its page), downloading with a progress bar and a
Cancel, or staged (Restart to Finish). Install verifies, downloads and stages
(FEAT-0078); Restart starts the update helper (FEAT-0079) with the command line this
copy was started with and quits. An update the helper rolled back is reported once,
the next time the pane is created. Every failure is one named sentence: unreachable
(naming the source), no release, rejected, bad download, folder not writable (the zip
is offered), too old to update in place, rolled back, or other (the log).

The service reads `settings.toml` before every request. An automatic check happens at
most once a day: the time of the last request, successful or not, is kept in
`cache/update/last-check`, and there is no retry loop. It never installs by itself:
`automatic` only looks. Cancelling stops a download between two chunks, and closing
the window cancels what is in flight.

## 4. The flow

```
1. Check      GET manifest.json for the channel          (on a schedule, or on demand)
2. Compare    manifest version vs the running version    (semver; never "newer string")
3. Verify     rsign signature over manifest.json          → fail closed
4. Download   OmniToaster.exe to  <data>/cache/update/    → size cap from the manifest
5. Verify     SHA-256 against the manifest                → fail closed, delete the file
6. Stage      write it beside the running exe as OmniToaster.exe.new
7. Hand over  the supervisor swaps and restarts the worker
8. Confirm    the new worker reports its version; on failure, roll back
```

**Fail closed at every verification step.** A signature or hash mismatch
deletes the download, logs the reason, and tells the user the update was
rejected — it never falls back to installing it anyway.

## 5. Why the supervisor does the swap

A running exe cannot replace itself on Windows — the file is locked while the
process runs, which is the same reason a release build fails with "Access is
denied" while an instance is open ([GOTCHAS.md](../GOTCHAS.md)). So:

- The **worker** downloads, verifies and stages `OmniToaster.exe.new`.
- It then asks the **supervisor** to apply it.
- The supervisor stops the worker, renames the current exe to
  `OmniToaster.exe.old`, renames `.new` into place, and starts the new worker.
- If the new worker fails to report its version within a timeout, the
  supervisor restores `.old` and restarts, then tells the user the update was
  rolled back.
- `.old` is deleted on the first successful run of the new version.

This makes the supervisor — which already exists for crash recovery
([specs/supervisor.md](supervisor.md)) — the only thing that touches the
executable.

## 6. What an update must never do

- Touch `OmniToasterData/` beyond `cache/update/`. Settings, reminders, the
  database, imported media and logs survive every update untouched.
- Run a migration. Migrations are the app's job on next start
  ([05-data-model-and-storage.md](../05-data-model-and-storage.md)), not the
  updater's.
- Require elevation. The folder is the user's; if it is not writable, the
  updater says so and offers the manual zip instead.
- Update silently. The user is told what version is being installed, and asked,
  unless they have turned on automatic updates.

## 7. Settings

Settings ▸ Logs and Updates: the current version, the channel (stable ·
prerelease), **Check Now**, the last check time and result, automatic updates
on or off, and a link to the release notes. The whole check can be turned off,
which stops the only outbound request this feature makes
([06-security-and-privacy.md](../06-security-and-privacy.md)).

## 8. Network behaviour

HTTPS only, a timeout, a response size cap, retry with backoff, and no polling
loop — a daily check at most, on a worker thread with blocking `ureq`, and
cancellable. The request sends the current version and channel and nothing
else.

## 9. Fluent keys

Prefix `update-`: available · up to date · checking · downloading with
progress · verifying · rejected (signature) · rejected (hash) · staged and
awaiting restart · rolled back · folder not writable · check disabled. Every
one in both languages, with sentence case
([10-i18n.md](../10-i18n.md)).

## 10. Verification

| Check | Asserts |
|---|---|
| Version comparison | semver ordering, including prereleases; an equal or older manifest offers nothing |
| Signature | a tampered `manifest.json` is rejected and nothing is downloaded |
| Hash | a corrupted download is rejected and deleted |
| Size cap | a response larger than the manifest claims is abandoned |
| Staging | `.new`, `.old` and the swap sequence, with the data folder untouched |
| Rollback | a new worker that fails to report its version is rolled back |
| Not writable | a read-only folder produces the manual-zip message, not a crash |
| Disabled | no outbound request is made when the check is off |

Then against a **real release** (Phase 9's exit criterion): the updater moves a
genuine published release forward, verifies its signature, and the data folder
is byte-identical afterwards except for `cache/update/`.

```bash
pwsh -File scripts/verify-release.ps1 -Tag v0.1.0
```

## 11. Open questions

1. ~~Whether the rsign public key is embedded in the exe or read from a file
   beside it.~~ **Settled:** embedded, and the same key committed as
   `keys/minisign.pub` for manual verification. A file beside the exe would be
   attacker-writable in a portable folder. `keys/README.md` covers rotation:
   ship the new public key one release early, signed with the old key.
2. Whether a prerelease channel is worth shipping in v1.0 or can wait. The
   `beta` channel already exists in the manifest and in
   `scripts/build-and-package.ps1`; the open part is only whether the UI
   exposes it.
3. ~~Whether the manifest should carry a minimum-version floor.~~ **Settled:**
   it does — `min_supported_version`, defaulting to `0.1.0`, bumped only when
   the updater protocol changes. An older copy is sent to the zip.
4. What `data_schema` in the manifest should make the updater do. It records
   the on-disk format version the build writes
   ([05-data-model-and-storage.md](../05-data-model-and-storage.md)); whether a
   forward jump should warn before updating is undecided.

## What is implemented (2026-12-02)

The updater is built, by FEAT-0077 to FEAT-0081 (2026-11-27 to 2026-11-30), and
§3.1 to §3.4 above are its as-built record:

- **The check** (§3.1, FEAT-0077, ADR-024): `ot_update::check::Client`, against
  the forge the copy was built for.
- **Verify, download, stage** (§3.2, FEAT-0078): the signed manifest first, then
  the exe by size and SHA-256, staged as `OmniToaster.exe.new`.
- **The swap** (§3.3, FEAT-0079): the one-shot update helper
  (`--apply-update`), with rollback. **This still differs from §5.** Phase 8's
  supervisor (FEAT-0094) now exists, but it did not take the swap over: the
  helper is still what replaces the exe (`crates/omnitoaster/src/update_helper.rs`,
  `ot_update::swap`), so §3.3's "the crash supervisor does not exist yet" is
  out of date and its "the helper goes" has not happened.
- **Settings ▸ Updates** (§3.4, FEAT-0080): the pane and its service. §7 calls
  the pane "Logs and Updates"; as built it is **Updates**, and there is no Logs
  pane.

**Not made** (Phase 9's exit criterion, §10): a clean install of the previous
release moved to the current one on a clean machine, and a tampered manifest
refused through the running app rather than in the tests. What was seen instead
is in FEAT-0008's notes in [TASKS.md](../TASKS.md): the owner's installed copy
updating itself in place on each release with its data intact.
