# Code Pet handoff

For the first session of the new **Code Pet** project. Paste this into the first message, or keep it as `HANDOFF.md` at the root of the new repo.

## Where things stand (updated 2026-12-06, after wave 0)

- Wave 0 is in one pull request, not merged yet. It is waiting for Campton to look before wave 1.
- The chat is `app/ui/chat.html` (`?pet=1` gives the pet alone). Its test is `node app/test/chat_test.js`: 133 checks, passing in the cloud.
- The desktop shell is `app/src-tauri/` (Tauri 2). It opens the chat; the pet button in the chat opens the pet tile.
- The Windows installer is built by `.github/workflows/installer.yml`, only when someone runs it by hand (Actions > Windows installer > Run workflow), pushes a `v*` tag, or opens a pull request that changes the shell (`app/src-tauri/`). Every push runs only the cheap checks (`ci.yml`).
- **Not checked on a real PC yet:** the app opening, the pet window, dragging, the installer. Nothing has run inside Tauri on Windows.
- `deskpetlink.js` (TribeCode PR 33) was not copied: it is TribeCode's side of the bridge and lands in wave 5 as a `.codepet` handoff.

## What Code Pet is

A desktop pet you chat with, that codes your apps, with a brain you already own (ChatGPT, Claude, Gemini, a local model, or none). It grew out of TribeCode's desk pet. It is its own product and its own repo.

## Read first, in this order

1. `docs/CODE-PET-PLAN.md`: the study plan. The waves, the decisions and what is still open.
2. `CAMPTON_PHILOSOPHY.md`: how every Campton product is made. §12: a study plan before any new feature.
3. In TribeCode (`CamptonsWorld/tribecode`): `docs/DESIGN-PHILOSOPHY.md` §15 (small agent windows) and §14 (the check before finishing), `docs/DESK-PET-PLAN.md`, `docs/DM-WINDOW-PLAN.md` (Tribe ID).
4. In Lens (on Campton's PC, `Desktop\LensUI-fixes\docs\plans\pets.md`): PetSpec, the pet maker, pet chat.

## Where the starting code is

All in `CamptonsWorld/tribecode`, branch `main` unless noted:

- `app/ui/deskpet.html`, `deskpet.js`, `deskpet.css`: the chat and the pet window.
- `app/ui/pixelportrait.js`, `pixelportrait-data.js`, `app/ui/assets/pets/`: the portrait maker and Nova and Lumina.
- `app/test/deskpet_test.js`: 133 checks.
- `app/src-tauri/capabilities/deskpet.json`: what the pet windows may do.
- PR 33 (`claude/deskpet-entry`): `app/ui/deskpetlink.js`, the entry from a session helper. Not merged when this was written.

## First job: wave 0

1. Make the folder layout from the plan in the new repo.
2. Copy the files above in, rename desk pet to Code Pet, keep the tests passing.
3. Add the Tauri 2 shell and a workflow that builds a Windows installer.
4. Open one pull request. Say what was checked on a real PC and what was not.

Then stop and show Campton before wave 1.

## Rules

- Plain words, short reports. Campton's time zone is America/Phoenix.
- Ask before anything that cannot be undone: merging into main if that makes a release, deleting, publishing.
- Campton's PC: files only (stage, compare, commit back). Never control the desktop.
- Commits are authored as CamptonsWorld.
- Never read, store or pass along anyone's ChatGPT, Claude or Google sign-in. Start the vendor's own program instead.
- No telemetry. No hosted copy of anyone's work. Keys only in the Windows keychain.
- Run tests one at a time. Heavy builds run on GitHub, not on every push.
- Every wave ends with a Fable pass: bugs found and fixed, then suggestions in order.

## Open, for Campton

Repo public or private · "Lens ID" as the one name · how editors are shared with TribeCode · whether TribeCode keeps its own desk pet code.
