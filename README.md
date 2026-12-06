# Code Pet

**A desktop pet you chat with, that codes your apps, with a brain you already own.**

Code Pet is a small pixel character that sits on your desktop. Press it and a small, calm chat opens. It works with no
AI at all, and it can think with the AI you already have: ChatGPT, Claude, Gemini, or a model on your own computer.
Everything stays on your computer. It grew out of TribeCode's desk pet.

Status: **wave 0**. The chat, the pixel portraits and the desktop shell are here. Brains with no keys, the character
maker, coding and Studios come next (see `docs/CODE-PET-PLAN.md`).

![The chat](docs/screenshots/codepet-desktop-empty.png)

## Try it

- **In a browser:** open `app/ui/chat.html`. Add `?pet=1` for the pet alone.
- **As a desktop app (Windows):** install Rust and Node, then `npm install` and `npm run dev`.
- **The installer:** on GitHub, Actions > Windows installer > Run workflow. The `.exe` is attached to the run.

## Test

```
node app/test/chat_test.js
```

133 checks in headless Chromium (needs Playwright). Add `--shots docs/screenshots` to redraw the screenshots.

## Where things are

| Path | What |
|---|---|
| `app/ui/chat.*` | The chat window, and the pet alone with `?pet=1` |
| `app/ui/pixel/` | The pixel portrait maker and the built-in pets' portraits |
| `app/ui/assets/pets/` | Nova and Lumina |
| `app/src-tauri/` | The small Tauri 2 shell |
| `app/test/` | One test per feature |
| `app/kit/` | Editors copied from TribeCode (from wave 4) |
| `pets/` | The starter gallery as `.codepet` files (from wave 2) |
| `docs/` | The plan, the design rules, the claims, the map for agents |

## License

MIT. See `LICENSE` and `NOTICE`.
