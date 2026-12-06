// Code Pet's desktop shell (docs/CODE-PET-PLAN.md wave 0). Kept small on purpose: it opens the chat window from
// app/ui and lets the page open the pet as its own small always-on-top window (see capabilities/pet.json).
// Later waves add the tray, the Windows keychain and starting the person's own AI programs (wave 1).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("Code Pet could not start");
}
