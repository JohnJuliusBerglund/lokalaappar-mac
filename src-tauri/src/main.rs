// LokalaAppar för Mac – ett skal runt lokalaappar.se.
//
// Allt innehåll hämtas från servern hos Loopia, precis som i webbläsaren.
// Skalet ger:
//   - ett eget program med ikon i Dock och Program-mappen
//   - flera fönster: ⌘-klick, ⇧-klick eller mittenklick på en lapp öppnar
//     appen i ett nytt fönster, och ⌘N öppnar startsidan i ett nytt fönster
//   - adresser utanför lokalaappar.se öppnas i den vanliga webbläsaren
//   - fönstrens storlek och plats sparas till nästa gång

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::atomic::{AtomicUsize, Ordering};

use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};
use tauri_plugin_opener::OpenerExt;

const STARTSIDA: &str = "https://lokalaappar.se/";
const HUVUDDOMAN: &str = "lokalaappar.se";

static FONSTERNUMMER: AtomicUsize = AtomicUsize::new(0);

/// Skript som körs i varje sida. Det gör ⌘-klick, ⇧-klick och mittenklick på
/// länkar till lokalaappar.se till "öppna i nytt fönster", liksom länkar som
/// sidan själv vill öppna i ny flik (target="_blank"). Själva fönstret
/// skapas av skalet (on_new_window nedan), så sidorna behöver inte ändras.
const NYTT_FONSTER_SKRIPT: &str = r#"
(function () {
  if (window.__lokalaapparSkal) return;
  window.__lokalaapparSkal = true;
  function lank(e) {
    var el = e.target;
    while (el && el.tagName !== 'A') el = el.parentElement;
    return el && el.href ? el : null;
  }
  function egen(href) {
    try {
      var h = new URL(href, location.href).hostname;
      return h === 'lokalaappar.se' || h.endsWith('.lokalaappar.se');
    } catch (_) { return false; }
  }
  document.addEventListener('click', function (e) {
    if (e.defaultPrevented) return;
    var a = lank(e);
    if (!a || !egen(a.href)) return;
    var nytt = e.metaKey || e.shiftKey || (a.target && a.target !== '_self' && a.target !== '_top' && a.target !== '_parent');
    if (!nytt) return;
    e.preventDefault();
    e.stopPropagation();
    window.open(a.href, '_blank');
  }, true);
  document.addEventListener('auxclick', function (e) {
    if (e.button !== 1) return;
    var a = lank(e);
    if (!a || !egen(a.href)) return;
    e.preventDefault();
    window.open(a.href, '_blank');
  }, true);
})();
"#;

/// Sant om adressen hör till lokalaappar.se eller någon av dess underdomäner.
fn ar_egen(url: &Url) -> bool {
    if url.scheme() != "https" {
        return false;
    }
    match url.host_str() {
        Some(h) => h == HUVUDDOMAN || h.ends_with(".lokalaappar.se"),
        None => false,
    }
}

/// Skalets egna sidor (laddningssidan i dist/) räknas också som tillåtna.
fn ar_skalets_egen(url: &Url) -> bool {
    matches!(url.scheme(), "tauri" | "asset" | "about")
        || (url.scheme() == "http" && url.host_str() == Some("tauri.localhost"))
        || (url.scheme() == "https" && url.host_str() == Some("tauri.localhost"))
}

fn oppna_i_webblasaren(app: &AppHandle, url: &Url) {
    if matches!(url.scheme(), "http" | "https" | "mailto" | "tel") {
        let _ = app.opener().open_url(url.as_str(), None::<&str>);
    }
}

/// Skapar ett nytt fönster. `adress` = None betyder startsidan (via laddningssidan).
fn nytt_fonster(app: &AppHandle, adress: Option<Url>) -> tauri::Result<WebviewWindow> {
    let nr = FONSTERNUMMER.fetch_add(1, Ordering::SeqCst);
    let etikett = if nr == 0 { "huvud".to_string() } else { format!("fonster-{nr}") };

    let innehall = match adress {
        Some(u) => WebviewUrl::External(u),
        None => WebviewUrl::App("index.html".into()),
    };

    let app_nav = app.clone();
    let app_ny = app.clone();

    let mut byggare = WebviewWindowBuilder::new(app, &etikett, innehall)
        .title("LokalaAppar")
        .inner_size(1200.0, 820.0)
        .min_inner_size(420.0, 500.0)
        .initialization_script(NYTT_FONSTER_SKRIPT)
        .on_navigation(move |url| {
            if ar_egen(url) || ar_skalets_egen(url) {
                true
            } else {
                oppna_i_webblasaren(&app_nav, url);
                false
            }
        })
        .on_new_window(move |url, _egenskaper| {
            if ar_egen(&url) {
                let app2 = app_ny.clone();
                // Bygg fönstret utanför händelsen så att inget låser sig.
                std::thread::spawn(move || {
                    let _ = nytt_fonster(&app2, Some(url));
                });
            } else {
                oppna_i_webblasaren(&app_ny, &url);
            }
            NewWindowResponse::Deny
        })
        .on_document_title_changed(|fonster, titel| {
            let t = titel.trim();
            let _ = fonster.set_title(if t.is_empty() { "LokalaAppar" } else { t });
        });

    // Nya fönster läggs en bit nedanför och till höger om det aktiva.
    if nr > 0 {
        if let Some(aktivt) = aktivt_fonster(app) {
            if let (Ok(pos), Ok(skala)) = (aktivt.outer_position(), aktivt.scale_factor()) {
                let p = pos.to_logical::<f64>(skala);
                byggare = byggare.position(p.x + 28.0, p.y + 28.0);
            }
        }
    }

    let fonster = byggare.build()?;
    let _ = fonster.set_focus();
    Ok(fonster)
}

fn aktivt_fonster(app: &AppHandle) -> Option<WebviewWindow> {
    let alla = app.webview_windows();
    alla.values()
        .find(|w| w.is_focused().unwrap_or(false))
        .cloned()
        .or_else(|| alla.values().next().cloned())
}

fn bygg_meny(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let om = AboutMetadata {
        name: Some("LokalaAppar".into()),
        version: Some(app.package_info().version.to_string()),
        comments: Some("Lokalsamhällets anslagstavla och appar".into()),
        website: Some(STARTSIDA.into()),
        ..Default::default()
    };

    let programmeny = Submenu::with_items(
        app,
        "LokalaAppar",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("Om LokalaAppar"), Some(om))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("Göm LokalaAppar"))?,
            &PredefinedMenuItem::hide_others(app, Some("Göm övriga"))?,
            &PredefinedMenuItem::show_all(app, Some("Visa alla"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, Some("Avsluta LokalaAppar"))?,
        ],
    )?;

    let arkiv = Submenu::with_items(
        app,
        "Arkiv",
        true,
        &[
            &MenuItem::with_id(app, "nytt", "Nytt fönster", true, Some("CmdOrCtrl+N"))?,
            &MenuItem::with_id(
                app,
                "kopiera-fonster",
                "Öppna den här sidan i nytt fönster",
                true,
                Some("CmdOrCtrl+Shift+N"),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "webblasare",
                "Öppna i webbläsaren",
                true,
                Some("CmdOrCtrl+Shift+O"),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, Some("Stäng fönster"))?,
        ],
    )?;

    let redigera = Submenu::with_items(
        app,
        "Redigera",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("Ångra"))?,
            &PredefinedMenuItem::redo(app, Some("Gör om"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some("Klipp ut"))?,
            &PredefinedMenuItem::copy(app, Some("Kopiera"))?,
            &PredefinedMenuItem::paste(app, Some("Klistra in"))?,
            &PredefinedMenuItem::select_all(app, Some("Markera allt"))?,
        ],
    )?;

    let visa = Submenu::with_items(
        app,
        "Visa",
        true,
        &[
            &MenuItem::with_id(app, "startsida", "Startsidan", true, Some("CmdOrCtrl+Shift+H"))?,
            &MenuItem::with_id(app, "bakat", "Bakåt", true, Some("CmdOrCtrl+["))?,
            &MenuItem::with_id(app, "framat", "Framåt", true, Some("CmdOrCtrl+]"))?,
            &MenuItem::with_id(app, "ladda-om", "Ladda om", true, Some("CmdOrCtrl+R"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "storre", "Större text", true, Some("CmdOrCtrl+Plus"))?,
            &MenuItem::with_id(app, "mindre", "Mindre text", true, Some("CmdOrCtrl+-"))?,
            &MenuItem::with_id(app, "normal", "Normal storlek", true, Some("CmdOrCtrl+0"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::fullscreen(app, Some("Helskärm"))?,
        ],
    )?;

    let fonstermeny = Submenu::with_items(
        app,
        "Fönster",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Minimera"))?,
            &PredefinedMenuItem::maximize(app, Some("Zooma"))?,
        ],
    )?;

    Menu::with_items(app, &[&programmeny, &arkiv, &redigera, &visa, &fonstermeny])
}

fn menyval(app: &AppHandle, id: &str) {
    let fonster = aktivt_fonster(app);
    match id {
        "nytt" => {
            let _ = nytt_fonster(app, None);
        }
        "kopiera-fonster" => {
            let adress = fonster.as_ref().and_then(|w| w.url().ok()).filter(ar_egen);
            let _ = nytt_fonster(app, adress);
        }
        "webblasare" => {
            if let Some(u) = fonster.as_ref().and_then(|w| w.url().ok()) {
                if ar_egen(&u) {
                    oppna_i_webblasaren(app, &u);
                } else {
                    oppna_i_webblasaren(app, &Url::parse(STARTSIDA).unwrap());
                }
            }
        }
        _ => {
            let Some(w) = fonster else {
                // Inga fönster öppna: starta ett nytt.
                if id == "startsida" {
                    let _ = nytt_fonster(app, None);
                }
                return;
            };
            match id {
                "storre" | "mindre" | "normal" => {
                    let _ = w.set_zoom(zoom_niva(&w, id));
                }
                "startsida" => {
                    let _ = w.eval(&format!("location.href = {:?};", STARTSIDA));
                }
                "bakat" => {
                    let _ = w.eval("history.back();");
                }
                "framat" => {
                    let _ = w.eval("history.forward();");
                }
                "ladda-om" => {
                    let _ = w.eval("location.reload();");
                }
                _ => {}
            }
        }
    }
}

/// Zoom sparas per fönster i skalet.
fn zoom_niva(w: &WebviewWindow, id: &str) -> f64 {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static NIVAER: Mutex<Option<HashMap<String, f64>>> = Mutex::new(None);
    let mut las = NIVAER.lock().unwrap();
    let karta = las.get_or_insert_with(HashMap::new);
    let z = karta.entry(w.label().to_string()).or_insert(1.0);
    *z = match id {
        "storre" => (*z + 0.1).min(3.0),
        "mindre" => (*z - 0.1).max(0.5),
        _ => 1.0,
    };
    *z
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // Spara storlek och plats, inte t.ex. dolda fönster.
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION
                        | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                )
                .build(),
        )
        .setup(|app| {
            let meny = bygg_meny(app.handle())?;
            app.set_menu(meny)?;
            app.on_menu_event(|app, event| menyval(app, event.id().as_ref()));
            nytt_fonster(app.handle(), None)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("kunde inte starta LokalaAppar")
        .run(|app, event| {
            // Klick på Dock-ikonen när alla fönster är stängda öppnar ett nytt.
            // Som andra Mac-program fortsätter LokalaAppar att köra när sista
            // fönstret stängs. ⌘Q avslutar.
            match event {
                tauri::RunEvent::ExitRequested { code: None, api, .. } => {
                    #[cfg(target_os = "macos")]
                    api.prevent_exit();
                    #[cfg(not(target_os = "macos"))]
                    let _ = api;
                }
                #[cfg(target_os = "macos")]
                tauri::RunEvent::Reopen { has_visible_windows, .. } => {
                    if !has_visible_windows {
                        let _ = nytt_fonster(app, None);
                    }
                }
                _ => {}
            }
            let _ = app;
        });
}
