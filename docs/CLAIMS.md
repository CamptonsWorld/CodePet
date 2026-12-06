# Claims

Every public claim Code Pet makes, and its proof. A claim without proof is not made.

| Claim | Proof | Checked |
|---|---|---|
| Works with no AI | `app/test/chat_test.js`: the first screen, look by talking, commands, notes, documents with no brain | Cloud, 2026-12-06 |
| Says who answered | `chat_test.js`: the tier label under each answer (No AI, Your key, On this computer, Pasted by you) | Cloud, 2026-12-06 |
| A key is never shown, saved in exports or put in a URL | `chat_test.js`: the "your own key" checks | Cloud, 2026-12-06 |
| The pet windows have no shell, file or updater powers | `chat_test.js` reads `app/src-tauri/capabilities/pet.json` | Cloud, 2026-12-06 |
| Works at 340px wide, buttons at least 36px | `chat_test.js`: the 390px phone checks; the window's minimum width | Cloud, 2026-12-06 |
| Runs as a Windows app | Not yet. Needs the installer opened on Campton's PC. | Not checked |
| Keys live in the Windows keychain | Not yet (wave 1). Today the key is in the app's own storage on this device. | Not true yet |
