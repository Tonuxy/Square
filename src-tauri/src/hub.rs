use super::*;
use search::{entry, walk, Entry};
use std::{
    collections::HashMap, ffi::c_void, os::windows::process::CommandExt, process::Command,
    sync::OnceLock, time::Duration,
};
use tauri::{WebviewUrl, WebviewWindowBuilder};
extern "C" {
    fn hotkeys(hwnd: isize, mods: u32, key: u32, cb: extern "C" fn()) -> bool;
    fn dock_bar(h: isize) -> bool;
    fn trim_idle();
    fn metrics(
        total: *mut f64,
        cb: extern "C" fn(*mut c_void, u32, *const u16, f64, f64, f64, f64, u64, u32, bool),
        data: *mut c_void,
    );
    fn audio_control(action: i32, val: i32) -> i32;
    fn drives(ctx: *mut c_void, cb: extern "C" fn(*mut c_void, i32, f64, f64));
    fn modes(ctx: *mut c_void, cb: extern "C" fn(*mut c_void, u32, u32, u32, bool));
    fn change_mode(x: u32, y: u32, hz: u32) -> bool;
    fn set_background(path: *const u16) -> bool;
    fn primary_hdr(desired: i32) -> i32;
    fn inspect_app(pid: u32, born: u64, path: *mut u16, close: bool) -> bool;
    pub fn make_space(hwnd: isize, remove: bool);
    fn trash_file(p: *const u16) -> bool;
    fn empty_trash() -> bool;
    fn restore(hwnd: isize, kind: i32, src: *const u8, n: usize) -> bool;
}
extern "C" fn drive(ctx: *mut c_void, i: i32, free: f64, size: f64) {
    unsafe {
        (*ctx.cast::<Vec<Value>>())
            .push(json!({"drive":format!("{}:",(65+i) as u8 as char),"free":free,"size":size}))
    }
}
extern "C" fn mode(ctx: *mut c_void, x: u32, y: u32, hz: u32, current: bool) {
    unsafe {
        let rows = &mut *ctx.cast::<Vec<Value>>();
        let m = json!({"x":x,"y":y,"hz":hz,"current":current});
        if !rows.contains(&m) {
            rows.push(m)
        }
    }
}
extern "C" fn process(
    ctx: *mut c_void,
    pid: u32,
    p: *const u16,
    ram: f64,
    cpu: f64,
    gpu: f64,
    disk: f64,
    born: u64,
    count: u32,
    allow: bool,
) {
    unsafe {
        let mut len = 0;
        while len < 260 && *p.add(len) != 0 {
            len += 1
        }
        let name = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        (*ctx.cast::<Vec<Value>>()).push(json!({"pid":pid,"name":if pid==std::process::id(){"Square"}else{name.trim_end_matches(".exe")},"ram":ram,"cpu":cpu,"gpu":gpu,"disk":disk,"born":born.to_string(),"count":count,"allow":allow}));
    }
}
#[derive(Default)]
struct Index {
    files: Mutex<Vec<Entry>>,
    updating: AtomicBool,
    ready: AtomicBool,
}
fn ps(script: &str) -> Result<String> {
    let output = Command::new(
        games::env_path("SystemRoot").join("System32/WindowsPowerShell/v1.0/powershell.exe"),
    )
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
    .creation_flags(0x08000000)
    .output()?;
    ensure!(
        output.status.success(),
        "Windows could not apply this action"
    );
    Ok(String::from_utf8_lossy(&output.stdout).into())
}
fn refresh(app: &tauri::AppHandle) {
    if app.state::<Index>().updating.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let idx = app.state::<Index>();
        let mut all = vec![];
        for env in ["APPDATA", "ProgramData"] {
            walk(
                &games::env_path(env).join("Microsoft/Windows/Start Menu/Programs"),
                0,
                4000,
                true,
                &mut all,
            )
        }
        if let Ok(data)=ps("[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); Get-StartApps | ConvertTo-Json -Compress"){
 if let Ok(entries)=serde_json::from_str::<Vec<Value>>(&data){for item in entries{
 if let(Some(name),Some(id))=(item["Name"].as_str(),item["AppID"].as_str()){
 if id.contains('!')&&id.bytes().all(|b|b.is_ascii_alphanumeric()||b"._-!".contains(&b)){
 all.push(entry(format!(r"shell:AppsFolder\{id}"),name.into(),"App"))
 }
 }}}
 }
        let p = app.path();
        for dir in [
            p.desktop_dir(),
            p.download_dir(),
            p.document_dir(),
            p.picture_dir(),
            p.video_dir(),
            p.audio_dir(),
        ]
        .into_iter()
        .flatten()
        {
            let max = all.len() + 9000;
            walk(&dir, 0, max, false, &mut all)
        }
        *idx.files.lock().unwrap() = all;
        idx.ready.store(true, Ordering::Release);
        idx.updating.store(false, Ordering::Release);
        let _ = app.emit("index-ready", ());
    });
}
static APP: OnceLock<tauri::AppHandle> = OnceLock::new();
static HOTKEY: AtomicBool = AtomicBool::new(true);
extern "C" fn trigger() {
    if let Some(app) = APP.get() {
        let app = app.clone();
        std::thread::spawn(move || {
            resume_index(&app);
            let _ = panel(&app, false);
        });
    }
}
fn panel(app: &tauri::AppHandle, dock: bool) -> Result<()> {
    let label = if dock { "widgets" } else { "command" };
    if let Some(w) = app.get_webview_window(label) {
        if !dock && w.is_visible()? {
            w.destroy()?
        } else {
            w.show()?;
            w.set_focus()?;
            let _ = w.emit("activate", ());
        }
        return Ok(());
    }
    let win = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title(if dock {
            "Square Widgets"
        } else {
            "Square Command"
        })
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .inner_size(
            if dock { 300. } else { 660. },
            if dock { 700. } else { 475. },
        )
        .center()
        .visible(false)
        .build()?;
    if dock {
        let bar = win.clone();
        win.run_on_main_thread(move || {
            if let Ok(h) = bar.hwnd() {
                unsafe {
                    dock_bar(h.0 as isize);
                }
            }
        })?;
    }
    win.show()?;
    win.set_focus()?;
    Ok(())
}
pub fn resume_index(app: &tauri::AppHandle) {
    if !app.state::<Index>().ready.load(Ordering::Acquire) {
        refresh(app)
    }
}
pub fn release_idle(app: &tauri::AppHandle) {
    if app.get_webview("command").is_none() {
        let idx = app.state::<Index>();
        *idx.files.lock().unwrap() = Vec::new();
        idx.ready.store(false, Ordering::Release);
        unsafe { trim_idle() };
    }
}
pub fn init(app: &tauri::AppHandle) {
    app.manage(Index::default());
    let _ = APP.set(app.clone());
    refresh(app);
    let st = app.state::<State>();
    let shortcut = st
        .lock()
        .ok()
        .and_then(|v| v.get_doc("shortcut").ok())
        .unwrap_or_default();
    let (mods, key) = binding(&shortcut).unwrap_or((1, 32));
    HOTKEY.store(
        unsafe { hotkeys(st.1, mods, key, trigger) },
        Ordering::Release,
    );
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(120));
        if app.get_webview("main").is_none() {
            continue;
        }
        refresh(&app);
        let _ = scan(&app.state::<State>(), &app);
    });
}
fn binding(a: &Value) -> Option<(u32, u32)> {
    let mods = u32::try_from(a["mods"].as_u64()?).ok()?;
    let key = u32::try_from(a["key"].as_u64()?).ok()?;
    (mods <= 7 && mods & 3 != 0 && matches!(key,32|48..=57|65..=90|112..=122))
        .then_some((mods, key))
}
fn shortcut(app: &tauri::AppHandle, a: &Value, change: bool) -> Result<Value> {
    let input = a.clone();
    let handle = app.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let result = (|| -> Result<Value> {
            let st = handle.state::<State>();
            let vault = st.lock()?;
            let old = binding(&vault.get_doc("shortcut")?).unwrap_or((1, 32));
            let (mods, key) = if change {
                binding(&input).ok_or_else(|| {
                    anyhow!("Use Ctrl or Alt with a letter, digit, Space or F1–F11.")
                })?
            } else {
                old
            };
            if change {
                ensure!(
                    unsafe { hotkeys(st.1, mods, key, trigger) },
                    "Shortcut unavailable. Try another combination."
                );
                if let Err(e) = vault.put_doc("shortcut", &json!({"mods":mods,"key":key})) {
                    HOTKEY.store(
                        unsafe { hotkeys(st.1, old.0, old.1, trigger) },
                        Ordering::Release,
                    );
                    return Err(e);
                }
                HOTKEY.store(true, Ordering::Release);
            }
            Ok(json!({"mods":mods,"key":key,"active":HOTKEY.load(Ordering::Acquire)}))
        })();
        let _ = tx.send(result);
    })?;
    rx.recv()?
}
static TIMER: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
fn timer(app: &tauri::AppHandle, at: i64) {
    TIMER.store(at, Ordering::Release);
    if at == 0 {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        while TIMER.load(Ordering::Acquire) == at && now() < at {
            std::thread::sleep(Duration::from_millis(250))
        }
        if TIMER
            .compare_exchange(at, 0, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
        {
            extern "system" {
                fn MessageBeep(t: u32) -> i32;
            }
            unsafe {
                MessageBeep(0x40);
            }
            let _ = app.emit("timer-finished", ());
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
            }
        }
    });
}
fn command(app: &tauri::AppHandle, a: &Value) -> Result<Value> {
    let kind = a["kind"].as_str().unwrap_or("");
    let v = a["value"].as_i64().unwrap_or(0);
    ensure!((0..=100).contains(&v), "Choose 0–100");
    let target = match kind {
        "volume" | "mute" | "unmute" => {
            ensure!(
                unsafe {
                    audio_control(
                        if kind == "volume" { 1 } else { 2 },
                        if kind == "volume" {
                            v as i32
                        } else {
                            (kind == "mute") as i32
                        },
                    )
                } >= 0,
                "No default audio device"
            );
            return Ok(Value::Null);
        }
        "brightness" => {
            let result = ps(&format!(
                r#"$ErrorActionPreference='Stop';$m=Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods | Where-Object Active;if(!$m){{exit 1}};foreach($s in $m){{(Invoke-CimMethod -InputObject $s -MethodName WmiSetBrightness -Arguments @{{Timeout=[uint32]1;Brightness=[byte]{v}}}).ReturnValue}}"#
            ));
            if result.is_ok_and(|s| !s.trim().is_empty() && s.lines().all(|l| l.trim() == "0")) {
                return Ok(Value::Null);
            }
            games::shell("ms-settings:display", None)?;
            return Ok(json!(
                "Brightness control unavailable. Opened Display settings."
            ));
        }
        "empty" => {
            ensure!(
                a["confirmed"] == true && unsafe { empty_trash() },
                "Cancelled or Recycle Bin unavailable"
            );
            return Ok(Value::Null);
        }
        "downloads" => {
            return games::shell(&app.path().download_dir()?.to_string_lossy(), None)
                .map(|_| Value::Null)
        }
        "settings" => "ms-settings:",
        "wifi" => "ms-settings:network-wifi",
        "bluetooth" => "ms-settings:bluetooth",
        "display" => "ms-settings:display",
        "refresh" => "ms-settings:display-advanced",
        "night" => "ms-settings:nightlight",
        "hdr" => "ms-settings:display-advancedcolor",
        "wallpaper" => "ms-settings:personalization-background",
        "sound" => "ms-settings:sound",
        _ => return Err(anyhow!("Unknown command")),
    };
    games::shell(target, None)?;
    Ok(Value::Null)
}
const WIDGETS: [&str; 6] = ["Clock", "Time", "Calendar", "System", "Weather", "Playing"];
fn floating_widget(app: &tauri::AppHandle, a: &Value, op: &str) -> Result<Value> {
    let name = a["name"].as_str().unwrap_or("");
    ensure!(WIDGETS.contains(&name), "Unknown widget");
    let label = format!("widget-{}", name.to_lowercase());
    let st = app.state::<State>();
    let existing = app.get_webview_window(&label);
    if op == "position" {
        if let Some(win) = existing {
            let p = win.outer_position()?;
            st.lock()?.put_doc(&label, &json!([p.x, p.y]))?;
            if app.config().identifier == "app.square.launcher" {
                unsafe { make_space(win.hwnd()?.0 as isize, false) }
            }
        }
        return Ok(Value::Null);
    }
    if op == "dismiss" {
        if let Some(win) = existing {
            unsafe { make_space(win.hwnd()?.0 as isize, true) }
            win.destroy()?
        }
        return Ok(Value::Null);
    }
    let height = match name {
        "Time" | "Playing" => 176.,
        "Calendar" => 340.,
        _ => 292.,
    };
    let win = if let Some(win) = existing {
        win
    } else {
        WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html".into()))
            .title(format!("Square · {name}"))
            .decorations(false)
            .skip_taskbar(true)
            .inner_size(310., height)
            .resizable(false)
            .center()
            .visible(false)
            .build()?
    };
    let last = st.lock()?.get_doc(&label)?;
    let point = if a["drop"] == true {
        let p = app.cursor_position()?;
        Some((p.x as i32 - 120, p.y as i32 - 25))
    } else {
        last[0]
            .as_i64()
            .zip(last[1].as_i64())
            .map(|(x, y)| (x as i32, y as i32))
    };
    if let Some((x, y)) = point {
        for m in win.available_monitors()? {
            let r = m.work_area();
            let (l, t) = (r.position.x, r.position.y);
            let (right, bottom) = (l + r.size.width as i32, t + r.size.height as i32);
            if (l..right).contains(&(x + 120)) && (t..bottom).contains(&(y + 25)) {
                let s = m.scale_factor();
                win.set_position(tauri::PhysicalPosition::new(
                    x.clamp(l, (right - (310. * s) as i32).max(l)),
                    y.clamp(t, (bottom - (height * s) as i32).max(t)),
                ))?;
                break;
            }
        }
    }
    win.show()?;
    win.set_focus()?;
    if app.config().identifier == "app.square.launcher" {
        unsafe { make_space(win.hwnd()?.0 as isize, false) }
    }
    Ok(Value::Null)
}
pub fn action(app: &tauri::AppHandle, op: &str, a: &Value) -> Result<Value> {
    let st = app.state::<State>();
    let idx = app.state::<Index>();
    let key = a["key"].as_str().unwrap_or("");
    let find = || {
        idx.files
            .lock()
            .unwrap()
            .iter()
            .find(|f| f.key == key)
            .cloned()
            .ok_or_else(|| anyhow!("Item moved or unavailable"))
    };
    let desk = app.path().desktop_dir()?;
    match op {
        "timer" => {
            let at = a["at"].as_i64().unwrap_or_default();
            ensure!(
                (0..=now() + 86401000).contains(&at),
                "Timer exceeds 24 hours"
            );
            timer(app, at);
            Ok(Value::Null)
        }
        "export" => {
            use base64::{engine::general_purpose::STANDARD, Engine};
            use std::io::Write;
            let b = STANDARD.decode(
                a["data"]
                    .as_str()
                    .and_then(|s| s.strip_prefix("data:image/png;base64,"))
                    .ok_or_else(|| anyhow!("PNG required"))?,
            )?;
            let img = image::load_from_memory_with_format(&b, image::ImageFormat::Png)?;
            if let Some(p) = rfd::FileDialog::new()
                .set_directory(desk)
                .set_file_name("Square.png")
                .add_filter("PNG", &["png"])
                .save_file()
            {
                ensure!(extension(&p) == "png", "Choose a PNG file");
                let mut output = std::io::Cursor::new(Vec::new());
                img.write_to(&mut output, image::ImageFormat::Png)?;
                std::fs::File::create(p)?.write_all(&output.into_inner())?;
            }
            Ok(Value::Null)
        }
        "processIcon" | "closeApp" => {
            let pid = u32::try_from(a["pid"].as_u64().unwrap_or(0))?;
            let born = a["born"].as_str().unwrap_or("").parse::<u64>()?;
            let mut path = vec![0u16; 32768];
            ensure!(
                op != "closeApp" || a["confirmed"] == true,
                "Confirm closing first"
            );
            ensure!(
                unsafe { inspect_app(pid, born, path.as_mut_ptr(), op == "closeApp") },
                "Window unavailable or protected"
            );
            if op == "closeApp" {
                return Ok(Value::Null);
            }
            let p =
                String::from_utf16_lossy(&path[..path.iter().position(|v| *v == 0).unwrap_or(0)]);
            Ok(json!(games::icon(&p)))
        }
        "displayModes" | "drives" => {
            let mut rows = Vec::<Value>::new();
            let ctx = (&mut rows as *mut Vec<Value>).cast();
            unsafe {
                if op == "drives" {
                    drives(ctx, drive)
                } else {
                    modes(ctx, mode)
                }
            }
            Ok(json!(rows))
        }
        "applyDisplay" => {
            let n = |k: &str| u32::try_from(a[k].as_u64().unwrap_or(0)).unwrap_or(0);
            ensure!(
                a["confirmed"] == true && unsafe { change_mode(n("x"), n("y"), n("hz")) },
                "Display change cancelled or unsupported"
            );
            Ok(Value::Null)
        }
        "hdr" => {
            let value = a["enable"].as_bool().map(i32::from).unwrap_or(-1);
            let result = unsafe { primary_hdr(value) };
            ensure!(
                value < 0 || result >= 0,
                "Windows could not change HDR. Open Display settings."
            );
            Ok(json!(result))
        }
        "wallpaper" => {
            if let Some(p) = rfd::FileDialog::new()
                .set_title("Set Windows wallpaper")
                .set_directory(desk)
                .add_filter("Image", &["jpg", "jpeg", "png", "bmp"])
                .pick_file()
            {
                ensure!(
                    matches!(extension(&p).as_str(), "png" | "jpg" | "jpeg" | "bmp"),
                    "Choose an image"
                );
                image::image_dimensions(&p)?;
                let path = p
                    .to_string_lossy()
                    .encode_utf16()
                    .chain([0])
                    .collect::<Vec<_>>();
                ensure!(
                    unsafe { set_background(path.as_ptr()) },
                    "Windows could not set this wallpaper"
                );
            }
            Ok(Value::Null)
        }
        "metrics" => {
            let mut total = [0.; 6];
            let mut rows = Vec::<Value>::new();
            unsafe {
                metrics(
                    total.as_mut_ptr(),
                    process,
                    (&mut rows as *mut Vec<Value>).cast(),
                )
            }
            return Ok(json!({"total":total,"rows":rows,"volume":unsafe{audio_control(0,0)}}));
        }
        "command" => command(app, a),
        "hotkey" | "bind" => shortcut(app, a, op == "bind"),
        "palette" => {
            panel(app, false)?;
            Ok(Value::Null)
        }
        "float" | "dismiss" | "position" => floating_widget(app, a, op),
        "dock" => {
            panel(app, true)?;
            Ok(Value::Null)
        }
        "undock" => {
            if a["all"] == true {
                for name in WIDGETS {
                    floating_widget(app, &json!({"name":name}), "dismiss")?;
                }
            }
            if let Some(w) = app.get_webview_window("widgets") {
                w.destroy()?
            }
            Ok(Value::Null)
        }
        "trim" => {
            *RESUME.lock().unwrap() = a["page"].as_str().map(String::from);
            if a["keep"] != true {
                sleep_view(app.clone())
            }
            unsafe { trim_idle() };
            Ok(Value::Null)
        }
        "load" | "save" => {
            ensure!(
                matches!(key, "essentials" | "widgets" | "paint" | "background"),
                "Unknown section"
            );
            let v = st.lock()?;
            if op == "load" {
                return v.get_doc(key);
            }
            v.put_doc(key, &a["data"])?;
            drop(v);
            app.emit("saved", key)?;
            Ok(Value::Null)
        }
        "background" => {
            let Some(file) = rfd::FileDialog::new()
                .set_directory(desk)
                .add_filter("Background", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            else {
                return Ok(Value::Null);
            };
            let img = json!(games::scaled(&file, 1920)?);
            st.lock()?.put_doc("background", &img)?;
            Ok(img)
        }
        "weather" => {
            let city = a["city"].as_str().unwrap_or("").trim();
            ensure!(!city.is_empty() && city.len() < 100, "Enter a city");
            let geo: Value = ureq::get("https://geocoding-api.open-meteo.com/v1/search")
                .query("name", city)
                .query("count", "1")
                .timeout(Duration::from_secs(8))
                .call()?
                .into_json()?;
            let loc = &geo["results"][0];
            ensure!(
                loc["latitude"].is_number() && loc["longitude"].is_number(),
                "City not found"
            );
            let data:Value=ureq::get(&format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5&timezone=auto",loc["latitude"],loc["longitude"])).timeout(Duration::from_secs(8)).call()?.into_json()?;
            Ok(
                json!({"place":loc["name"],"country":loc["country"],"now":data["current"],"daily":data["daily"]}),
            )
        }
        "refresh" => {
            refresh(app);
            Ok(Value::Null)
        }
        "find" => {
            let q = search::fold(a["q"].as_str().unwrap_or("").trim());
            ensure!(q.len() <= 500, "Search is too long");
            if q.is_empty() {
                return Ok(json!({"items":[],"results":[],"clips":[]}));
            }
            let (counts, library) = {
                let v = st.lock()?;
                let counts: HashMap<String, u64> =
                    serde_json::from_value(v.get_doc("frequency")?).unwrap_or_default();
                (counts, v.library.clone())
            };
            let results = {
                let files = idx.files.lock().unwrap();
                search::rank(&files, &library.items, &counts, &q)
                    .iter()
                    .map(|(score, f)| json!({"score":score,"entry":f}))
                    .collect::<Vec<_>>()
            };
            let mut clips = if a["clips"] == true && q.chars().count() >= 3 {
                clipboard::search(&st, &a["q"].as_str().unwrap_or("").trim().to_lowercase())?
            } else {
                vec![]
            };
            clips.truncate(3);
            Ok(json!({"items":search::library(&library, &q),"results":results,"clips":clips}))
        }
        "playing" => playing::current(&st),
        "hero" => playing::hero(&st, a["id"].as_str().unwrap_or("")),
        "icon" => Ok(json!(games::icon(&find()?.path))),
        "open" => {
            let f = find()?;
            games::shell(
                &f.path,
                Path::new(&f.path).parent().and_then(|p| p.to_str()),
            )?;
            let v = st.lock()?;
            let mut counts: HashMap<String, u64> =
                serde_json::from_value(v.get_doc("frequency")?).unwrap_or_default();
            *counts.entry(f.key).or_default() += 1;
            v.put_doc("frequency", &json!(counts))?;
            Ok(Value::Null)
        }
        "pin" => {
            let f = find()?;
            if !f.path.starts_with("shell:") {
                return Ok(json!(add(&st, vec![f.path.into()], "file", "")?));
            }
            let mut v = st.lock()?;
            let id = uuid();
            let img = games::icon(&f.path);
            if let Some(ref s) = img {
                v.set_art(&id, s)?
            }
            Ok(json!(v.update(|l| {
                if let Some(old) = l.items.iter_mut().find(|i| i.target == f.path) {
                    old.favorite = true
                } else {
                    l.items.push(Item {
                        id,
                        name: f.name,
                        kind: "App".into(),
                        target: f.path,
                        provider: "Start menu".into(),
                        favorite: true,
                        has_art: img.is_some(),
                        installed: true,
                        added: now(),
                        ..Default::default()
                    })
                }
                Ok(())
            })?))
        }
        "copyPath" | "rename" | "delete" => {
            let f = find()?;
            let p = PathBuf::from(&f.path);
            ensure!(p.is_absolute() && p.exists(), "No file path available");
            let wide: Vec<_> = f.path.encode_utf16().chain([0]).collect();
            if op == "copyPath" {
                ensure!(
                    unsafe { restore(st.1, 3, wide.as_ptr().cast(), (wide.len() - 1) * 2) },
                    "Clipboard busy"
                );
                return Ok(Value::Null);
            }
            ensure!(
                f.kind != "App" && a["confirmed"] == true,
                "Confirm this file action first"
            );
            if op == "delete" {
                ensure!(unsafe { trash_file(wide.as_ptr()) }, "Not deleted")
            } else {
                let name = a["name"].as_str().unwrap_or("").trim();
                ensure!(
                    !name.is_empty()
                        && !name.ends_with('.')
                        && !name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|', '\0']),
                    "Invalid file name"
                );
                let to = p.with_file_name(name);
                ensure!(!to.exists(), "Name already exists");
                std::fs::rename(&p, &to)?;
                st.lock()?.update(|l| {
                    for i in &mut l.items {
                        if i.target == f.path {
                            i.target = to.to_string_lossy().into();
                            i.name = name.into()
                        }
                    }
                    Ok(())
                })?;
            }
            refresh(app);
            Ok(Value::Null)
        }
        _ => Err(anyhow!("Unknown action")),
    }
}
