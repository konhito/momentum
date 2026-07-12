#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{menu::{MenuBuilder, MenuItemBuilder}, tray::TrayIconBuilder, Manager};

fn main() {
  tauri::Builder::default()
    .plugin(tauri_plugin_autostart::init(Default::default(), None))
    .setup(|app| {
      let open = MenuItemBuilder::with_id("open", "Open Momentum").build(app)?;
      let quit = MenuItemBuilder::with_id("quit", "Quit Momentum").build(app)?;
      let menu = MenuBuilder::new(app).items(&[&open, &quit]).build()?;
      let window = app.get_webview_window("main").unwrap();
      let tray_window = window.clone();
      TrayIconBuilder::with_id("momentum-tray")
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(move |app, event| match event.id.as_ref() {
          "open" => { if let Some(window) = app.get_webview_window("main") { let _ = window.show(); let _ = window.set_focus(); } }
          "quit" => app.exit(0),
          _ => {}
        })
        .on_tray_icon_event(move |_tray, event| { if let tauri::tray::TrayIconEvent::Click { .. } = event { let _ = tray_window.show(); let _ = tray_window.set_focus(); } })
        .build(app)?;
      Ok(())
    })
    .on_window_event(|window, event| { if let tauri::WindowEvent::CloseRequested { api, .. } = event { api.prevent_close(); let _ = window.hide(); } })
    .run(tauri::generate_context!())
    .expect("Momentum desktop failed to start");
}
