# Code Pet: study plan

Status: planned (nothing built yet, waiting on Campton's go-ahead)   ·   Owner thread: "Plan Code Pet as its own project", TribeCode project, 2026-12-06

Related: TribeCode `docs/DESK-PET-PLAN.md` (the desk pet this grows from), `docs/DESIGN-PHILOSOPHY.md` §15 (small agent windows, from Lens Chat), `docs/DM-WINDOW-PLAN.md` (Tribe ID), `CAMPTON_PHILOSOPHY.md` (§4 pixel art, §7 AI tiers and the presence ladder, §12 this page's shape), Lens `docs/plans/pets.md` (Lens Pets, PetSpec, pet maker, pet chat).

## The ask

Campton, 2026-12-06, in full:

> Let's build out the desktop pet feature and call it Code Pet, and let's develop a stronger pixelated character version, character creation, similar to how agents work on our desktop. And upgrade our capacities of the standalone folder for Code Pet. And the idea here is to use a similar sleek design to Lens Chat for the original design iteration, and then have the Code Pet connect to the brain of ChatGPT, Claude, Gemini models effortlessly, headlessly, and with an user-friendly setup. And our similar design philosophy, including the design philosophy on my desktop that I use for all of my products. So we're going to build this out, create its own repository, and do Fable Pass's suggested features for this all-in-one desktop pet that you can chat to, that codes your apps, uses many versions of the Design Studio editors that Tribe Code uses, and a synchronized thing across everything, such as export and upload a Code Pet, and using Lens ID to log into certain things, because Lens is going to come with a lot of these products and be recommended by these products like Tribe Code, Code Pet, and Lens. Let's make this an individual project, create a handoff script, the new folder, the UI, the desktop, and let me know when to create that new session. All in one, suggest Fable Pass. Tell me to do things before you build it.

## What it's for

A person who wants one small, friendly AI on their desktop that is theirs. It has a pixel character they made, it sits in a corner, and when they press it a small, sleek chat opens. It thinks with the AI they already have (ChatGPT, Claude, Gemini, or a model on their own computer) with no keys to paste. It can build and change their apps in a folder they pick, and it opens the same editors TribeCode has when the work needs a bigger window. The pet is one file they can carry to TribeCode and Lens.

One line: **Code Pet is a desktop pet you chat with, that codes your apps, with a brain you already own.**

## Research

**What already exists in Campton's own products (read on 2026-12-06)**

| Where | What is there | What Code Pet takes |
|---|---|---|
| TribeCode `app/ui/deskpet.html/.js/.css` (about 740 lines) | The standalone desk pet chat: four brains, look by talking, chats, folders, documents, `/` commands. 133 checks pass. Never run inside Tauri or with a real brain. | The starting code. It moves to the new repo as wave 0. |
| TribeCode `app/ui/pixelportrait.js` | A 48x48 portrait from a picture or words, no AI, eight idle frames, text format, an AI polish hook. | The face. Code Pet adds a body. |
| TribeCode PR 33 (`claude/deskpet-entry`, not merged) | "Take it to the desktop" and "Open my desk pet" from a session helper. | The bridge from TribeCode into Code Pet. |
| Lens `docs/plans/pets.md` | A full-body pet from a small JSON (`PetSpec`): body plans, parts, 4-step colour ramps, about 19 poses, a six-step Pet maker, `.lenspet` export, MCP tools so Claude can make a pet react and speak. | The character model. Code Pet uses the same idea and stays file-compatible. |
| TribeCode office characters (`officelooks*`, `pixelpal.js`) | The pixel people that stand for agents in the office. | The "agents on our desktop" look Campton means. Same palette rules. |
| TribeCode studios (`sitestudio`, `sitedesigner`, `motionstudio`, `designflow`, `canvas/`, docs, sheets, slides, `appcreator`) | Plain JS and CSS editors, one pair of files each, no dependencies. | Reused as Code Pet's "Studios". |
| TribeCode `tribeid.js`, `server/identity.js` | Tribe ID: an Ed25519 key made on the device (`tc:z6Mk…`). | The base for Lens ID. "Lens ID" is not built in either codebase yet. |
| The philosophy on Campton's desktop | The same file as the repo's, one day older (it lacks §7.4 Sensing). | Followed. The newer copy should replace the desktop one. |
| `Desktop\CamptonPet\pet.json` + `Sheet2.png`, and the installed AgentPet app | A pet named Campton with a painted sprite sheet. | A real sheet to test "bring in a painted pet". |

**Connecting a brain with no keys (checked 2026-12-06 against each vendor's docs)**

| Brain | How it runs with no window | Sign-in | Honest limits |
|---|---|---|---|
| ChatGPT | The person's own Codex CLI: `codex exec --json "<ask>"` | Reuses the sign-in already saved by Codex ("Sign in with ChatGPT"). | OpenAI recommends an API key for unattended automation. This is a person at their desk, so it fits, but we never read or copy `~/.codex/auth.json`. |
| Claude | The person's own Claude Code: `claude -p "<ask>" --output-format stream-json` | Reuses the person's own Claude Code sign-in. | Anthropic's rules: an app may not collect, store or pass along Claude.ai sign-ins, and may not route requests through them. A person signing in to the unmodified Claude Code is allowed. An app launching that unmodified program is what TribeCode's helper already does, but the page does not name this case, so it is marked **open** and the key path is always offered beside it. |
| Gemini | The person's own Gemini CLI: `gemini -p "<ask>" --output-format stream-json` | Reuses a cached Google sign-in. A first sign-in cannot happen headless, so Code Pet opens the CLI's own sign-in once. | The Gemini CLI docs page carried a banner saying it was replaced by "Antigravity CLI" in June 2026. **Not confirmed.** Check which Google CLI is current before building this door. |
| On this computer | Ollama on `localhost` | None. | Needs a model downloaded. |
| Your own key | Claude, ChatGPT, Gemini or any service with the same chat format | A key, kept in the Windows keychain. | Costs the person money per use; say so. |
| No AI | The pet's own commands | None. | Always works. |

Rule that comes out of this: **Code Pet never touches a subscription sign-in.** It only starts the vendor's own program, which the person signed in to themselves. Sources: [Claude Code legal and compliance](https://code.claude.com/docs/en/legal-and-compliance), [Claude Code headless](https://code.claude.com/docs/en/headless), [Codex authentication](https://developers.openai.com/codex/auth), [Codex non-interactive mode](https://developers.openai.com/codex/noninteractive), [Gemini CLI headless](https://geminicli.com/docs/cli/headless/).

**Other pets** (from the desk pet plan, not re-checked): OpenPets (MIT, agents drive the pet over local MCP), lil-buddy (MIT, Tauri 2), Shimeji, VPet, Codex pets. Patterns only, no code copied.

## Gaps filled

- **Setup in one screen.** "Find my AIs" looks for Codex, Claude Code, the Google CLI and Ollama on the computer and lists what it found, each with one Connect button. Nothing found is fine: the pet still works with no AI and says how to add one.
- **Say who answered,** under every answer: No AI · On this computer · Your ChatGPT · Your Claude · Your Gemini · Your key.
- **Coding is a plan first.** The pet shows what it will change, in which folder. The person presses Run. It may only write inside the folder the person picked. A checkpoint is saved before each run, so Undo puts every file back.
- **Approval cards** for anything that installs, deletes, publishes, sends or signs in. The pet never approves itself.
- **Costs.** Subscription brains say "uses your ChatGPT plan's limits". Key brains say "this costs money on your key". Off until the person connects.
- **Calm.** Starts at Passive on the presence ladder. Hides for fullscreen apps, games and screen shares; rests in meetings and Do Not Disturb.
- **Secrets.** Keys live in the Windows keychain. Exports, logs and the pet file never hold a key or a sign-in.
- **A pet file has no code in it.** Only data (looks, personality, notes the person chose to include). Importing one shows a preview before it is kept.
- **Memory you can see.** Notes only when asked, listed, each removable. "Forget everything" always works.
- **Reduced motion, 4.5:1 contrast, 36px targets, works at 340px wide.**
- **Windows first.** macOS and Linux later (see-through windows need extra work on macOS).
- **Updates.** Signed updates from GitHub Releases, with a start-up check so a broken build never reaches people.

## Design

**Look.** Lens Chat as the first design: the pet is the header (face, name, one status line), almost everything monochrome, one accent colour, two bubble kinds, one input well, a 2x2 "things to try" on an empty chat. Flat matte, no glow, blur or shadow. Tokens only. All of `DESIGN-PHILOSOPHY.md` §15 carries over word for word.

**Four surfaces, one pet**

| Surface | What it is |
|---|---|
| The pet | The character on the desktop. A small matte tile at first (wave 1), a free-standing character that sits on the taskbar edge later (wave 4). Press to open the chat. |
| The chat | The small Lens Chat-style window. Chats, folders, documents, `/` commands, brain line in the header. |
| The maker | Character creation, full window, one idea per step. |
| Studios | A larger window that holds one TribeCode editor at a time, opened by the pet or by the person. |

**Character creation ("a stronger pixel character")**

A Code Pet is one small data file, the **pet spec**, and the app draws everything from it.

- **Face:** the 48x48 portrait TribeCode makes today (from a picture, from words, or a built-in).
- **Body (new):** a full character on a 32x32 or 48x48 grid, built from a body plan (person, cat, fox, robot, slime, dragon, moth…), parts (hair, ears, tail, hat, scarf, tool), and colours. 4-step colour ramps with hue shift, coloured outlines, light from the top left, at most 16 colours. No random noise.
- **Poses:** idle, blink, look, walk, sit, sleep, think, work (typing), ask (needs you), happy, oops, wave, drag.
- **Maker steps:** Start (a starter, Roll, describe it, or from a picture) → Shape → Colours → Details → Personality → Meet (every pose on one sheet, then Adopt).
- **Three ways in, by AI tier:** no AI (pick, roll, tweak, simple words through a keyword map) · your brain fills in the spec from a description · bring a painted sprite sheet.
- **Matches Lens.** The spec is kept compatible with Lens's `PetSpec`, so a `.lenspet` opens in Code Pet and the other way round.

**Coding your apps**

- The person picks a project folder once. The pet shows it in the header line ("In: my-app").
- "Build me a to-do app" or "fix the login button" becomes a plan, then Run. The work is done by the connected brain's own agent mode (Codex and Claude Code both edit files, run commands in a sandbox and report each step as events Code Pet can show).
- While it works the pet types; when it needs an OK it looks up; when done it is pleased. Steps appear as one short line each, with "Show changes" and Undo.
- "See it" opens the app in a preview. "Open the folder" opens it in Explorer.
- With no coding brain connected, it starts the person from a template and says plainly that building needs a brain.

**Studios (TribeCode's editors, reused)**

First set: Site Studio, Design canvas, Motion Studio, Docs, Sheets, Slides, App creator. Each opens in the Studios window on the project folder's own files. The pet's chat stays docked at the side and can act on the open editor with the same undoable commands a person uses.

How the code is shared (**open**, recommendation first):

1. **Recommended: a shared folder kept by a script.** TribeCode stays the one source. `scripts/sync-kit.js` in Code Pet copies a named list of editor files from a TribeCode checkout into `kit/` and records the version. Simple, no new repo, one place to fix a bug.
2. Later, when three products use it: move those files to their own repo ("campton-kit") that TribeCode, Code Pet and Lens all pull from.
3. Not recommended: copying by hand. Two copies drift, which is the "two features doing the same job" bug.

**Export, upload and sync**

- **One pet file: `.codepet`.** Plain JSON you can read: the pet spec, the look (accent, tint, dark or light), the personality text, and only the notes the person ticks. A painted sheet rides inside as a PNG. Never a key, a sign-in or a chat unless the person adds chats on purpose.
- **Export** from the pet's menu. **Bring one in** by dropping the file on the pet, or from the maker. Always a preview first.
- **TribeCode:** "Take it to the desktop" (PR 33) hands a helper to Code Pet as a `.codepet`. A session's "Your AI helper" can load one.
- **Lens:** a `.codepet` becomes a Lens pet, and a `.lenspet` becomes a Code Pet.
- **Sync, with no Campton server:** (1) the file itself, (2) a folder the person picks (their own OneDrive, Drive or a private GitHub repo) that each product watches, (3) later, device to device with Lens ID. Nothing is hosted by us, which keeps "Yours" and "no telemetry" true.

**Lens ID**

- Today only **Tribe ID** exists: a key made on the device, with the public half as the ID (`tc:z6Mk…`). No password, no email, no server.
- Proposal: **Lens ID is the family name for that same key.** One ID per person, made on first use by whichever product they open first, shown in all three. "Sign in with Lens ID" means the product asks the ID to sign a one-time challenge. Tribe IDs keep working as Lens IDs.
- What it unlocks: your pets and looks follow you; your pet is signed as yours when you share it; later, trading pets with friends and device-to-device sync.
- Moving the ID to a second device needs a careful design (a QR code or a short code between devices, never a copy of the key through a server). That is its own study plan before it is built.
- **Open:** the name ("Lens ID" everywhere, or "Tribe ID" inside TribeCode), and which repo owns the shared ID code.

## Fable pass: suggested features

In the order they would earn their place. **First** = in the first release.

1. **Find my AIs** (First). One screen, one press per brain, no keys.
2. **The pet shows the work** (First). Typing, thinking, needs you, done. You can see what your AI is doing without opening anything.
3. **Plan, Run, Undo for code** (First). With a checkpoint before every run.
4. **Character maker with a body and poses** (First, no-AI and describe-it routes).
5. **One pet file** (First). Export and bring in.
6. **Needs you, across the screen.** The one pose allowed to catch the eye, when a coding run is waiting on an OK.
7. **Watch a folder.** The pet notices a failing test or a finished build and says one line. Off by default.
8. **Claude Code and Codex can drive the pet** over a local MCP tool (`pet_react`, `pet_say`), so the pet reacts to work started outside it.
9. **Skills as cards.** "Make a website", "Fix a bug", "Explain this file", "Make a logo": each a short recipe that works at the lowest tier it can.
10. **Hand off to the big app.** "Open this in TribeCode" when friends should join; "Ask Lens Magic" when it is a Windows job. Each product recommends the others in one quiet line, never an ad.
11. **Several pets, one at a time on screen.** A shelf. Each pet can have its own brain and its own project.
12. **Pets with jobs.** A coder pet, a designer pet, a writer pet: same app, different starting skills and Studio.
13. **Teach as it goes.** One line on what it did and where to find it.
14. **Voice,** push-to-talk only, under the Sensing rules (§7.4). Later.
15. **A pet gallery** of starter pets as files in the repo, which people add to by pull request. No hosted store.
16. **Phone remote.** See what the pet is doing and approve from a phone, through Lens Mobile or TribeCode's phone layout. Later.
17. **Daily note.** One line a day at most ("Yesterday we fixed 3 things in my-app"), off by default.
18. **Cut:** the copy-and-paste brain per message. With headless brains it is no longer needed for chat; keep it only for bringing a personality over from ChatGPT or Claude.
19. **Cut:** roaming and Showtime until the calm version is proved on a real PC.

## Waves

- [ ] **Wave 0: its own home.** New repo and folder (layout below). Move the desk pet files over, rename to Code Pet, add the Tauri 2 shell, tests, CI that builds a Windows installer, the philosophy and agent guide files. Done when the existing 133 checks pass in the new repo and the app opens on Campton's PC.
- [ ] **Wave 1: brains with no keys.** Find my AIs; Codex, Claude Code, Google CLI and Ollama doors; key door with the Windows keychain; the tier line. Done when each brain answers on Campton's PC.
- [ ] **Wave 2: the character.** Pet spec, body generator, poses, the maker, `.codepet` export and bring in, `.lenspet` compatibility.
- [ ] **Wave 3: it codes.** Project folder, plan and Run, step lines, checkpoints and Undo, preview, approval cards.
- [ ] **Wave 4: Studios.** The kit sync script, the Studios window, the first three editors (Site Studio, Design canvas, Docs), the pet acting on an open editor.
- [ ] **Wave 5: across products.** TribeCode "Take it to the desktop" lands in Code Pet; Lens import and export; Lens ID shown and used to sign pet files; folder sync.
- [ ] **Wave 6: livelier and lighter.** Free-standing character on the taskbar edge, Lively level, local MCP tools, several pets, calm-down rules, tray and start with the computer.

Each wave ends merged, with a Fable pass for bugs and suggestions, and a note of what was and was not checked on a real PC.

## Folder layout (the new repo)

```
codepet/
  README.md                 what it is, how to run it
  AGENTS.md                 rules for any AI working here
  CAMPTON_PHILOSOPHY.md     the shared philosophy (same file as Lens and TribeCode)
  HANDOFF.md                where things stand, for the next session
  CHANGELOG.md  LICENSE  NOTICE  SECURITY.md
  docs/
    CODE-PET-PLAN.md        this page
    DESIGN.md               Code Pet's own look rules (starts as DESIGN-PHILOSOPHY §15)
    CLAIMS.md               every public claim and its proof
    ai/                     the map for agents: what Code Pet can do and where
    screenshots/
  app/
    ui/                     plain JS and CSS, one pair per feature
      pet.*                 the pet on the desktop
      chat.*                the chat window
      maker.*               character creation
      brains.*              Find my AIs and brain settings
      code.*                plan, run, steps, undo
      studios.*             the Studios window
      pixel/                portrait and body generators, pet spec
      assets/pets/          starter pets
      tokens.css  motion.css
    kit/                    editors copied from TribeCode by scripts/sync-kit.js (never edited here)
    src-tauri/              the small Rust shell: windows, tray, keychain, starting the AI programs
    test/                   one test per feature
  pets/                     the starter gallery, as .codepet files
  scripts/                  sync-kit.js, dev helpers
  site/                     the one-page website
  .github/workflows/        cheap checks on every push, the installer build on release
```

On Campton's PC: `C:\Users\campw\Desktop\Code Pet\` with `code\` (the repo), `Test\` (the running test copy) and `Pets\` (his own pet files, CamptonPet included).

## Decisions

- 2026-12-06 **Decided (carried from the desk pet plan):** Tauri 2 shell, plain web surfaces, no all-Rust rewrite.
- 2026-12-06 **Decided:** Code Pet never reads, stores or passes along a subscription sign-in; it starts the vendor's own program.
- 2026-12-06 **Decided:** no Campton-hosted server for sync or accounts.
- **Open:** repo name (`CamptonsWorld/codepet` suggested) and whether it starts public or private.
- **Open:** "Lens ID" as the one name across products.
- **Open:** how the editors are shared (sync script recommended).
- **Open:** Claude through the person's own Claude Code launched by Code Pet. Likely fine, not named in Anthropic's page.
- **Open:** which Google CLI is current.
- **Open:** whether the desk pet stays inside TribeCode as well, or TribeCode only links to Code Pet (recommended: TribeCode keeps a thin "Open my Code Pet" entry and the code lives in one place).

## Proof

Nothing built. Read and checked for this plan: TribeCode `main` and PR 33, the philosophy file on Campton's desktop, Lens's pets plan on the desktop copy, and the four vendor docs pages linked above. Not checked: any brain on a real PC, the desk pet inside Tauri, the Google CLI's current name.

## Wave 0 notes (2026-12-06)

- The repo was made by Campton as `CamptonsWorld/CodePet` (capital C and P), and it is **public** today. Whether it stays public is still Campton's call.
- What wave 0 did, what was checked and what was not: see `HANDOFF.md` ("Where things stand").
