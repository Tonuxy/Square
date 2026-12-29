use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{DynamicImage, ImageFormat, ImageReader};
use serde_json::Value;
use std::{
    collections::HashSet, os::windows::process::CommandExt, process::Command, time::Duration,
};

extern "C" {
    fn file_warning(path: *const u16, downloaded: bool, shortcut: bool, can_delete: bool) -> i32;
    fn trash_file(path: *const u16) -> bool;
    fn launch(target: *const u16, cwd: *const u16) -> bool;
    fn icon_pixels(path: *const u16, pixels: *mut u8) -> i32;
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn shell(target: &str, dir: Option<&str>) -> Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let p = Path::new(target);
    let ext = extension(p);
    let mut held = None;
    if p.is_absolute()
        && p.is_file()
        && matches!(
            ext.as_str(),
            "exe"
                | "msi"
                | "msix"
                | "com"
                | "scr"
                | "cmd"
                | "ps1"
                | "vbs"
                | "bat"
                | "js"
                | "hta"
                | "lnk"
                | "url"
                | "jar"
                | "reg"
                | "cpl"
                | "pif"
                | "wsf"
                | "msp"
                | "appx"
        )
    {
        let shortcut = matches!(ext.as_str(), "lnk" | "url");
        let downloaded =
            std::fs::read_to_string(format!("{target}:Zone.Identifier")).is_ok_and(|s| {
                s.lines()
                    .any(|l| matches!(l.trim(), "ZoneId=3" | "ZoneId=4"))
            });
        let downloads = env_path("USERPROFILE")
            .join("Downloads")
            .canonicalize()
            .ok();
        let can_delete = downloads
            .is_some_and(|d| p.canonicalize().is_ok_and(|x| x.starts_with(d)))
            && !p.is_symlink();
        if !shortcut || downloaded || can_delete {
            held = Some(
                std::fs::OpenOptions::new()
                    .read(true)
                    .share_mode(1)
                    .open(p)?,
            );
            let name = wide(target);
            match unsafe {
                file_warning(
                    name.as_ptr(),
                    downloaded || can_delete,
                    shortcut,
                    can_delete,
                )
            } {
                1 => {}
                2 if can_delete => {
                    drop(held);
                    if rfd::MessageDialog::new()
                        .set_title("Delete downloaded file?")
                        .set_description(target)
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        == rfd::MessageDialogResult::Yes
                    {
                        ensure!(unsafe { trash_file(name.as_ptr()) }, "Deletion cancelled");
                        return Err(anyhow!("File removed"));
                    }
                    return Err(anyhow!("Cancelled"));
                }
                _ => return Err(anyhow!("Launch cancelled")),
            }
        }
    }
    let path = dir.map(wide);
    ensure!(
        !target.contains('\0')
            && unsafe {
                launch(
                    wide(target).as_ptr(),
                    path.as_ref().map_or(std::ptr::null(), |p| p.as_ptr()),
                )
            },
        "Windows couldn't open this item. Check the target or its launcher."
    );
    drop(held);
    Ok(())
}
pub fn thumbnail(img: DynamicImage, size: u32) -> Result<String> {
    let mut data = std::io::Cursor::new(Vec::new());
    let img = if img.width() > size || img.height() > size {
        img.thumbnail(size, size)
    } else {
        img
    };
    let (kind, format) = if img.color().has_alpha() {
        ("png", ImageFormat::Png)
    } else {
        ("jpeg", ImageFormat::Jpeg)
    };
    img.write_to(&mut data, format)?;
    Ok(format!(
        "data:image/{kind};base64,{}",
        STANDARD.encode(data.into_inner())
    ))
}
pub fn picture(p: &Path) -> Result<String> {
    scaled(p, 540)
}
pub fn scaled(p: &Path, size: u32) -> Result<String> {
    ensure!(
        p.metadata()?.len() < 32 * 1024 * 1024,
        "Please choose an image under 32 MB"
    );
    let mut reader = ImageReader::open(p)?.with_guessed_format()?;
    let mut lim = image::Limits::default();
    lim.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(lim);
    thumbnail(reader.decode()?, size)
}
pub fn icon(target: &str) -> Option<String> {
    let mut buf = vec![0; 256 * 256 * 4];
    let n =
        unsafe { icon_pixels(wide(&target.replace("/", r"\")).as_ptr(), buf.as_mut_ptr()) } as u32;
    if n == 0 {
        return None;
    }
    buf.truncate((n * n * 4) as usize);
    for p in buf.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
    }
    thumbnail(
        DynamicImage::ImageRgba8(image::RgbaImage::from_raw(n, n, buf)?),
        192,
    )
    .ok()
}
fn steam_root() -> PathBuf {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam")
        .and_then(|k| k.get_value::<String, _>("SteamPath"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(r"C:\Program Files (x86)\Steam"))
}
/// Wide library art, with the store header as a fallback. Both come from Steam's cache.
pub fn steam_hero(id: &str) -> Option<PathBuf> {
    if !steam_id(id) {
        return None;
    }
    let cache = steam_root().join("appcache/librarycache").join(id);
    ["library_hero.jpg", "library_header.jpg", "header.jpg"]
        .iter()
        .find_map(|name| {
            std::iter::once(cache.join(name))
                .chain(children(&cache).map(|d| d.join(name)))
                .find(|p| p.is_file())
        })
}
fn children(p: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|x| x.path())
}
fn pairs(s: &str, key: &str) -> Vec<String> {
    s.lines()
        .filter_map(|line| {
            let mut p = line.split('"');
            p.next()?;
            if !p.next()?.eq_ignore_ascii_case(key) {
                return None;
            }
            p.next()?;
            Some(p.next()?.replace(r"\\", r"\"))
        })
        .collect()
}
fn steam_id(id: &str) -> bool {
    id.bytes().all(|c| c.is_ascii_digit()) && id.parse::<u32>().is_ok_and(|n| n > 0 && n != 228980)
}
pub fn xbox_id(id: &str) -> bool {
    id.len() == 12
        && id
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}
fn exe(dir: &Path) -> Option<PathBuf> {
    children(dir)
        .filter(|p| {
            extension(p) == "exe"
                && !["unins", "setup", "crash", "redist", "report"]
                    .iter()
                    .any(|w| file_name(p).to_lowercase().contains(w))
        })
        .max_by_key(|p| p.metadata().map_or(0, |m| m.len()))
}
#[derive(Default)]
pub struct Scan {
    pub items: Vec<Item>,
    pub failed: HashSet<String>,
    pub art: Vec<(String, String)>,
}
impl Scan {
    fn push(
        &mut self,
        old: &Library,
        mut i: Item,
        cover: Option<PathBuf>,
        fallback: &str,
        full: bool,
    ) {
        if old.hidden.contains(&i.key) || self.items.iter().any(|g| g.key == i.key) {
            return;
        }
        let prev = old.items.iter().find(|g| g.key == i.key);
        if let Some(g) = prev {
            i.id = g.id.clone();
            i.cover = g.cover;
            i.has_art = g.has_art;
        }
        if !i.has_art {
            let mut img = cover.and_then(|p| picture(&p).ok());
            i.cover = img.is_some() && full;
            if img.is_none() && !fallback.is_empty() {
                img = icon(fallback)
            }
            if let Some(a) = img {
                i.has_art = true;
                self.art.push((i.id.clone(), a))
            }
        }
        self.items.push(i)
    }
    fn steam(&mut self, old: &Library) {
        let root = steam_root();
        let mut libraries = vec![root.clone()];
        if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            libraries.extend(pairs(&vdf, "path").iter().map(PathBuf::from))
        }
        for lib in libraries {
            let apps = lib.join("steamapps");
            for p in children(&apps)
                .filter(|p| extension(p) == "acf" && file_name(p).starts_with("appmanifest_"))
            {
                let Ok(s) = std::fs::read_to_string(&p) else {
                    continue;
                };
                let get = |k| pairs(&s, k).into_iter().next().unwrap_or_default();
                let id = get("appid");
                let name = get("name");
                let dir = get("installdir");
                if !steam_id(&id)
                    || file_name(&p) != format!("appmanifest_{id}")
                    || name.is_empty()
                    || dir.is_empty()
                    || dir.contains(['/', '\\', ':'])
                    || get("StateFlags").parse::<u32>().unwrap_or(0) & 4 == 0
                {
                    continue;
                }
                let folder = apps.join("common").join(dir);
                if !folder.is_dir() {
                    continue;
                }
                let cache = root.join("appcache/librarycache").join(&id);
                let cover = [
                    cache.join("library_600x900.jpg"),
                    cache.with_file_name(format!("{id}_library_600x900.jpg")),
                ]
                .into_iter()
                .chain(children(&cache).map(|d| d.join("library_capsule.jpg")))
                .find(|p| p.is_file());
                let fallback = if cover.is_none() {
                    exe(&folder).unwrap_or_default()
                } else {
                    PathBuf::new()
                };
                let mut i = Item::game(&name, "Steam", &id, &id);
                i.product = id;
                i.dir = folder.to_string_lossy().into();
                self.push(old, i, cover, &fallback.to_string_lossy(), true);
            }
        }
    }
    fn epic(&mut self, old: &Library) {
        let root = env_path("ProgramData").join("Epic/EpicGamesLauncher/Data/Manifests");
        for p in children(&root).filter(|p| extension(p) == "item") {
            let Some(data) = std::fs::read(p)
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            else {
                continue;
            };
            let get = |k: &str| data[k].as_str().unwrap_or("");
            let app = get("AppName");
            let name = get("DisplayName");
            if data["bIsIncompleteInstall"] == true
                || data["bIsApplication"] == false
                || get("LaunchExecutable").is_empty()
                || name.is_empty()
                || !valid_app(app)
            {
                continue;
            }
            let path = Path::new(get("InstallLocation")).join(get("LaunchExecutable"));
            if path.is_file() {
                let mut i = Item::game(name, "Epic Games", app, app);
                i.dir = get("InstallLocation").into();
                self.push(old, i, None, &path.to_string_lossy(), false)
            }
        }
    }
    fn local(&mut self, old: &Library) {
        let local = env_path("LOCALAPPDATA");
        let roblox = children(&local.join("Roblox/Versions"))
            .map(|d| d.join("RobloxPlayerBeta.exe"))
            .filter(|p| p.is_file())
            .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
        if let Some(path) = roblox {
            let s = path.to_string_lossy();
            let mut i = Item::game("Roblox", "Roblox", "player", &s);
            i.dir = local.join("Roblox/Versions").to_string_lossy().into();
            self.push(old, i, None, &s, false)
        }
        let mut paths = vec![
            (
                "Minecraft Launcher",
                env_path("ProgramFiles(x86)").join("Minecraft Launcher/MinecraftLauncher.exe"),
            ),
            (
                "Minecraft Launcher",
                env_path("ProgramFiles").join("Minecraft Launcher/MinecraftLauncher.exe"),
            ),
            (
                "Minecraft Launcher",
                local.join("Programs/Minecraft Launcher/MinecraftLauncher.exe"),
            ),
        ];
        for root in [
            r"SOFTWARE\GOG.com\Games",
            r"SOFTWARE\WOW6432Node\GOG.com\Games",
        ] {
            if let Ok(reg) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(root) {
                for id in reg.enum_keys().flatten() {
                    if let Ok(k) = reg.open_subkey(&id) {
                        if let (Ok(name), Ok(path)) = (
                            k.get_value::<String, _>("gameName"),
                            k.get_value::<String, _>("exe"),
                        ) {
                            if Path::new(&path).is_file() {
                                let mut i = Item::game(&name, "GOG", &id, &path);
                                i.dir = Path::new(&path)
                                    .parent()
                                    .unwrap_or(Path::new(""))
                                    .to_string_lossy()
                                    .into();
                                self.push(old, i, None, &path, false)
                            }
                        }
                    }
                }
            }
        }
        for (name, path) in paths.drain(..) {
            if path.is_file() && !self.items.iter().any(|g| g.name == name) {
                let s = path.to_string_lossy();
                self.push(
                    old,
                    Item::game(name, "Minecraft", "launcher", &s),
                    None,
                    &s,
                    false,
                )
            }
        }
    }
    fn packages(&mut self, old: &Library) -> Result<()> {
        #[derive(Deserialize)]
        struct Package {
            name: String,
            target: String,
            store: String,
            logo: String,
            xbox: bool,
        }
        let ps = env_path("SystemRoot").join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let output = Command::new(ps)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("store-games.ps1"),
            ])
            .creation_flags(0x08000000)
            .output()?;
        ensure!(output.status.success(), "Windows package scan failed");
        for p in serde_json::from_slice::<Vec<Package>>(&output.stdout)? {
            if !p.target.contains('!') || !valid_app(&p.target) {
                continue;
            }
            let mut i = Item::game(
                &p.name,
                if p.xbox { "Xbox" } else { "Microsoft Store" },
                &p.target,
                &p.target,
            );
            if p.xbox && xbox_id(&p.store) {
                i.product = p.store
            }
            self.push(
                old,
                i,
                Some(p.logo.into()),
                &format!(r"shell:AppsFolder\{}", p.target),
                false,
            );
        }
        Ok(())
    }
    pub fn run(old: &Library) -> Self {
        let mut s = Self::default();
        s.steam(old);
        s.epic(old);
        if s.packages(old).is_err() {
            s.failed
                .extend(["Xbox".to_string(), "Microsoft Store".to_string()])
        }
        s.local(old);
        s
    }
}
fn valid_app(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-!".contains(&b))
}
pub fn env_path(key: &str) -> PathBuf {
    std::env::var_os(key).unwrap_or_default().into()
}

pub fn merge(l: &mut Library, scan: Scan) {
    for i in &mut l.items {
        i.verified = false;
        if i.provider == "Start menu" {
            continue;
        }
        if i.key.is_empty() {
            i.installed = Path::new(&i.target).exists()
        } else if !scan.failed.contains(&i.provider) {
            i.installed = false;
        }
    }
    for mut i in scan.items {
        if l.hidden.contains(&i.key) {
            continue;
        }
        if let Some(g) = l.items.iter_mut().find(|g| g.key == i.key) {
            g.installed = true;
            g.target = i.target;
            g.dir = i.dir;
            g.product = i.product;
            g.verified = false;
            if !g.has_art && g.id == i.id {
                g.has_art = i.has_art;
                g.cover = i.cover
            }
        } else {
            i.installed = true;
            l.items.push(i)
        }
    }
}
fn market() -> Option<String> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultGeoName(name: *mut u16, count: i32) -> i32;
    }
    let mut name = [0u16; 16];
    if unsafe { GetUserDefaultGeoName(name.as_mut_ptr(), 16) } != 3 {
        return None;
    }
    let country = String::from_utf16(&name[..2]).ok()?.to_ascii_uppercase();
    country
        .bytes()
        .all(|b| b.is_ascii_uppercase())
        .then_some(country)
}
fn fetch(url: &str) -> Option<Value> {
    let resp = ureq::get(url).timeout(Duration::from_secs(6)).call().ok()?;
    resp.into_json().ok()
}
fn eligible(i: &Item) -> bool {
    !i.installed
        && i.kind == "Game"
        && i.key == format!("{}:{}", i.provider, i.target)
        && match i.provider.as_str() {
            "Steam" => i.product == i.target && steam_id(&i.product),
            "Xbox" => valid_app(&i.target) && i.target.contains('!') && xbox_id(&i.product),
            _ => false,
        }
}
pub fn verify(i: &Item) -> bool {
    if !eligible(i) {
        return false;
    }
    let id = &i.product;
    let Some(country) = market() else {
        return false;
    };
    if i.provider == "Steam" {
        let Some(data) = fetch(&format!(
            "https://store.steampowered.com/api/appdetails?appids={id}&l=english&cc={country}"
        )) else {
            return false;
        };
        let g = &data[id]["data"];
        return data[id]["success"] == true
            && g["steam_appid"].as_u64().map(|x| x.to_string()).as_ref() == Some(id)
            && g["type"] == "game"
            && g["platforms"]["windows"] == true
            && g["release_date"]["coming_soon"] == false
            && (g["is_free"] == true || g["packages"].as_array().is_some_and(|p| !p.is_empty()));
    }
    let Some(data) = fetch(&format!(
        "https://displaycatalog.mp.microsoft.com/v7.0/products/{id}?market={country}&languages=en-us"
    )) else {
        return false;
    };
    let g = &data["Product"];
    let family = i.target.split('!').next().unwrap_or("");
    g["ProductId"] == *id
        && g["ProductKind"] == "Game"
        && g["DisplaySkuAvailabilities"]
            .as_array()
            .is_some_and(|skus| {
                skus.iter().any(|s| {
                    s["Availabilities"]
                        .as_array()
                        .is_some_and(|a| !a.is_empty())
                        && s["Sku"]["Properties"]["Packages"]
                            .as_array()
                            .is_some_and(|pkgs| {
                                pkgs.iter().any(|p| {
                                    p["PackageFamilyName"] == family
                                        && p["PlatformDependencies"].as_array().is_some_and(
                                            |platforms| {
                                                platforms.iter().any(|d| {
                                                    matches!(
                                                        d["PlatformName"].as_str(),
                                                        Some(
                                                            "Windows.Desktop" | "Windows.Universal"
                                                        )
                                                    )
                                                })
                                            },
                                        )
                                })
                            })
                })
            })
}
pub fn open(i: &Item, install: bool) -> Result<()> {
    if install {
        ensure!(
            eligible(i) && i.verified && verify(i),
            "No current verified store listing. Refresh the library and try again."
        );
        let url = if i.provider == "Steam" {
            format!("steam://install/{}", i.product)
        } else {
            format!("ms-windows-store://pdp/?ProductId={}", i.product)
        };
        return shell(&url, None);
    }
    ensure!(
        i.installed,
        "Item is unavailable. Refresh after reinstalling or reconnecting the drive."
    );
    match i.provider.as_str() {
        "Start menu" => shell(&i.target, None),
        "Steam" if steam_id(&i.target) => shell(&format!("steam://rungameid/{}", i.target), None),
        "Epic Games" if valid_app(&i.target) => shell(
            &format!(
                "com.epicgames.launcher://apps/{}?action=launch&silent=true",
                i.target
            ),
            None,
        ),
        "Xbox" | "Microsoft Store" if valid_app(&i.target) => {
            shell(&format!(r"shell:AppsFolder\{}", i.target), None)
        }
        _ => {
            let p = Path::new(&i.target);
            ensure!(
                p.is_absolute() && p.exists(),
                "Target is missing. Refresh the library to update availability."
            );
            shell(&i.target, p.parent().and_then(|p| p.to_str()))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_manual_install() {
        let mut i = Item::game("Game", "Steam", "550", "550");
        i.installed = false;
        i.product = "550".into();
        assert!(eligible(&i));
        i.key.clear();
        assert!(!eligible(&i));
        i.key = "Steam:550".into();
        i.product = "550/evil".into();
        assert!(!eligible(&i));
        i = Item::game("Game", "Xbox", "A!B", "A!B");
        i.installed = false;
        i.product = "9NBLGGH2JHXJ".into();
        assert!(eligible(&i));
        i.provider = "Local".into();
        assert!(!eligible(&i));
    }
    #[test]
    #[ignore = "Uses live store listings"]
    fn public_catalogs() {
        let mut steam = Item::game("Left 4 Dead 2", "Steam", "550", "550");
        steam.installed = false;
        steam.product = "550".into();
        let mut xbox = Item::game(
            "Minecraft",
            "Xbox",
            "Microsoft.MinecraftUWP_8wekyb3d8bbwe!Game",
            "Microsoft.MinecraftUWP_8wekyb3d8bbwe!Game",
        );
        xbox.installed = false;
        xbox.product = "9NBLGGH2JHXJ".into();
        let a = verify(&steam);
        let b = verify(&xbox);
        assert!(a && b, "Steam verified {a}, Xbox verified {b}");
    }
    #[test]
    fn real_scan() {
        let scan = Scan::run(&Library::default());
        println!(
            "Found {} games and {} images. Failed providers {:?}",
            scan.items.len(),
            scan.art.len(),
            scan.failed
        );
        for g in &scan.items {
            println!(
                "{} / {} / cover={} art={}",
                g.provider, g.name, g.cover, g.has_art
            );
        }
    }
}
