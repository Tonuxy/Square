#![cfg_attr(not(test), windows_subsystem = "windows")]
mod clipboard;
mod convert;
mod games;
mod guard;
mod hub;
mod playing;
mod search;
fn enabled() -> bool {
    true
}
mod store;
mod updates;
use anyhow::{anyhow, ensure, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use store::{State, Vault};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use winreg::{enums::*, RegKey};

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}
fn extension(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
fn file_name(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
#[derive(Serialize, Deserialize, Clone, Default)]
struct Item {
    id: String,
    name: String,
    kind: String,
    provider: String,
    key: String,
    product: String,
    target: String,
    #[serde(default)]
    dir: String,
    installed: bool,
    verified: bool,
    cover: bool,
    has_art: bool,
    favorite: bool,
    groups: Vec<String>,
    #[serde(default)]
    uses: u64,
    last: i64,
    added: i64,
}
impl Item {
    fn game(name: &str, provider: &str, id: &str, target: &str) -> Self {
        Self {
            id: uuid(),
            kind: "Game".into(),
            name: name.into(),
            provider: provider.into(),
            key: format!("{provider}:{id}"),
            target: target.into(),
            installed: true,
            added: now(),
            ..Default::default()
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
struct Group {
    id: String,
    name: String,
}
#[derive(Serialize, Deserialize, Clone)]
struct Settings {
    light: bool,
    accent: String,
    collapsed: bool,
    list: bool,
    record: bool,
    #[serde(default = "enabled")]
    convert: bool,
    #[serde(default = "enabled")]
    guard: bool,
    #[serde(default)]
    hidden_tabs: Vec<String>,
    tray: bool,
    start_page: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            light: false,
            accent: "#9bb9a8".into(),
            collapsed: false,
            list: false,
            record: false,
            convert: true,
            guard: true,
            hidden_tabs: vec![],
            tray: true,
            start_page: "Games".into(),
        }
    }
}
#[derive(Serialize, Deserialize, Clone, Default)]
struct Library {
    items: Vec<Item>,
    groups: Vec<Group>,
    settings: Settings,
    hidden: Vec<String>,
}
impl Library {
    fn item(&mut self, id: &str) -> Result<&mut Item> {
        self.items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| anyhow!("Item not found"))
    }
}
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ENTRY: &str = "SquareLauncher";
fn startup() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .and_then(|k| k.get_value::<String, _>(ENTRY))
        .is_ok_and(|s| Some(s) == run_value().ok())
}
fn run_value() -> Result<String> {
    Ok(format!(
        "\"{}\" --background",
        std::env::current_exe()?.display()
    ))
}
fn set_startup(on: bool) -> Result<()> {
    let reg = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?.0;
    if on {
        reg.set_value(ENTRY, &run_value()?)?
    } else if startup() {
        reg.delete_value(ENTRY)?
    }
    Ok(())
}
fn add(st: &State, paths: Vec<PathBuf>, mode: &str, group: &str) -> Result<Library> {
    ensure!(paths.len() <= 100, "Please add up to 100 items at a time.");
    let mut out = vec![];
    for p in paths {
        ensure!(p.is_absolute() && p.exists(), "File or folder not found");
        let ext = extension(&p);
        let game = matches!(mode, "game" | "shortcut");
        let kind = if game {
            ensure!(
                p.is_file() && matches!(ext.as_str(), "exe" | "lnk" | "url"),
                "Select a game executable or Windows shortcut"
            );
            "Game"
        } else if p.is_dir() {
            "Folder"
        } else {
            match ext.as_str() {
                "exe" => "App",
                "lnk" | "url" => "Shortcut",
                _ => "File",
            }
        };
        let target = p.to_string_lossy().to_string();
        let name = if kind == "File" || kind == "Folder" {
            p.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        } else {
            file_name(&p)
        };
        let mut i = Item {
            id: uuid(),
            name: if name.is_empty() {
                target.clone()
            } else {
                name
            },
            provider: if kind == "Game" {
                if ext == "exe" {
                    "Local".into()
                } else {
                    "Shortcut".into()
                }
            } else {
                "Windows".into()
            },
            target,
            kind: kind.into(),
            added: now(),
            installed: true,
            favorite: !game,
            ..Default::default()
        };
        if !group.is_empty() {
            i.groups.push(group.into())
        }
        let art = games::icon(&i.target);
        i.has_art = art.is_some();
        out.push((i, art))
    }
    let mut v = st.lock()?;
    let mut add = vec![];
    for (item, img) in out {
        if v.library
            .items
            .iter()
            .chain(add.iter())
            .any(|i| i.target.eq_ignore_ascii_case(&item.target) && i.kind == item.kind)
        {
            continue;
        }
        if let Some(img) = img {
            v.set_art(&item.id, &img)?
        }
        add.push(item)
    }
    ensure!(!add.is_empty(), "Already in your library");
    v.update(|l| {
        l.items.extend(add);
        Ok(())
    })
}
static SCANNING: AtomicBool = AtomicBool::new(false);
fn scan(st: &State, app: &tauri::AppHandle) -> Result<Library> {
    ensure!(
        !SCANNING.swap(true, Ordering::AcqRel),
        "Scan already running"
    );
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            SCANNING.store(false, Ordering::Release)
        }
    }
    let _guard = Reset;
    let old = st.lock()?.library.clone();
    let mut scan = games::Scan::run(&old);
    if !scan.failed.is_empty() {
        let _ = app.emit(
            "issue",
            "Windows package scan unavailable. Kept previous Xbox and Store entries.",
        );
    }
    let current = {
        let mut v = st.lock()?;
        for (id, img) in scan.art.drain(..) {
            v.set_art(&id, &img)?
        }
        v.update(|l| {
            games::merge(l, scan);
            Ok(())
        })?
    };
    app.emit("scanned", &current)?;
    for i in current
        .items
        .iter()
        .filter(|i| !i.installed && !i.product.is_empty())
    {
        let ok = games::verify(i);
        if ok != i.verified {
            let updated = st.lock()?.update(|l| {
                if let Ok(g) = l.item(&i.id) {
                    g.verified = ok
                }
                Ok(())
            })?;
            app.emit("scanned", updated)?;
        }
    }
    Ok(st.lock()?.library.clone())
}
static RESUME: Mutex<Option<String>> = Mutex::new(None);
fn command(app: tauri::AppHandle, op: &str, a: Value) -> Result<Value> {
    if op.starts_with("updates.") {
        return updates::action(&app, op, &a);
    }
    let st = app.state::<State>();
    let id = a["id"].as_str().unwrap_or_default();
    let val = a["value"].as_str().unwrap_or_default().trim();
    let group = a["group"].as_str().unwrap_or_default();
    let desktop = app
        .path()
        .desktop_dir()
        .unwrap_or_else(|_| games::env_path("USERPROFILE"));
    if op.starts_with("hub.") {
        return hub::action(&app, &op[4..], &a);
    }
    if let Some(op) = op.strip_prefix("guard.") {
        return guard::action(&app, op);
    }
    let result = match op {
        "party.session" => return st.lock()?.party_session(),
        "party.persist" => {
            st.lock()?
                .set_party_session(a.get("session").ok_or_else(|| anyhow!("Session missing"))?)?;
            return Ok(Value::Null);
        }
        "party.signup" | "party.recover" => {
            let link = if op == "party.signup" {
                "https://limestudio.cc/signup"
            } else {
                "https://limestudio.cc/signin#:~:text=Forgot%20password%3F"
            };
            games::shell(link, None)?;
            return Ok(Value::Null);
        }
        "pickConvert" | "convert" | "revealConversion" => {
            return convert::handle(&app, op, &a, &desktop)
        }
        "init" => {
            let v = st.lock()?;
            let mut initial = v.library.clone();
            for i in &mut initial.items {
                i.verified = false;
            }
            return Ok(
                json!({"lib":initial,"session":v.session,"startup":startup(),"version":app.package_info().version.to_string(),"resume":RESUME.lock().unwrap().clone()}),
            );
        }
        "scan" => scan(&st, &app)?,
        "art" => return Ok(json!(st.lock()?.art(id)?)),
        "startup" => {
            set_startup(a["value"] == true)?;
            return Ok(json!(startup()));
        }
        "settings" => {
            let settings: Settings = serde_json::from_value(a["value"].clone())?;
            ensure!(
                settings.accent.len() == 7
                    && settings.accent.starts_with('#')
                    && settings.accent[1..].chars().all(|c| c.is_ascii_hexdigit()),
                "Invalid color"
            );
            let enabled = settings.record;
            let guarded = settings.guard;
            let lib = st.lock()?.update(|l| {
                l.settings = settings;
                Ok(())
            })?;
            clipboard::ENABLED.store(enabled, Ordering::Release);
            guard::enable(guarded);
            lib
        }
        "clips" => {
            return Ok(json!(clipboard::list(
                &*st.lock()?,
                a["offset"].as_u64().unwrap_or(0) as usize
            )?))
        }
        "copy" => {
            clipboard::copy(&st, a["id"].as_i64().unwrap_or(0))?;
            return Ok(Value::Null);
        }
        "clear" | "deleteClip" => {
            let v = st.lock()?;
            if op == "clear" {
                v.db.execute("DELETE FROM clips", [])?;
            } else {
                v.db.execute(
                    "DELETE FROM clips WHERE id=?",
                    [a["id"].as_i64().unwrap_or(0)],
                )?;
            }
            return Ok(Value::Null);
        }
        "open" | "install" => {
            let item = st.lock()?.library.item(id)?.clone();
            games::open(&item, op == "install")?;
            st.lock()?.update(|l| {
                if op == "open" {
                    l.item(id)?.uses += 1;
                    l.item(id)?.last = now()
                }
                Ok(())
            })?
        }
        "add" => {
            let paths = if val == "shortcut" {
                convert::shortcut(&desktop).map(|p| vec![p])
            } else if a["paths"].is_array() {
                Some(serde_json::from_value(a["paths"].clone())?)
            } else {
                let dialog = rfd::FileDialog::new()
                    .set_directory(&desktop)
                    .set_title("Add to Square");
                match val {
                    "folder" => dialog.pick_folder().map(|p| vec![p]),
                    "game" => dialog.add_filter("Game executable", &["exe"]).pick_files(),
                    _ => dialog.pick_files(),
                }
            };
            if let Some(paths) = paths {
                add(&st, paths, val, group)?
            } else {
                return Ok(Value::Null);
            }
        }
        "cover" => {
            let Some(file) = rfd::FileDialog::new()
                .set_directory(&desktop)
                .add_filter("Cover image", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            else {
                return Ok(Value::Null);
            };
            let img = games::picture(&file)?;
            let mut v = st.lock()?;
            v.library.item(id)?;
            v.set_art(id, &img)?;
            v.update(|l| {
                let i = l.item(id)?;
                i.has_art = true;
                i.cover = true;
                Ok(())
            })?
        }
        "remove" => {
            let mut v = st.lock()?;
            let lib = v.update(|l| {
                let key = l.item(id)?.key.clone();
                if !key.is_empty() {
                    l.hidden.push(key)
                }
                l.items.retain(|i| i.id != id);
                Ok(())
            })?;
            v.db.execute("DELETE FROM art WHERE id=?1 OR id='hero:'||?1", [id])?;
            lib
        }
        _ => st.lock()?.update(|l| {
            if matches!(op, "rename" | "newGroup" | "renameGroup") {
                ensure!(
                    !val.is_empty() && val.chars().count() <= 96,
                    "Use a name between 1 and 96 characters"
                )
            }
            match op {
                "unhide" => l.hidden.clear(),
                "favorite" => {
                    let i = l.item(id)?;
                    i.favorite = !i.favorite
                }
                "rename" => l.item(id)?.name = val.into(),
                "newGroup" | "renameGroup" => {
                    ensure!(
                        !l.groups
                            .iter()
                            .any(|g| g.name.to_lowercase() == val.to_lowercase() && g.id != id),
                        "Collection already exists"
                    );
                    if op == "newGroup" {
                        l.groups.push(Group {
                            id: uuid(),
                            name: val.into(),
                        })
                    } else if let Some(g) = l.groups.iter_mut().find(|g| g.id == id) {
                        g.name = val.into()
                    }
                }
                "deleteGroup" => {
                    l.groups.retain(|g| g.id != id);
                    for i in &mut l.items {
                        i.groups.retain(|x| x != id)
                    }
                }
                "group" => {
                    ensure!(
                        l.groups.iter().any(|g| g.id == group),
                        "Collection not found"
                    );
                    let groups = &mut l.item(id)?.groups;
                    if groups.iter().any(|s| s == group) {
                        groups.retain(|s| s != group)
                    } else {
                        groups.push(group.into())
                    }
                }
                _ => return Err(anyhow!("Unknown action")),
            }
            Ok(())
        })?,
    };
    Ok(json!(result))
}
#[tauri::command]
async fn api(
    app: tauri::AppHandle,
    webview: tauri::Webview,
    op: String,
    args: Value,
) -> Result<Value, String> {
    if (op.starts_with("party.") || op.starts_with("updates.")) && webview.label() != "main" {
        return Err("Use the main Square window".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let result = command(app.clone(), &op, args);
        if result.is_ok()
            && matches!(
                op.as_str(),
                "open" | "favorite" | "hub.pin" | "hub.rename" | "hub.delete"
            )
        {
            let _ = app.emit("library-updated", ());
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
fn show(app: &tauri::AppHandle) {
    if let Some(w) = app.get_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
fn sleep_view(app: tauri::AppHandle) {
    use std::{thread, time::Duration};
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    thread::spawn(move || {
        let _guard = Reset(&BUSY);
        struct Reset(&'static AtomicBool);
        impl Drop for Reset {
            fn drop(&mut self) {
                self.0.store(false, Ordering::Release)
            }
        }
        let Some(w) = app.get_window("main") else {
            return;
        };
        let hidden = || w.is_minimized().unwrap_or(false) || !w.is_visible().unwrap_or(true);
        for _ in 0..24 {
            thread::sleep(Duration::from_millis(250));
            if !hidden() {
                return;
            }
        }
        while app.state::<convert::Jobs>().busy.load(Ordering::Acquire) {
            if !hidden() {
                return;
            }
            thread::sleep(Duration::from_secs(2));
        }
        if !hidden() {
            return;
        }
        if let Some(view) = app.get_webview("main") {
            if view.close().is_err() {
                return;
            }
        }
        let mut ticks = 0;
        while hidden() {
            thread::sleep(Duration::from_millis(150));
            ticks += 1;
            if ticks == 10 {
                hub::release_idle(&app)
            }
        }
        if app.get_webview("main").is_none() {
            let builder = tauri::webview::WebviewBuilder::new(
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .auto_resize();
            if let Ok(size) = w.inner_size() {
                if let Ok(v) = w.add_child(builder, tauri::PhysicalPosition::new(0, 0), size) {
                    let _ = v.set_focus();
                    hub::resume_index(&app);
                }
            }
        }
    });
}
fn main() {
    if guard::hosted() {
        return;
    }
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let v = Vault::open(rusqlite::Connection::open(dir.join("square.db"))?)?;
            let w = app.get_webview_window("main").unwrap();
            let h = w.hwnd()?.0 as isize;
            clipboard::ENABLED.store(v.library.settings.record, Ordering::Release);
            guard::enable(v.library.settings.guard);
            app.manage(convert::Jobs::default());
            app.manage(State(Mutex::new(v), h));
            clipboard::listen(app.handle().clone(), h)?;
            hub::init(app.handle());
            guard::start(app.handle());
            let open = MenuItem::with_id(app, "open", "Open Square", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Square", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Square")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        show(tray.app_handle())
                    }
                })
                .build(app)?;
            if !std::env::args().any(|s| s == "--background") {
                show(app.handle())
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if w.label().starts_with("widget-")
                && matches!(
                    e,
                    tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed
                )
            {
                if let Ok(h) = w.hwnd() {
                    unsafe { hub::make_space(h.0 as isize, true) }
                }
            }
            if w.label() != "main" {
                return;
            }
            if matches!(
                e,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Focused(_)
            ) {
                let _ = w.emit("window-state", ());
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.state::<State>()
                    .lock()
                    .is_ok_and(|v| v.library.settings.tray)
                {
                    api.prevent_close();
                    let _ = w.emit("party-tray", ());
                    let _ = w.hide();
                    let _ = w.emit("window-state", ());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![api])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        rfd::MessageDialog::new()
            .set_title("Square couldn't start")
            .set_description(e.to_string())
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}

#[cfg(test)]
mod checks;
