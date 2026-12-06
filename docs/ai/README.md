# Code Pet for AI agents

What Code Pet can do today and where it lives. Keep this short and true; update it with every wave.

- **Chat:** `app/ui/chat.js`, public `window.CodePet = { themeFrom, themeVars, petColours, command, state, open, send }`.
- **Commands** (typed in the chat, `/` lists them): help, name, folder, design, export and more. See `command()` in
  `chat.js`.
- **Look by talking:** "make it moss green", "go light", "make the text bigger". Rules in `themeFrom()`.
- **Portraits:** `app/ui/pixel/pixelportrait.js`, public `window.TribePortrait` (kept under TribeCode's name so the file
  stays the same in both products until the pet spec arrives in wave 2).
- **Brains:** none, on this computer (Ollama), copy and paste, your own key. Headless ChatGPT, Claude and Gemini come
  in wave 1.
