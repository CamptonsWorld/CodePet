# Changelog

## Unreleased

### Wave 0: its own home (2026-12-06)

- The desk pet moved over from TribeCode and is now Code Pet: the chat (`app/ui/chat.*`, `?pet=1` for the pet alone),
  the pixel portrait maker (`app/ui/pixel/`), Nova and Lumina, and the test (`app/test/chat_test.js`, 133 checks).
- Saved data uses its own names (`codepet.v1`, `codepet.key`), and the pet's windows are `chat` and `pet`.
- A small Tauri 2 shell (`app/src-tauri/`) that opens the chat. The pet windows get no shell, file or updater powers.
- Cheap checks on every push (`ci.yml`); a Windows installer built on GitHub by hand or on a `v*` tag (`installer.yml`).
- The plan, the handoff, the philosophy, the design rules and the agent guide.
