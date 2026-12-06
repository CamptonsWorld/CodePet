# Security

## Reporting a problem

Please report security issues privately with GitHub's **Report a vulnerability** button on this repository's Security
tab. If that isn't available to you, open an issue that says only "security report, please contact me" and we'll reach
out. Please don't post details in public issues. We aim to answer within a week.

## What Code Pet promises

- **Everything stays on your computer.** Chats, notes, documents and your pet live on your device. There is no Code Pet
  server, no account and no telemetry.
- **Sign-ins are never touched.** Code Pet never reads, stores or passes along your ChatGPT, Claude or Google sign-in.
  When it uses one of those, it starts the vendor's own program, which you signed in to yourself (wave 1).
- **Keys.** A key you add is sent only to the service it belongs to, in a header, and never written into exports, logs
  or the pet file. Today (wave 0) it is kept in the app's own storage on this device; wave 1 moves it to the Windows
  keychain.
- **Small powers.** The pet and chat windows can move, show, focus and close themselves and open each other. They get no
  shell, file, updater or process powers (`app/src-tauri/capabilities/pet.json`, checked by the test).
- **A pet file has no code in it.** Only data, shown as a preview before it is kept (wave 2).

## Supported versions

Code Pet has not had a release yet. Fixes go into the latest version only.
