//! Indexes everyday files and ranks every Command result on one scale.
use super::*;
use std::{collections::HashMap, os::windows::fs::MetadataExt};

#[derive(Clone, Serialize, Default)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub path: String,
    pub kind: String,
    #[serde(skip)]
    depth: u8,
    #[serde(skip)]
    changed: i64,
}
pub fn entry(path: String, name: String, kind: &str) -> Entry {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    Entry {
        key: format!("{:x}", h.finish()),
        name,
        path,
        kind: kind.into(),
        ..Default::default()
    }
}
const TYPES: [(&str, &str); 7] = [
    (
        "document doc docs dokument",
        "pdf doc docx odt rtf txt md pages epub",
    ),
    ("spreadsheet sheet kalkyl", "xls xlsx csv ods"),
    ("presentation slides", "ppt pptx odp key"),
    (
        "image images photo photos picture pictures bild bilder",
        "png jpg jpeg gif webp bmp svg heic avif psd ai kra xcf tif tiff ico",
    ),
    ("video videos film", "mp4 mkv mov avi webm m4v wmv"),
    (
        "audio music song ljud musik",
        "mp3 wav flac m4a ogg aac opus mid flp",
    ),
    ("archive zip", "zip rar 7z tar gz"),
];
const OTHER: &str = "exe msi iso apk jar lnk url html htm ics torrent ttf otf blend fbx obj stl glb aep prproj drp fig sketch rbxl rbxlx mcworld mcpack mcaddon mctemplate litematic schem schematic nbt safetensors gguf ipynb tex";
/// Files people open by hand. Everything else needs its exact name.
fn everyday(ext: &str) -> bool {
    TYPES
        .iter()
        .map(|t| t.1)
        .chain([OTHER])
        .any(|l| l.split(' ').any(|e| e == ext))
}
/// Source trees, websites, game worlds and program data are found by folder. Their parts are noise.
fn bundle(names: &[(String, bool)]) -> bool {
    const MARKS: &str = ".git package.json cargo.toml pyproject.toml requirements.txt cmakelists.txt makefile go.mod pom.xml build.gradle build.gradle.kts gradlew composer.json level.dat pack.mcmeta plugin.yml manifest.json unins000.exe projectsettings node_modules index.html readme.md license";
    let marked = names.iter().any(|(n, _)| {
        MARKS.split(' ').any(|m| m == n)
            || [".sln", ".csproj", ".vcxproj", ".uproject", ".dll"]
                .iter()
                .any(|e| n.ends_with(e))
    });
    let files: Vec<_> = names.iter().filter(|n| !n.1).collect();
    let known = files
        .iter()
        .filter(|(n, _)| everyday(&extension(Path::new(n))))
        .count();
    marked || files.len() >= 4 && known * 5 < files.len() * 2
}
pub fn walk(root: &Path, level: u8, limit: usize, apps: bool, out: &mut Vec<Entry>) {
    if level >= if apps { 7 } else { 5 } {
        return;
    }
    let files: Vec<_> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    if !apps && level > 0 {
        let names: Vec<_> = files
            .iter()
            .map(|f| {
                (
                    f.file_name().to_string_lossy().to_lowercase(),
                    f.file_type().is_ok_and(|t| t.is_dir()),
                )
            })
            .collect();
        if bundle(&names) {
            return;
        }
    }
    let mut dirs = vec![];
    for file in files {
        if out.len() >= limit {
            return;
        }
        let p = file.path();
        let Some(name) = p.file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        if name.starts_with(['.', '~', '$'])
            || matches!(
                name,
                "target"
                    | "node_modules"
                    | "__pycache__"
                    | "venv"
                    | "tools"
                    | "dist"
                    | "desktop.ini"
            )
        {
            continue;
        }
        let Ok(m) = file.metadata() else { continue };
        if m.file_attributes() & 0x406 != 0 {
            continue;
        }
        let dir = m.is_dir();
        let ext = extension(&p);
        let link = matches!(ext.as_str(), "lnk" | "url");
        let partial = matches!(ext.as_str(), "crdownload" | "part" | "tmp" | "log" | "bak");
        if (!apps || link) && (dir || !partial) {
            let mut e = entry(
                p.to_string_lossy().to_string(),
                if link { file_name(&p) } else { name.into() },
                if apps {
                    "App"
                } else if dir {
                    "Folder"
                } else if link {
                    "Shortcut"
                } else {
                    "File"
                },
            );
            e.depth = level;
            e.changed = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as i64);
            out.push(e)
        }
        if dir {
            dirs.push(p)
        }
    }
    // Finish a level before going deeper, so the limit drops buried files first.
    for d in dirs {
        walk(&d, level + 1, limit, apps, out)
    }
}
/// Lowercase without the accents people skip when typing.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à'..='å' => 'a',
            'ç' => 'c',
            'è'..='ë' => 'e',
            'ì'..='ï' => 'i',
            'ñ' => 'n',
            'ò'..='ö' | 'ø' => 'o',
            'ù'..='ü' => 'u',
            c => c,
        })
        .collect()
}
fn words(name: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut last = ' ';
    for c in name.chars() {
        if !c.is_alphanumeric() {
            out.push(String::new())
        } else {
            if c.is_uppercase() && last.is_lowercase() || c.is_numeric() != last.is_numeric() {
                out.push(String::new())
            }
            out.last_mut().unwrap().push(c)
        }
        last = c;
    }
    out.iter()
        .filter(|w| !w.is_empty())
        .map(|w| fold(w))
        .collect()
}
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<_>, Vec<_>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let mut n = (row[j - 1] + 1)
                .min(rows[i - 1][j] + 1)
                .min(rows[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                n = n.min(rows[i - 2][j - 2] + 1)
            }
            row.push(n)
        }
        rows.push(row)
    }
    rows[a.len()][b.len()]
}
/// Typos keep the first letter, which rules out most accidental matches.
fn typo(word: &str, t: &str) -> bool {
    let n = t.chars().count();
    let allowed = match n {
        0..=3 => return false,
        4..=6 => 1,
        _ => 2,
    };
    if word.chars().next() != t.chars().next() {
        return false;
    }
    let len = word.chars().count();
    distance(word, t) <= allowed
        || (len > n && distance(&word.chars().take(n).collect::<String>(), t) <= 1)
}
fn is_type(kind: &str, ext: &str, t: &str) -> bool {
    match kind {
        "Game" => matches!(t, "game" | "games" | "spel"),
        "Folder" => matches!(t, "folder" | "folders" | "directory" | "mapp"),
        "App" => matches!(t, "app" | "apps" | "program"),
        "File" => {
            ext == t
                || TYPES.iter().any(|(names, exts)| {
                    names.split(' ').any(|n| n == t) && exts.split(' ').any(|e| e == ext)
                })
        }
        _ => false,
    }
}
/// Every typed word has to match something. Returns None for anything else.
pub fn score(name: &str, kind: &str, q: &str) -> Option<i64> {
    let file = kind == "File";
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if file && !s.is_empty() => (s, fold(e)),
        _ => (name, String::new()),
    };
    let (full, short) = (fold(name), fold(stem));
    let size = q.chars().count();
    let program = matches!(kind, "App" | "Game");
    let whole = match q == full || q == short {
        true if program => 160,
        true => 140,
        _ => 0,
    };
    if file && !everyday(&ext) {
        return (q == full && !ext.is_empty()).then_some(110);
    }
    if !program && size < 2 {
        return None;
    }
    let parts = words(stem);
    let initials: String = parts.iter().filter_map(|w| w.chars().next()).collect();
    let compact: String = parts.concat();
    let tight: String = q.chars().filter(|c| c.is_alphanumeric()).collect();
    if tight.is_empty() {
        return None;
    }
    let named = matches!(kind, "App" | "Game" | "Shortcut" | "Folder");
    let mut total = 0;
    let mut real = false;
    let tokens: Vec<_> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    for t in &tokens {
        let n = t.chars().count();
        let by_name = if parts.iter().any(|w| w == t) {
            100
        } else if parts.iter().any(|w| w.starts_with(t)) {
            84
        } else if program && n >= 4 && parts.iter().any(|w| w.contains(t)) {
            48
        } else if named && (program || n >= 5) && parts.iter().any(|w| typo(w, t)) {
            56
        } else {
            0
        };
        if by_name > 0 {
            real = true;
            total += by_name
        } else if is_type(kind, &ext, t) {
            total += 70
        } else {
            total = -1;
            break;
        }
    }
    let by_words = if total > 0 && (real || file && tokens.len() == 1) {
        total / tokens.len() as i64
    } else {
        0
    };
    let joined = if compact == tight {
        if program {
            150
        } else {
            136
        }
    } else if program
        && full
            .strip_prefix(q)
            .is_some_and(|r| !r.starts_with(char::is_alphanumeric))
    {
        146
    } else if full.starts_with(q) || size >= 3 && compact.starts_with(&tight) {
        122
    } else if program && size >= 2 && initials == tight {
        118
    } else if named && size >= 5 && typo(&compact, &tight) {
        62
    } else {
        0
    };
    let best = whole.max(joined).max(by_words);
    (best > 0).then(|| {
        best + if real || best > 70 {
            (16 * size as i64 / full.chars().count().max(1) as i64).min(16)
        } else {
            0
        } + match kind {
            "Game" => 28,
            "App" => 24,
            "Shortcut" => 10,
            "Folder" => 8,
            _ => 0,
        }
    })
}
fn extra(name: &str, q: &str) -> bool {
    let n = fold(name);
    [
        "uninstall",
        "avinstall",
        "readme",
        "help",
        "manual",
        "documentation",
        "release notes",
        "website",
        "license",
        "safe mode",
        "changelog",
    ]
    .iter()
    .any(|w| n.contains(w) && !q.contains(&w[..4]))
}
/// Best entries first. Weak matches drop out once there is a strong one.
pub fn rank<'a>(
    files: &'a [Entry],
    library: &[Item],
    counts: &HashMap<String, u64>,
    q: &str,
) -> Vec<(i64, &'a Entry)> {
    let day = 86_400_000;
    let time = now();
    let mut found: Vec<_> = files
        .iter()
        .filter_map(|f| {
            // Package names keep the English title of apps that Windows translates.
            let package = f
                .path
                .strip_prefix(r"shell:AppsFolder\")
                .and_then(|p| p.split('_').next()?.rsplit('.').next());
            let mut s = score(&f.name, &f.kind, q)
                .max(package.and_then(|p| score(p, "App", q)).map(|s| s - 12))?;
            if f.kind == "App" && extra(&f.name, q) {
                s -= 60
            }
            if f.kind != "App" {
                s -= 5 * f.depth as i64;
                s += match time - f.changed {
                    n if n < 7 * day => 8,
                    n if n < 60 * day => 4,
                    _ => 0,
                };
            }
            s += 4 * counts.get(&f.key).copied().unwrap_or(0).min(10) as i64;
            Some((s, f))
        })
        .collect();
    found.sort_by_key(|(s, f)| {
        (
            std::cmp::Reverse(*s),
            std::cmp::Reverse(f.changed),
            f.name.len(),
        )
    });
    let best = found.first().map_or(0, |f| f.0);
    let mut seen = std::collections::HashSet::new();
    for i in library.iter().filter(|i| i.installed) {
        seen.insert(fold(&i.name));
    }
    let known: std::collections::HashSet<_> =
        library.iter().map(|i| i.target.to_lowercase()).collect();
    let mut copies: HashMap<String, u8> = HashMap::new();
    let (mut apps, mut rest) = (0, 0);
    found.retain(|(s, f)| {
        if *s < 60 || best >= 120 && *s < best - 62 || known.contains(&f.path.to_lowercase()) {
            return false;
        }
        // The same program often has several Start menu entries and a desktop shortcut.
        if matches!(f.kind.as_str(), "App" | "Shortcut") && !seen.insert(fold(&f.name)) {
            return false;
        }
        // Two copies are a choice. Twenty are clutter.
        let same = copies.entry(fold(&f.name)).or_default();
        *same += 1;
        if *same > 2 {
            return false;
        }
        let n = if f.kind == "App" {
            &mut apps
        } else {
            &mut rest
        };
        *n += 1;
        *n <= if f.kind == "App" { 6 } else { 8 }
    });
    found
}
pub fn library(l: &Library, q: &str) -> Vec<Value> {
    l.items
        .iter()
        .filter_map(|i| {
            let kind = if i.kind == "Game" { "Game" } else { &i.kind };
            let group = l
                .groups
                .iter()
                .filter(|g| i.groups.contains(&g.id))
                .any(|g| fold(&g.name).starts_with(q));
            let s = score(&i.name, kind, q).or_else(|| {
                (q.len() >= 3 && (group || fold(&i.provider).starts_with(q))).then_some(70)
            })?;
            Some(json!({"id":i.id,"score":s + 6 + i.uses.min(14) as i64 * 2
                + if i.favorite { 6 } else { 0 } - if i.installed { 0 } else { 40 }}))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn e(name: &str, kind: &str) -> Entry {
        entry(format!(r"C:\{name}\{kind}"), name.into(), kind)
    }
    fn top(files: &[Entry], q: &str) -> Vec<String> {
        rank(files, &[], &HashMap::new(), &fold(q))
            .iter()
            .map(|f| f.1.name.clone())
            .collect()
    }
    #[test]
    fn relevant_results_only() {
        let files = [
            e("Discord", "App"),
            e("Uninstall Discord", "App"),
            e("Discord", "Shortcut"),
            e("Visual Studio Code", "App"),
            e("Paint", "App"),
            e("Budget 2026.xlsx", "File"),
            e("budget-notes.md", "File"),
            e("Lösenord.md", "File"),
            e("cat-photo.png", "File"),
            e("discord_voice.node", "File"),
            e("repainting.json", "File"),
            e("concatenate.pdf", "File"),
            e("Holiday Photos", "Folder"),
            e("video.h", "File"),
            e("Minecraft", "Folder"),
            e("Minecraft Launcher", "App"),
            entry(
                r"shell:AppsFolder\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App".into(),
                "Anteckningar".into(),
                "App",
            ),
        ];
        assert_eq!(top(&files, "discord")[0], "Discord");
        assert!(!top(&files, "disc").iter().any(|n| n.contains(".node")));
        assert_eq!(top(&files, "dicsord")[0], "Discord");
        assert_eq!(top(&files, "vsc"), ["Visual Studio Code"]);
        assert_eq!(top(&files, "code studio"), ["Visual Studio Code"]);
        assert_eq!(top(&files, "paint"), ["Paint"]);
        assert_eq!(top(&files, "cat"), ["cat-photo.png"]);
        assert_eq!(top(&files, "cat image"), ["cat-photo.png"]);
        assert_eq!(top(&files, "budget xlsx"), ["Budget 2026.xlsx"]);
        assert_eq!(top(&files, "losenord"), ["Lösenord.md"]);
        assert_eq!(top(&files, "holiday"), ["Holiday Photos"]);
        assert_eq!(top(&files, "repainting.json"), ["repainting.json"]);
        assert!(top(&files, "video").is_empty());
        assert_eq!(top(&files, "minecraft")[0], "Minecraft Launcher");
        assert_eq!(top(&files, "notepad"), ["Anteckningar"]);
        assert!(top(&files, "zzqx").is_empty());
        assert!(top(&files, "e").is_empty());
    }
    #[test]
    fn projects_stay_folders() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("square-index-{}", uuid()));
        std::fs::create_dir_all(dir.join("App/src"))?;
        std::fs::create_dir_all(dir.join("Trip"))?;
        std::fs::create_dir_all(dir.join("Profile"))?;
        for f in [
            "App/package.json",
            "App/src/index.html",
            "Trip/plan.pdf",
            "debug.log",
            "Profile/a",
            "Profile/b.db",
            "Profile/c.h",
            "Profile/d.txt",
        ] {
            std::fs::write(dir.join(f), "x")?;
        }
        let mut out = vec![];
        walk(&dir, 0, 100, false, &mut out);
        let mut names: Vec<_> = out.iter().map(|e| e.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["App", "Profile", "Trip", "plan.pdf"]);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
