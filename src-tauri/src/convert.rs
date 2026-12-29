use super::*;
use std::{
    io::{BufRead, BufReader},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};
#[derive(Default)]
pub struct Jobs {
    input: Mutex<Option<PathBuf>>,
    output: Mutex<Option<PathBuf>>,
    pub busy: AtomicBool,
}
extern "C" {
    fn pick_shortcut(start: *const u16, result: *mut u16) -> bool;
}
pub fn shortcut(desktop: &Path) -> Option<PathBuf> {
    let mut buf = vec![0; 32768];
    let start: Vec<_> = desktop
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect();
    if unsafe { pick_shortcut(start.as_ptr(), buf.as_mut_ptr()) } {
        Some(String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0)?]).into())
    } else {
        None
    }
}
pub fn handle(app: &tauri::AppHandle, op: &str, a: &Value, desktop: &Path) -> Result<Value> {
    let jobs = app.state::<Jobs>();
    if op == "revealConversion" {
        let path = jobs
            .output
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| anyhow!("No output yet"))?;
        games::shell(&path.to_string_lossy(), None)?;
        return Ok(Value::Null);
    }
    ensure!(
        !jobs.busy.swap(true, Ordering::AcqRel),
        "A conversion is already running"
    );
    struct Guard<'a>(&'a AtomicBool);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release)
        }
    }
    let _guard = Guard(&jobs.busy);
    if op == "pickConvert" {
        let dialog = rfd::FileDialog::new().set_directory(desktop);
        let input = match a["mode"].as_str() {
            Some("drop") => {
                ensure!(
                    a["paths"].as_array().is_some_and(|p| p.len() == 1),
                    "Choose one file or world at a time"
                );
                a["paths"][0].as_str().map(PathBuf::from)
            }
            Some("world") => dialog
                .set_title("Choose a Minecraft world containing level.dat")
                .pick_folder(),
            _ => dialog.set_title("Select a file to convert").pick_file(),
        };
        let Some(path) = input else {
            return Ok(Value::Null);
        };
        ensure!(
            path.is_absolute() && path.exists(),
            "Choose a local file or world"
        );
        let mut ext = extension(&path);
        if path.is_dir() {
            ensure!(
                path.join("level.dat").is_file(),
                "Select a world folder containing level.dat"
            );
            ext = if path.join("db").is_dir() {
                "bedrock"
            } else {
                "java"
            }
            .into();
        }
        let result =
            json!({"name":path.file_name().unwrap_or_default().to_string_lossy(),"ext":ext});
        *jobs.input.lock().unwrap() = Some(path);
        return Ok(result);
    }
    let input = jobs
        .input
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| anyhow!("Select a file"))?;
    let format = a["format"].as_str().unwrap_or("");
    ensure!(
        !format.is_empty()
            && format.len() < 40
            && format
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_'),
        "Invalid format"
    );
    let tools = std::env::current_exe()?.parent().unwrap().join("tools");
    ensure!(
        tools.join("convert.py").is_file(),
        "Keep Square.exe next to its tools folder"
    );
    let root = app.path().download_dir()?.join("Square conversions");
    if input.is_dir() {
        let mut parent = root.as_path();
        while !parent.exists() {
            parent = parent
                .parent()
                .ok_or_else(|| anyhow!("Downloads unavailable"))?
        }
        ensure!(
            !parent.canonicalize()?.starts_with(input.canonicalize()?),
            "Choose a world outside the output directory"
        );
    }
    std::fs::create_dir_all(&root)?;
    let folder = root.join(format!(
        "{}-{}",
        file_name(&input).chars().take(55).collect::<String>(),
        &uuid()[..8]
    ));
    std::fs::create_dir(&folder)?;
    let mut child = Command::new(tools.join("bin/python.exe"))
        .args(["-I", "-B", "-u"])
        .arg(tools.join("convert.py"))
        .arg(&input)
        .arg(format)
        .arg(&folder)
        .current_dir(&tools)
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| anyhow!("Python 3.12 is required"))?;
    let mut error = String::new();
    for line in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if let Ok(n) = line.parse::<u8>() {
            let _ = app.emit("convert-progress", n);
        }
        if let Some(msg) = line.strip_prefix("ERROR ") {
            error = msg.to_string()
        }
    }
    if !child.wait()?.success() {
        let _ = std::fs::remove_dir(&folder);
        return Err(anyhow!(
            "{}",
            if error.is_empty() {
                "Conversion failed. Check your input and tools folder."
            } else {
                &error
            }
        ));
    }
    *jobs.output.lock().unwrap() = Some(folder.clone());
    Ok(json!(folder))
}
