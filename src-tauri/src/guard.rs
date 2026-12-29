//! Watches the Windows Downloads folder and asks about new programs, whatever browser saved them.
//! Also sets up the optional browser extension, which asks before the download instead.
use super::*;
use std::{
    collections::{BTreeSet, HashSet},
    ffi::c_void,
    time::{Duration, Instant},
};
extern "C" {
    fn watch_folder(
        path: *const u16,
        ctx: *mut c_void,
        event: extern "C" fn(*mut c_void, u32, *const u16, usize) -> bool,
    ) -> bool;
    fn download_alert(path: *const u16, name: *const u16) -> i32;
    fn show_in_folder(path: *const u16) -> bool;
    fn trash_file(path: *const u16) -> bool;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(security: *const c_void, manual: i32, on: i32, name: *const u16)
        -> *mut c_void;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
}
/// A named flag other Square processes can see. It disappears with its owner.
struct Flag(*mut c_void);
unsafe impl Send for Flag {}
impl Flag {
    fn raise(name: &str) -> Self {
        let name = games::wide(&format!("Local\\Square.Guard.{name}"));
        Self(unsafe { CreateEventW(std::ptr::null(), 1, 0, name.as_ptr()) })
    }
    fn up(name: &str) -> bool {
        let name = games::wide(&format!("Local\\Square.Guard.{name}"));
        let handle = unsafe { OpenEventW(0x0010_0000, 0, name.as_ptr()) };
        !handle.is_null() && unsafe { CloseHandle(handle) != 0 }
    }
}
impl Drop for Flag {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CloseHandle(self.0) };
        }
    }
}
/// Names an approved file without revealing its path.
fn kept(p: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.to_string_lossy().to_lowercase().hash(&mut h);
    format!("Kept.{:016x}", h.finish())
}
pub static ENABLED: AtomicBool = AtomicBool::new(true);
const RISKY: &str = "exe msi msix msixbundle appx appxbundle com bat cmd scr pif vbs vbe wsf js jse hta lnk url ps1 cpl reg jar msp iso img";
fn risky(p: &Path) -> bool {
    let ext = extension(p);
    !ext.is_empty() && RISKY.split(' ').any(|v| v == ext)
}
fn marker(p: &Path) -> String {
    std::fs::read(format!("{}:Zone.Identifier", p.display()))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}
fn from_internet(p: &Path) -> bool {
    marker(p)
        .lines()
        .any(|l| matches!(l.trim(), "ZoneId=3" | "ZoneId=4"))
}
/// Release files published by this GitHub account are never questioned.
const OWNER: &str = "Tonuxy";
type Files = BTreeSet<(u64, String)>;
/// Size and SHA-256 of every release file, from GitHub's public list.
fn releases() -> Option<Files> {
    let get = |path: String| -> Option<Value> {
        ureq::get(&format!("https://api.github.com/{path}?per_page=100"))
            .timeout(Duration::from_secs(8))
            .call()
            .ok()?
            .into_json()
            .ok()
    };
    let repos = get(format!("users/{OWNER}/repos"))?;
    let lists = std::thread::scope(|s| -> Option<Vec<Value>> {
        let jobs: Vec<_> = repos
            .as_array()?
            .iter()
            .filter_map(|r| r["name"].as_str())
            .map(|name| s.spawn(move || get(format!("repos/{OWNER}/{name}/releases"))))
            .collect();
        // An incomplete list is not remembered, so the next download tries again.
        jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
    })?;
    Some(
        lists
            .iter()
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(|r| r["assets"].as_array())
            .flatten()
            .filter_map(|a| {
                let digest = a["digest"].as_str()?.strip_prefix("sha256:")?;
                Some((a["size"].as_u64()?, digest.to_lowercase()))
            })
            .collect(),
    )
}
fn sha256(p: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let (mut file, mut hash) = (std::fs::File::open(p)?, Sha256::new());
    let mut part = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut part)?;
        if n == 0 {
            break;
        }
        hash.update(&part[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
/// Compares contents, so neither a copied name nor a lookalike site passes.
fn published(p: &Path) -> bool {
    static KNOWN: Mutex<(Option<Instant>, Files)> = Mutex::new((None, Files::new()));
    let Ok(size) = p.metadata().map(|m| m.len()) else {
        return false;
    };
    let listed = |files: &Files| files.iter().any(|(s, _)| *s == size);
    let mut known = KNOWN.lock().unwrap();
    if !listed(&known.1) {
        // Private windows hide the address. GitHub allows 60 anonymous requests an hour.
        let source = marker(p).to_lowercase();
        let possible = source.contains("github") || !source.contains("hosturl=http");
        let due = known
            .0
            .is_none_or(|t| t.elapsed() > Duration::from_secs(900));
        if possible && due {
            if let Some(files) = releases() {
                *known = (Some(Instant::now()), files);
            }
        }
    }
    listed(&known.1) && sha256(p).is_ok_and(|h| known.1.contains(&(size, h)))
}
/// Browsers rename a finished download, then add the Internet marker. Wait for both.
fn settled(p: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    let mut size = 0;
    for _ in 0..40 {
        let Ok(m) = p.metadata() else { return false };
        let free = || {
            std::fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(p)
                .is_ok()
        };
        if m.is_file() && m.len() > 0 && m.len() == size && from_internet(p) && free() {
            return true;
        }
        size = m.len();
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}
struct Watch<F> {
    dir: PathBuf,
    renamed: Option<PathBuf>,
    found: F,
}
extern "C" fn event<F: FnMut(Option<PathBuf>) -> bool>(
    ctx: *mut c_void,
    action: u32,
    name: *const u16,
    len: usize,
) -> bool {
    let w = unsafe { &mut *ctx.cast::<Watch<F>>() };
    if action == 0 {
        return (w.found)(None);
    }
    let name = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(name, len) });
    let p = w.dir.join(name);
    match action {
        // Renaming a program that already sat here is not a new download.
        4 => w.renamed = Some(p),
        1 | 5 => {
            let before = w.renamed.take().filter(|_| action == 5);
            if risky(&p) && !before.is_some_and(|b| risky(&b)) {
                return (w.found)(Some(p));
            }
        }
        _ => {}
    }
    true
}
/// Calls `found` once with None when ready, then for each new risky file until it returns false.
fn watch<F: FnMut(Option<PathBuf>) -> bool>(dir: &Path, found: F) -> bool {
    let mut w = Watch {
        dir: dir.into(),
        renamed: None,
        found,
    };
    let path = games::wide(&dir.to_string_lossy());
    unsafe { watch_folder(path.as_ptr(), (&mut w as *mut Watch<F>).cast(), event::<F>) }
}
fn ask(p: &Path) {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock();
    if Flag::up("Browser") {
        // The extension reports an approved file right after the browser finishes it.
        std::thread::sleep(Duration::from_millis(700));
    }
    if !ENABLED.load(Ordering::Acquire) || !p.is_file() || Flag::up(&kept(p)) || published(p) {
        return;
    }
    let path = games::wide(&p.to_string_lossy());
    // Direction marks can disguise an extension, so show them.
    let name: String = p
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .map(|c| match c {
            '\u{0}'..='\u{1f}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}' => '?',
            c => c,
        })
        .collect();
    unsafe {
        match download_alert(path.as_ptr(), games::wide(&name).as_ptr()) {
            1 => {
                trash_file(path.as_ptr());
            }
            2 => {
                show_in_folder(path.as_ptr());
            }
            _ => {}
        }
    }
}
/// Changes the setting here and in the connected extension.
pub fn enable(on: bool) {
    static STATE: Mutex<Option<Flag>> = Mutex::new(None);
    ENABLED.store(on, Ordering::Release);
    let mut state = STATE.lock().unwrap();
    *state = None;
    *state = Some(Flag::raise(if on { "On" } else { "Off" }));
}
pub fn start(app: &tauri::AppHandle) {
    if let Ok(dir) = folder(app) {
        // Follow updates and a moved portable copy, but only after the person set it up.
        if dir.is_dir() {
            let _ = install(app);
        }
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let busy: &'static Mutex<HashSet<PathBuf>> = Box::leak(Box::default());
        loop {
            if let Ok(dir) = app.path().download_dir() {
                watch(&dir, |p| {
                    let Some(p) = p.filter(|_| ENABLED.load(Ordering::Acquire)) else {
                        return true;
                    };
                    if busy.lock().unwrap().insert(p.clone()) {
                        std::thread::spawn(move || {
                            if settled(&p) {
                                ask(&p)
                            }
                            busy.lock().unwrap().remove(&p);
                        });
                    }
                    true
                });
            }
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}
const HOST: &str = "app.square.guard";
const ORIGIN: &str = "chrome-extension://abifibclhgmpopigpbcpchchkaelmokb/";
const FILES: [(&str, &[u8]); 9] = [
    (
        "manifest.json",
        include_bytes!("../../extension/manifest.json"),
    ),
    (
        "background.js",
        include_bytes!("../../extension/background.js"),
    ),
    ("ask.html", include_bytes!("../../extension/ask.html")),
    ("ask.js", include_bytes!("../../extension/ask.js")),
    ("popup.html", include_bytes!("../../extension/popup.html")),
    ("popup.js", include_bytes!("../../extension/popup.js")),
    ("style.css", include_bytes!("../../extension/style.css")),
    (
        "icons/32.png",
        include_bytes!("../../extension/icons/32.png"),
    ),
    (
        "icons/128.png",
        include_bytes!("../../extension/icons/128.png"),
    ),
];
/// Name, default-browser prefix, program, extensions page and messaging key.
const BROWSERS: [(&str, &str, &str, &str, &str); 3] = [
    (
        "Edge",
        "MSEdge",
        "msedge.exe",
        "edge://extensions",
        "Microsoft\\Edge",
    ),
    (
        "Chrome",
        "Chrome",
        "chrome.exe",
        "chrome://extensions",
        "Google\\Chrome",
    ),
    (
        "Brave",
        "Brave",
        "brave.exe",
        "brave://extensions",
        "BraveSoftware\\Brave-Browser",
    ),
];
fn program(exe: &str) -> Option<PathBuf> {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .iter()
        .find_map(|root| {
            RegKey::predef(*root)
                .open_subkey(format!(
                    "Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{exe}"
                ))
                .and_then(|k| k.get_value::<String, _>(""))
                .ok()
                .map(|p| PathBuf::from(p.trim_matches('"')))
                .filter(|p| p.is_file())
        })
}
/// The default browser when it takes this extension, otherwise the first installed one that does.
fn browser() -> Result<(usize, PathBuf)> {
    let default = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(
            "Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\https\\UserChoice",
        )
        .and_then(|k| k.get_value::<String, _>("ProgId"))
        .unwrap_or_default();
    let mut order: Vec<usize> = (0..BROWSERS.len()).collect();
    order.sort_by_key(|&i| !default.starts_with(BROWSERS[i].1));
    order
        .into_iter()
        .find_map(|i| program(BROWSERS[i].2).map(|p| (i, p)))
        .ok_or_else(|| anyhow!("Install Edge, Chrome or Brave to use the extension"))
}
fn folder(app: &tauri::AppHandle) -> Result<PathBuf> {
    Ok(app
        .path()
        .app_local_data_dir()?
        .join("Square Download Guard"))
}
/// Writes the bundled extension and lets browsers start this program as its local partner.
fn install(app: &tauri::AppHandle) -> Result<PathBuf> {
    let dir = folder(app)?;
    std::fs::create_dir_all(dir.join("icons"))?;
    for (name, data) in FILES {
        let p = dir.join(name);
        if std::fs::read(&p).ok().as_deref() != Some(data) {
            std::fs::write(p, data)?;
        }
    }
    let host = dir.with_file_name("download-guard.json");
    std::fs::write(
        &host,
        serde_json::to_vec_pretty(&json!({
            "name": HOST,
            "description": "Square Download Guard",
            "path": std::env::current_exe()?,
            "type": "stdio",
            "allowed_origins": [ORIGIN],
        }))?,
    )?;
    for (_, _, exe, _, key) in BROWSERS {
        if program(exe).is_some() {
            RegKey::predef(HKEY_CURRENT_USER)
                .create_subkey(format!("Software\\{key}\\NativeMessagingHosts\\{HOST}"))?
                .0
                .set_value("", &host.to_string_lossy().as_ref())?;
        }
    }
    Ok(dir)
}
pub fn action(app: &tauri::AppHandle, op: &str) -> Result<Value> {
    match op {
        "status" => Ok(json!({"connected": Flag::up("Browser")})),
        "setup" => {
            let (i, _) = browser()?;
            let dir = install(app)?;
            Ok(json!({"browser": BROWSERS[i].0, "page": BROWSERS[i].3, "folder": dir}))
        }
        "browser" => {
            std::process::Command::new(browser()?.1).spawn()?;
            Ok(Value::Null)
        }
        _ => Err(anyhow!("Unknown action")),
    }
}
/// Browsers start Square with the extension's address to exchange messages over stdio.
pub fn hosted() -> bool {
    if !std::env::args().any(|a| a == ORIGIN) {
        return false;
    }
    use std::io::{Read, Write};
    let _browser = Flag::raise("Browser");
    std::thread::spawn(|| {
        let mut last = None;
        loop {
            // Without Square running, the extension keeps its last known setting.
            let on = if Flag::up("On") {
                Some(true)
            } else if Flag::up("Off") {
                Some(false)
            } else {
                None
            };
            if last.is_none() || on.is_some() && last != Some(on) {
                let text = json!({ "on": on }).to_string();
                let mut out = std::io::stdout().lock();
                let sent = out
                    .write_all(&(text.len() as u32).to_le_bytes())
                    .and_then(|_| out.write_all(text.as_bytes()))
                    .and_then(|_| out.flush());
                if sent.is_err() {
                    std::process::exit(0)
                }
                last = Some(on);
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    let mut input = std::io::stdin().lock();
    let mut approved: Vec<(Instant, Flag)> = vec![];
    loop {
        let mut size = [0; 4];
        if input.read_exact(&mut size).is_err() {
            return true;
        }
        let size = u32::from_le_bytes(size) as usize;
        let mut body = vec![0; size.min(1 << 20)];
        if size > body.len() || input.read_exact(&mut body).is_err() {
            return true;
        }
        approved.retain(|(at, _)| at.elapsed() < Duration::from_secs(120));
        let message: Value = serde_json::from_slice(&body).unwrap_or_default();
        if let Some(p) = message["kept"].as_str() {
            approved.push((Instant::now(), Flag::raise(&kept(Path::new(p)))));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_finished_downloads_only() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("square-guard-{}", uuid()));
        std::fs::create_dir_all(&dir)?;
        let (tx, rx) = std::sync::mpsc::channel();
        let inner = dir.clone();
        let t = std::thread::spawn(move || {
            watch(&inner, |p| {
                let done = p.as_ref().is_some_and(|p| p.ends_with("stop.exe"));
                tx.send(p).unwrap();
                !done
            })
        });
        let wait = Duration::from_secs(5);
        assert_eq!(rx.recv_timeout(wait)?, None);
        let file = dir.join("Setup.EXE");
        std::fs::write(dir.join("notes.pdf"), "text")?;
        std::fs::write(dir.join("1.crdownload"), "synthetic")?;
        std::fs::rename(dir.join("1.crdownload"), &file)?;
        std::fs::write(
            dir.join("Setup.EXE:Zone.Identifier"),
            "[ZoneTransfer]\r\nZoneId=3\r\n",
        )?;
        assert_eq!(rx.recv_timeout(wait)?, Some(file.clone()));
        assert!(settled(&file));
        // Renaming an existing program stays quiet. The next event is the stop file.
        std::fs::rename(&file, dir.join("Renamed.exe"))?;
        std::fs::write(dir.join("stop.exe"), "synthetic")?;
        assert_eq!(rx.recv_timeout(wait)?, Some(dir.join("stop.exe")));
        assert!(t.join().unwrap());
        assert!(!from_internet(&dir.join("stop.exe")));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
    #[test]
    fn file_types() {
        for n in ["a.exe", "a.MSI", "a.pdf.scr", "a.iso"] {
            assert!(risky(Path::new(n)), "{n}")
        }
        for n in ["a.pdf", "exe", "a.png", "a.crdownload", "a.zip"] {
            assert!(!risky(Path::new(n)), "{n}")
        }
    }
    #[test]
    fn approved_files() {
        let p = Path::new("C:\\Synthetic\\Setup.exe");
        assert_eq!(kept(p), kept(Path::new("c:\\synthetic\\setup.EXE")));
        assert!(!Flag::up(&kept(p)));
        let flag = Flag::raise(&kept(p));
        assert!(Flag::up(&kept(p)));
        drop(flag);
        assert!(!Flag::up(&kept(p)));
    }
    #[test]
    fn extension_matches_its_address() -> Result<()> {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let manifest: Value = serde_json::from_slice(FILES[0].1)?;
        assert!(!STANDARD
            .decode(manifest["key"].as_str().unwrap())?
            .is_empty());
        let script = String::from_utf8_lossy(FILES[1].1);
        assert!(script.contains(HOST));
        assert!(script.contains(&format!("({})", RISKY.replace(' ', "|"))));
        Ok(())
    }
    #[test]
    #[ignore]
    fn own_releases() -> Result<()> {
        let files = releases().ok_or_else(|| anyhow!("GitHub unavailable"))?;
        assert!(files.len() >= 50, "{}", files.len());
        let mut data = vec![];
        std::io::Read::read_to_end(
            &mut ureq::get(
                "https://github.com/Tonuxy/leafkits/releases/download/1.2.0/leafKits-1.2.0.jar",
            )
            .call()?
            .into_reader(),
            &mut data,
        )?;
        let dir = std::env::temp_dir().join(format!("square-guard-{}", uuid()));
        std::fs::create_dir_all(&dir)?;
        let save = |name: &str, data: &[u8]| -> Result<PathBuf> {
            let p = dir.join(name);
            std::fs::write(&p, data)?;
            std::fs::write(
                format!("{}:Zone.Identifier", p.display()),
                "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://github.com/\r\n",
            )?;
            Ok(p)
        };
        assert!(published(&save("leafKits-1.2.0.jar", &data)?));
        assert!(published(&save("leafKits-1.2.0 (1).jar", &data)?));
        // Same name and size, changed contents.
        *data.last_mut().unwrap() ^= 1;
        assert!(!published(&save("leafKits-1.2.0.jar", &data)?));
        assert!(!published(&save("other.exe", b"synthetic")?));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
