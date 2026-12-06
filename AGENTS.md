# Notes for AI agents working on Code Pet

Read these before you change code:

- `HANDOFF.md`: where things stand and the rules for this project.
- `docs/CODE-PET-PLAN.md`: the study plan. The waves, the decisions and what is still open.
- `CAMPTON_PHILOSOPHY.md`: how Campton makes products (the same file lives in Lens and TribeCode). Every new feature
  gets a study plan `.md` in `docs/` before it is built (§12).
- `docs/DESIGN.md`: Code Pet's look rules and the check to run before you finish.

Rules:

- Plain words in the app and in reports. Campton's time zone is America/Phoenix.
- Commits are authored as CamptonsWorld. Ask before anything that cannot be undone (a merge that makes a release,
  deleting, publishing).
- Never read, store or pass along anyone's ChatGPT, Claude or Google sign-in. Start the vendor's own program instead.
- No telemetry, no hosted copy of anyone's work. Keys only in the Windows keychain (wave 1 builds this).
- Campton's PC: files only (stage, compare, commit back). Never control the desktop.
- Every wave ends with a Fable pass: bugs found and fixed, then suggestions in order, and a note of what was and was not
  checked on a real PC.

Building UI:

- Plain browser JS and CSS, no npm dependencies in the app, no frameworks. One JS/CSS pair per feature in `app/ui`,
  each JS file an IIFE that exposes one `window.X` (the chat is `window.CodePet`).
- Use `var(--token)`. Never hardcode a palette hex or a raw duration. Flat matte: 1px borders, depth from luminance
  steps only. No glows, shadows, blur or gradients. Respect `prefers-reduced-motion`.
- `app/kit/` holds editors copied from TribeCode by `scripts/sync-kit.js` (wave 4). Never edit them here; fix them in
  TribeCode and sync.
- Every feature gets a Playwright test in `app/test/` and a line in `package.json` `test` and in `ci.yml`.

Testing and builds:

- Run tests one at a time: `node app/test/chat_test.js`. Add `--shots docs/screenshots` to redraw the screenshots, and
  look at them.
- Every push and pull request runs the cheap checks (`.github/workflows/ci.yml`).
- The Windows installer builds on GitHub only (`.github/workflows/installer.yml`): by hand from the Actions tab, on a
  `v*` tag, or on a pull request that changes `app/src-tauri/`. Don't build installers on every push.
