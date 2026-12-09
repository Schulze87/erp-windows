#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
fn enable_password_autosave(window: &tauri::WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;
    use windows_core::Interface;

    let _ = window.with_webview(|webview| unsafe {
        let controller = webview.controller();
        let Ok(core) = controller.CoreWebView2() else { return };
        let Ok(settings) = core.Settings() else { return };
        if let Ok(settings4) = settings.cast::<ICoreWebView2Settings4>() {
            let _ = settings4.SetIsPasswordAutosaveEnabled(true);
        }
    });
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(windows)]
            {
                use tauri::Manager;
                use tauri::WebviewWindowBuilder;

                // Wichtig: data_directory explizit auf ein dauerhaft beschreibbares Verzeichnis setzen
                let data_dir = app.path().app_local_data_dir()?.join("webview");

                let main_config = &app.config().app.windows[0];
                let builder = WebviewWindowBuilder::from_config(app, main_config)?
                    .data_directory(data_dir);

                let window = builder.build()?;
                enable_password_autosave(&window);
            }
            #[cfg(not(windows))]
            {
                use tauri::Manager;
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window;
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
