//! Matches open windows to installed library games. Reads process details only.
use super::*;
use std::{collections::HashMap, ffi::c_void, time::Duration};
extern "C" {
    fn running_apps(
        ctx: *mut c_void,
        row: extern "C" fn(*mut c_void, u64, *const u16, *const u16, *const u16),
    );
    fn shortcut_target(path: *const u16, out: *mut u16, size: i32) -> bool;
}
struct Running {
    born: i64,
    path: String,
    model: String,
    title: String,
}
extern "C" fn row(ctx: *mut c_void, born: u64, p: *const u16, m: *const u16, t: *const u16) {
    let text = |p: *const u16| unsafe {
        let mut len = 0;
        while *p.add(len) != 0 {
            len += 1
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len)).to_lowercase()
    };
    unsafe {
        (*ctx.cast::<Vec<Running>>()).push(Running {
            born: born as i64,
            path: text(p),
            model: text(m),
            title: text(t),
        })
    }
}
const LAUNCHERS: [&str; 9] = [
    "minecraft",
    "modrinth",
    "prism",
    "multimc",
    "curseforge",
    "atlauncher",
    "gdlauncher",
    "tlauncher",
    "lunar",
];
fn file(path: &str) -> &str {
    path.rsplit('\\').next().unwrap_or("")
}
fn java(r: &Running) -> bool {
    matches!(file(&r.path), "java.exe" | "javaw.exe") && r.title.starts_with("minecraft")
}
/// `target` is the lowercase executable behind the item, with shortcuts resolved.
fn matches(i: &Item, target: &str, r: &Running) -> bool {
    let name = i.name.to_lowercase();
    let exe = file(&r.path);
    if java(r) {
        return LAUNCHERS.iter().any(|l| file(target).contains(l))
            || name.contains("minecraft")
                && matches!(
                    i.provider.as_str(),
                    "Minecraft" | "Xbox" | "Microsoft Store"
                )
                && (name.contains("java") || name.contains("launcher"));
    }
    // An open launcher or helper is not a game in progress.
    if name.contains("launcher")
        || ["launcher", "crash", "report", "unins", "setup", "redist"]
            .iter()
            .any(|w| exe.contains(w))
    {
        return false;
    }
    if !r.model.is_empty() && r.model == i.target.to_lowercase() {
        return true;
    }
    let dir = i.dir.to_lowercase().replace('/', "\\");
    if !dir.is_empty()
        && r.path
            .starts_with(&format!("{}\\", dir.trim_end_matches('\\')))
    {
        return i.provider != "Roblox" || exe == file(target);
    }
    matches!(i.provider.as_str(), "Local" | "GOG" | "Shortcut" | "Roblox")
        && r.path == target
        && !matches!(
            exe,
            "steam.exe" | "epicgameslauncher.exe" | "explorer.exe" | "cmd.exe"
        )
        && !LAUNCHERS.iter().any(|l| exe.contains(l))
}
fn choose<'a>(items: &'a [(Item, String)], apps: &[Running]) -> Option<(&'a Item, i64)> {
    let mut found: HashMap<&str, (&Item, i64)> = HashMap::new();
    for r in apps {
        let hit = items
            .iter()
            .filter(|(i, target)| matches(i, target, r))
            .max_by_key(|(i, _)| {
                (
                    java(r) && i.name.to_lowercase().contains("java") && i.last == 0,
                    i.last,
                    i.provider != "Shortcut",
                )
            });
        if let Some((i, _)) = hit {
            let e = found.entry(&i.id).or_insert((i, r.born));
            e.1 = e.1.min(r.born)
        }
    }
    found.into_values().max_by_key(|(_, born)| *born)
}
fn target(i: &Item) -> String {
    static LINKS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    if extension(Path::new(&i.target)) != "lnk" {
        return i.target.to_lowercase().replace('/', "\\");
    }
    let mut links = LINKS.lock().unwrap();
    links
        .get_or_insert_default()
        .entry(i.target.clone())
        .or_insert_with(|| {
            let mut out = [0u16; 1024];
            if unsafe { shortcut_target(games::wide(&i.target).as_ptr(), out.as_mut_ptr(), 1024) } {
                let n = out.iter().position(|c| *c == 0).unwrap_or(0);
                String::from_utf16_lossy(&out[..n]).to_lowercase()
            } else {
                String::new()
            }
        })
        .clone()
}
pub fn current(st: &State) -> Result<Value> {
    let items: Vec<_> = st
        .lock()?
        .library
        .items
        .iter()
        .filter(|i| i.kind == "Game" && i.installed)
        .cloned()
        .collect();
    let items: Vec<_> = items
        .into_iter()
        .map(|i| {
            let t = target(&i);
            (i, t)
        })
        .collect();
    let mut apps = Vec::<Running>::new();
    unsafe { running_apps((&mut apps as *mut Vec<Running>).cast(), row) }
    Ok(match choose(&items, &apps) {
        Some((i, born)) => json!({"id":i.id,"name":i.name,"provider":i.provider,"started":born}),
        None => Value::Null,
    })
}
fn catalog(product: &str) -> Result<Vec<u8>> {
    use std::io::Read;
    let data: Value = ureq::get(&format!(
        "https://displaycatalog.mp.microsoft.com/v7.0/products/{product}?market=US&languages=en-us"
    ))
    .timeout(Duration::from_secs(8))
    .call()?
    .into_json()?;
    let images = data["Product"]["LocalizedProperties"][0]["Images"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let uri = ["SuperHeroArt", "TitledHeroArt"]
        .iter()
        .find_map(|k| images.iter().find(|i| i["ImagePurpose"] == *k))
        .and_then(|i| i["Uri"].as_str())
        .filter(|u| u.starts_with("//store-images.s-microsoft.com/"))
        .ok_or_else(|| anyhow!("No background"))?;
    let mut bytes = vec![];
    ureq::get(&format!("https:{uri}?w=1600&q=85"))
        .timeout(Duration::from_secs(12))
        .call()?
        .into_reader()
        .take(12 * 1024 * 1024)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
/// Wide art from the Steam cache or, for Store games, the Microsoft catalog. Saved after the first use.
pub fn hero(st: &State, id: &str) -> Result<Value> {
    let key = format!("hero:{id}");
    let item = {
        let mut v = st.lock()?;
        if let Some(a) = v.art(&key)? {
            return Ok(json!(a));
        }
        v.library.item(id)?.clone()
    };
    let image = if item.provider == "Steam" {
        games::steam_hero(&item.product).and_then(|p| games::scaled(&p, 1600).ok())
    } else if games::xbox_id(&item.product) {
        catalog(&item.product)
            .and_then(|b| games::thumbnail(image::load_from_memory(&b)?, 1600))
            .ok()
    } else {
        None
    };
    if let Some(a) = &image {
        st.lock()?.set_art(&key, a)?
    }
    Ok(json!(image))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn app(path: &str, model: &str, title: &str, born: i64) -> Running {
        Running {
            born,
            path: path.to_lowercase(),
            model: model.to_lowercase(),
            title: title.to_lowercase(),
        }
    }
    fn pair(mut i: Item, dir: &str) -> (Item, String) {
        i.dir = dir.into();
        let t = i.target.to_lowercase();
        (i, t)
    }
    #[test]
    fn finds_the_game() {
        let items = vec![
            pair(
                Item::game("Raft", "Steam", "648800", "648800"),
                r"C:/Steam\steamapps\common\Raft",
            ),
            pair(
                Item::game("Minecraft for Windows", "Xbox", "A!Game", "Pack_x!Game"),
                "",
            ),
            pair(
                Item::game("Minecraft: Java Edition", "Xbox", "J!Game", "Java_x!Game"),
                "",
            ),
            pair(
                Item::game("Minecraft Launcher", "Xbox", "L!M", "Launch_x!Minecraft"),
                "",
            ),
            pair(
                Item::game(
                    "Roblox",
                    "Roblox",
                    "player",
                    r"C:\R\Versions\1\RobloxPlayerBeta.exe",
                ),
                r"C:\R\Versions",
            ),
            pair(Item::game("Mine", "Local", "", r"D:\games\mine.exe"), ""),
        ];
        let name = |apps: &[Running]| choose(&items, apps).map(|(i, t)| (i.name.clone(), t));
        let hit = |n: &str, t| Some((n.to_string(), t));
        let raft = r"C:\Steam\steamapps\common\Raft\Raft.exe";
        assert_eq!(name(&[app(raft, "", "Raft", 5)]), hit("Raft", 5));
        assert_eq!(
            name(&[app(
                r"C:\Steam\steamapps\common\Raft 2\Raft.exe",
                "",
                "Raft",
                5
            )]),
            None
        );
        assert_eq!(
            name(&[app(
                r"C:\Steam\steamapps\common\Raft\UnityCrashHandler64.exe",
                "",
                "x",
                5
            )]),
            None
        );
        assert_eq!(
            name(&[
                app(r"C:\WindowsApps\m.exe", "Pack_x!Game", "Minecraft", 7),
                app(raft, "", "Raft", 5)
            ]),
            hit("Minecraft for Windows", 7)
        );
        assert_eq!(
            name(&[app(r"C:\x\javaw.exe", "", "Minecraft 1.21.4", 3)]),
            hit("Minecraft: Java Edition", 3)
        );
        assert_eq!(name(&[app(r"C:\x\javaw.exe", "", "Tax tool", 3)]), None);
        assert_eq!(
            name(&[app(
                r"C:\x\launcher.exe",
                "Launch_x!Minecraft",
                "Minecraft Launcher",
                3
            )]),
            None
        );
        assert_eq!(
            name(&[app(
                r"C:\R\Versions\2\RobloxStudioBeta.exe",
                "",
                "Studio",
                3
            )]),
            None
        );
        assert_eq!(
            name(&[app(
                r"C:\R\Versions\2\RobloxPlayerBeta.exe",
                "",
                "Roblox",
                3
            )]),
            hit("Roblox", 3)
        );
        assert_eq!(
            name(&[app(r"D:\games\mine.exe", "", "Mine", 9)]),
            hit("Mine", 9)
        );
        assert_eq!(name(&[app(r"D:\games\other.exe", "", "Other", 9)]), None);
    }
}
