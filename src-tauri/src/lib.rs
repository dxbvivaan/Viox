mod bookmarks;
mod privacy;

use bookmarks::{load_bookmarks, save_bookmarks, Bookmark};
use serde::Serialize;
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::webview::PageLoadEvent;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalSize, State, Url,
    WebviewBuilder, WebviewUrl, Window, WindowBuilder, WindowEvent,
};

const CHROME_HEIGHT: f64 = 82.0;
const DEFAULT_HOME_URL: &str = "https://www.google.com";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TabInfo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub reader_mode: bool,
    pub ephemeral: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserSnapshot {
    pub tabs: Vec<TabInfo>,
    pub active_tab_id: Option<String>,
    pub ephemeral_default: bool,
    pub bookmarks: Vec<Bookmark>,
}

pub struct BrowserState {
    pub tabs: Vec<TabInfo>,
    pub active_tab_id: Option<String>,
    pub next_tab_num: u64,
    pub ephemeral_default: bool,
    pub palette_open: bool,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab_id: None,
            next_tab_num: 1,
            ephemeral_default: true,
            palette_open: false,
        }
    }
}

pub struct AppState(pub Mutex<BrowserState>);

fn normalize_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Url::parse(DEFAULT_HOME_URL).map_err(|e| e.to_string());
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Url::parse(trimmed).map_err(|e| format!("Invalid URL: {e}"));
    }
    if !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost")) {
        let scheme = if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
            "http://"
        } else {
            "https://"
        };
        if let Ok(u) = Url::parse(&format!("{scheme}{trimmed}")) {
            return Ok(u);
        }
    }
    Url::parse_with_params("https://www.google.com/search", &[("q", trimmed)])
        .map_err(|e| format!("Search URL error: {e}"))
}

fn title_from_url(url: &Url) -> String {
    url.host_str()
        .map(|h| h.strip_prefix("www.").unwrap_or(h).to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "New Tab".to_string())
}

fn window_logical_size(window: &Window) -> LogicalSize<f64> {
    let scale = window.scale_factor().unwrap_or(1.0);
    let phys = window.inner_size().unwrap_or(PhysicalSize::new(1280, 820));
    phys.to_logical::<f64>(scale)
}

fn emit_snapshot(app: &AppHandle) {
    let state = app.state::<AppState>();
    let guard = state.0.lock().expect("browser state lock");
    let snapshot = BrowserSnapshot {
        tabs: guard.tabs.clone(),
        active_tab_id: guard.active_tab_id.clone(),
        ephemeral_default: guard.ephemeral_default,
        bookmarks: load_bookmarks(app),
    };
    drop(guard);
    let _ = app.emit_to("chrome", "browser-state", snapshot);
}

fn sync_layout(app: &AppHandle, window: &Window) {
    let size = window_logical_size(window);
    let (palette_open, active_id) = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().expect("browser state lock");
        (guard.palette_open, guard.active_tab_id.clone())
    };

    if let Some(chrome) = app.get_webview("chrome") {
        if palette_open {
            let _ = chrome.set_position(LogicalPosition::new(0.0, 0.0));
            let _ = chrome.set_size(LogicalSize::new(size.width, size.height));
        } else {
            let _ = chrome.set_position(LogicalPosition::new(0.0, 0.0));
            let _ = chrome.set_size(LogicalSize::new(size.width, CHROME_HEIGHT.min(size.height)));
        }
    }

    if let Some(tab_id) = active_id {
        if let Some(tab_wv) = app.get_webview(&tab_id) {
            if palette_open {
                let _ = tab_wv.hide();
            } else {
                let content_h = (size.height - CHROME_HEIGHT).max(1.0);
                let _ = tab_wv.set_position(LogicalPosition::new(0.0, CHROME_HEIGHT));
                let _ = tab_wv.set_size(LogicalSize::new(size.width, content_h));
                let _ = tab_wv.show();
            }
        }
    }
}

fn create_tab_internal(
    app: &AppHandle,
    window: &Window,
    raw_url: Option<String>,
) -> Result<String, String> {
    let url = normalize_url(raw_url.as_deref().unwrap_or(DEFAULT_HOME_URL))?;
    let initial_title = title_from_url(&url);

    let (tab_id, prev_active, ephemeral, palette_open) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().map_err(|_| "State lock failed".to_string())?;
        let id = format!("tab-{}", guard.next_tab_num);
        guard.next_tab_num += 1;
        let prev = guard.active_tab_id.clone();
        let eph = guard.ephemeral_default;
        guard.tabs.push(TabInfo {
            id: id.clone(),
            title: initial_title,
            url: url.to_string(),
            reader_mode: false,
            ephemeral: eph,
        });
        guard.active_tab_id = Some(id.clone());
        guard.palette_open = false;
        (id, prev, eph, false)
    };

    if let Some(prev_id) = prev_active {
        if let Some(prev_wv) = app.get_webview(&prev_id) {
            let _ = prev_wv.hide();
        }
    }

    let size = window_logical_size(window);
    let content_h = (size.height - CHROME_HEIGHT).max(1.0);
    let tab_id_for_hook = tab_id.clone();
    let app_for_hook = app.clone();

    let builder = WebviewBuilder::new(&tab_id, WebviewUrl::External(url))
        .initialization_script(privacy::PRIVACY_INIT_SCRIPT)
        .incognito(ephemeral)
        .on_page_load(move |_wv, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let loaded_url = payload.url().clone();
                let new_title = title_from_url(&loaded_url);
                let state = app_for_hook.state::<AppState>();
                if let Ok(mut guard) = state.0.lock() {
                    if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == tab_id_for_hook) {
                        tab.url = loaded_url.to_string();
                        tab.title = new_title;
                        tab.reader_mode = false;
                    }
                }
                emit_snapshot(&app_for_hook);
            }
        });

    let _wv = window
        .add_child(
            builder,
            LogicalPosition::new(0.0, CHROME_HEIGHT),
            LogicalSize::new(size.width, content_h),
        )
        .map_err(|e| format!("Failed to create tab webview: {e}"))?;

    if !palette_open {
        sync_layout(app, window);
    }
    emit_snapshot(app);
    Ok(tab_id)
}

fn switch_tab_internal(app: &AppHandle, window: &Window, tab_id: &str) -> Result<(), String> {
    let prev_active = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().map_err(|_| "State lock failed".to_string())?;
        if !guard.tabs.iter().any(|t| t.id == tab_id) {
            return Err("Tab not found".to_string());
        }
        let prev = guard.active_tab_id.clone();
        guard.active_tab_id = Some(tab_id.to_string());
        guard.palette_open = false;
        prev
    };

    if let Some(prev_id) = prev_active {
        if prev_id != tab_id {
            if let Some(prev_wv) = app.get_webview(&prev_id) {
                let _ = prev_wv.hide();
            }
        }
    }

    sync_layout(app, window);
    if let Some(wv) = app.get_webview(tab_id) {
        let _ = wv.set_focus();
    }
    emit_snapshot(app);
    Ok(())
}

fn close_tab_internal(app: &AppHandle, window: &Window, tab_id: &str) -> Result<(), String> {
    let (next_active, need_new_tab) = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().map_err(|_| "State lock failed".to_string())?;
        let Some(idx) = guard.tabs.iter().position(|t| t.id == tab_id) else {
            return Ok(());
        };
        guard.tabs.remove(idx);
        let was_active = guard.active_tab_id.as_deref() == Some(tab_id);
        if guard.tabs.is_empty() {
            guard.active_tab_id = None;
            (None, true)
        } else if was_active {
            let new_idx = idx.min(guard.tabs.len() - 1);
            let new_id = guard.tabs[new_idx].id.clone();
            guard.active_tab_id = Some(new_id.clone());
            (Some(new_id), false)
        } else {
            (guard.active_tab_id.clone(), false)
        }
    };

    if let Some(wv) = app.get_webview(tab_id) {
        let _ = wv.close();
    }

    if need_new_tab {
        create_tab_internal(app, window, None)?;
        return Ok(());
    }

    if next_active.is_some() {
        sync_layout(app, window);
    }
    emit_snapshot(app);
    Ok(())
}

#[tauri::command]
fn init_browser(app: AppHandle, window: Window) -> Result<BrowserSnapshot, String> {
    let is_empty = {
        let state = app.state::<AppState>();
        let guard = state.0.lock().map_err(|_| "State lock failed".to_string())?;
        guard.tabs.is_empty()
    };
    if is_empty {
        create_tab_internal(&app, &window, None)?;
    }
    let state = app.state::<AppState>();
    let guard = state.0.lock().map_err(|_| "State lock failed".to_string())?;
    Ok(BrowserSnapshot {
        tabs: guard.tabs.clone(),
        active_tab_id: guard.active_tab_id.clone(),
        ephemeral_default: guard.ephemeral_default,
        bookmarks: load_bookmarks(&app),
    })
}

#[tauri::command]
fn create_tab(app: AppHandle, window: Window, url: Option<String>) -> Result<String, String> {
    create_tab_internal(&app, &window, url)
}

#[tauri::command]
fn switch_tab(app: AppHandle, window: Window, tab_id: String) -> Result<(), String> {
    switch_tab_internal(&app, &window, &tab_id)
}

#[tauri::command]
fn close_tab(app: AppHandle, window: Window, tab_id: String) -> Result<(), String> {
    close_tab_internal(&app, &window, &tab_id)
}

#[tauri::command]
fn navigate(app: AppHandle, window: Window, input: String) -> Result<(), String> {
    let url = normalize_url(&input)?;
    let active_id = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().map_err(|_| "State lock failed".to_string())?;
        guard.palette_open = false;
        let id = guard.active_tab_id.clone();
        if let Some(ref active) = id {
            if let Some(tab) = guard.tabs.iter_mut().find(|t| &t.id == active) {
                tab.url = url.to_string();
                tab.title = title_from_url(&url);
                tab.reader_mode = false;
            }
        }
        id
    };

    if let Some(id) = active_id {
        if let Some(wv) = app.get_webview(&id) {
            wv.navigate(url)
                .map_err(|e| format!("Navigation failed: {e}"))?;
            let _ = wv.set_focus();
        }
    }
    sync_layout(&app, &window);
    emit_snapshot(&app);
    Ok(())
}

#[tauri::command]
fn go_back(app: AppHandle, state: State<AppState>) {
    let active_id = state.0.lock().ok().and_then(|g| g.active_tab_id.clone());
    if let Some(id) = active_id {
        if let Some(wv) = app.get_webview(&id) {
            let _ = wv.eval("window.history.back()");
        }
    }
}

#[tauri::command]
fn go_forward(app: AppHandle, state: State<AppState>) {
    let active_id = state.0.lock().ok().and_then(|g| g.active_tab_id.clone());
    if let Some(id) = active_id {
        if let Some(wv) = app.get_webview(&id) {
            let _ = wv.eval("window.history.forward()");
        }
    }
}

#[tauri::command]
fn reload_tab(app: AppHandle, state: State<AppState>) {
    let active_id = state.0.lock().ok().and_then(|g| g.active_tab_id.clone());
    if let Some(id) = active_id {
        if let Some(wv) = app.get_webview(&id) {
            let _ = wv.eval("window.location.reload()");
        }
    }
}

#[tauri::command]
fn toggle_reader_mode(app: AppHandle) {
    let active_id = {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().expect("browser state lock");
        let id = guard.active_tab_id.clone();
        if let Some(ref active) = id {
            if let Some(tab) = guard.tabs.iter_mut().find(|t| &t.id == active) {
                tab.reader_mode = !tab.reader_mode;
            }
        }
        id
    };

    if let Some(id) = active_id {
        if let Some(wv) = app.get_webview(&id) {
            let _ = wv.eval(privacy::READER_MODE_SCRIPT);
        }
    }
    emit_snapshot(&app);
}

#[tauri::command]
fn toggle_ephemeral_mode(app: AppHandle) {
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().expect("browser state lock");
        guard.ephemeral_default = !guard.ephemeral_default;
    }
    emit_snapshot(&app);
}

#[tauri::command]
fn set_palette_open(app: AppHandle, window: Window, open: bool) {
    {
        let state = app.state::<AppState>();
        let mut guard = state.0.lock().expect("browser state lock");
        guard.palette_open = open;
    }
    sync_layout(&app, &window);
    if open {
        if let Some(chrome) = app.get_webview("chrome") {
            let _ = chrome.set_focus();
        }
    }
}

#[tauri::command]
fn toggle_bookmark(app: AppHandle, url: String, title: String) -> Result<Vec<Bookmark>, String> {
    let mut list = load_bookmarks(&app);
    if let Some(pos) = list.iter().position(|b| b.url == url) {
        list.remove(pos);
    } else {
        list.push(Bookmark { url, title });
    }
    save_bookmarks(&app, &list)?;
    emit_snapshot(&app);
    Ok(list)
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let new_tab = MenuItem::with_id(app, "new-tab", "New Tab", true, Some("CmdOrCtrl+T"))?;
    let close_tab = MenuItem::with_id(app, "close-tab", "Close Tab", true, Some("CmdOrCtrl+W"))?;
    let focus_url =
        MenuItem::with_id(app, "focus-url", "Focus Address Bar", true, Some("CmdOrCtrl+L"))?;
    let cmd_palette = MenuItem::with_id(
        app,
        "command-palette",
        "Command Palette",
        true,
        Some("CmdOrCtrl+K"),
    )?;
    let reload = MenuItem::with_id(app, "reload-tab", "Reload Page", true, Some("CmdOrCtrl+R"))?;
    let reader = MenuItem::with_id(
        app,
        "toggle-reader",
        "Toggle Reader Mode",
        true,
        Some("CmdOrCtrl+Shift+R"),
    )?;

    let file_menu = Submenu::with_items(
        app,
        "File",
        true,
        &[&new_tab, &close_tab, &focus_url, &cmd_palette],
    )?;

    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;

    let view_menu = Submenu::with_items(app, "View", true, &[&reload, &reader])?;

    #[cfg(target_os = "macos")]
    {
        let app_menu = Submenu::with_items(
            app,
            "Project Blaze",
            true,
            &[
                &PredefinedMenuItem::about(app, None, None)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::hide(app, None)?,
                &PredefinedMenuItem::quit(app, None)?,
            ],
        )?;
        Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu, &view_menu])
    }
    #[cfg(not(target_os = "macos"))]
    {
        Menu::with_items(app, &[&file_menu, &edit_menu, &view_menu])
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState(Mutex::new(BrowserState::default())))
        .invoke_handler(tauri::generate_handler![
            init_browser,
            create_tab,
            switch_tab,
            close_tab,
            navigate,
            go_back,
            go_forward,
            reload_tab,
            toggle_reader_mode,
            toggle_ephemeral_mode,
            set_palette_open,
            toggle_bookmark,
        ])
        .setup(|app| {
            let menu = build_menu(app.handle())?;
            app.set_menu(menu)?;

            let window = WindowBuilder::new(app, "main")
                .title("Project Blaze")
                .inner_size(1280.0, 820.0)
                .min_inner_size(640.0, 420.0)
                .build()?;

            let _chrome = window.add_child(
                WebviewBuilder::new("chrome", WebviewUrl::App("index.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(1280.0, CHROME_HEIGHT),
            )?;

            let app_handle = app.handle().clone();
            let win_clone = window.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::Resized(_) = event {
                    sync_layout(&app_handle, &win_clone);
                }
            });

            app.on_menu_event(|app, event| {
                let Some(window) = app.get_window("main") else {
                    return;
                };
                match event.id().as_ref() {
                    "new-tab" => {
                        let _ = create_tab_internal(app, &window, None);
                        if let Some(chrome) = app.get_webview("chrome") {
                            let _ = chrome.set_focus();
                        }
                        let _ = app.emit_to("chrome", "shortcut-action", "focus-url");
                    }
                    "close-tab" => {
                        let active = app
                            .state::<AppState>()
                            .0
                            .lock()
                            .ok()
                            .and_then(|g| g.active_tab_id.clone());
                        if let Some(id) = active {
                            let _ = close_tab_internal(app, &window, &id);
                        }
                    }
                    "focus-url" => {
                        if let Ok(mut guard) = app.state::<AppState>().0.lock() {
                            guard.palette_open = false;
                        }
                        sync_layout(app, &window);
                        if let Some(chrome) = app.get_webview("chrome") {
                            let _ = chrome.set_focus();
                        }
                        let _ = app.emit_to("chrome", "shortcut-action", "focus-url");
                    }
                    "command-palette" => {
                        let open = {
                            let state = app.state::<AppState>();
                            let mut guard = state.0.lock().expect("browser state lock");
                            guard.palette_open = !guard.palette_open;
                            guard.palette_open
                        };
                        sync_layout(app, &window);
                        if open {
                            if let Some(chrome) = app.get_webview("chrome") {
                                let _ = chrome.set_focus();
                            }
                        }
                        let _ = app.emit_to("chrome", "shortcut-action", "toggle-palette");
                    }
                    "reload-tab" => {
                        let active = app
                            .state::<AppState>()
                            .0
                            .lock()
                            .ok()
                            .and_then(|g| g.active_tab_id.clone());
                        if let Some(id) = active {
                            if let Some(wv) = app.get_webview(&id) {
                                let _ = wv.eval("window.location.reload()");
                            }
                        }
                    }
                    "toggle-reader" => {
                        toggle_reader_mode(app.clone());
                    }
                    _ => {}
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Project Blaze");
}
