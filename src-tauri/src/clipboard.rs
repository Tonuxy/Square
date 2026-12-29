use super::*;
use image::{
    codecs::{bmp::BmpDecoder, png::PngDecoder},
    DynamicImage, ImageDecoder, ImageFormat,
};
use rusqlite::params;
use std::io::Cursor;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{sync_channel, SyncSender},
    OnceLock,
};

type Buffer = (i32, Vec<u8>);
extern "C" {
    fn subscribe(hwnd: isize, callback: extern "C" fn()) -> bool;
    fn capture(
        hwnd: isize,
        receive: extern "C" fn(i32, *const u8, usize, *mut std::ffi::c_void),
        ctx: *mut std::ffi::c_void,
    ) -> i32;
    fn restore(hwnd: isize, kind: i32, src: *const u8, n: usize) -> bool;
}
static SIGNAL: OnceLock<SyncSender<()>> = OnceLock::new();
pub static ENABLED: AtomicBool = AtomicBool::new(false);
extern "C" fn notify() {
    if ENABLED.load(Ordering::Acquire) {
        if let Some(tx) = SIGNAL.get() {
            let _ = tx.try_send(());
        }
    }
}
extern "C" fn receive(k: i32, src: *const u8, n: usize, ctx: *mut std::ffi::c_void) {
    unsafe { *ctx.cast::<Buffer>() = (k, std::slice::from_raw_parts(src, n).to_vec()) }
}
#[derive(Serialize, Deserialize)]
pub struct Info {
    kind: i32,
    text: String,
    preview: String,
}
#[derive(Serialize)]
pub struct Clip {
    id: i64,
    session: i64,
    created: i64,
    info: Info,
}
fn image_data(k: i32, bytes: &[u8]) -> Result<DynamicImage> {
    fn read(mut dec: impl ImageDecoder) -> Result<DynamicImage> {
        ensure!(
            dec.total_bytes() <= 64 * 1024 * 1024,
            "Image is too large for history"
        );
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(64 * 1024 * 1024);
        dec.set_limits(limits)?;
        Ok(DynamicImage::from_decoder(dec)?)
    }
    let c = Cursor::new(bytes);
    if k == 1 {
        read(PngDecoder::new(c)?)
    } else {
        // V4/V5 bitfield masks are included inside the header. Give the
        // decoder an explicit pixel offset for these packed Windows DIBs.
        if bytes.len() >= 108 && matches!(bytes[0], 108 | 124) && bytes[16] == 3 {
            let mut file = vec![0; 14];
            file[..2].copy_from_slice(b"BM");
            file[2..6].copy_from_slice(&(bytes.len() as u32 + 14).to_le_bytes());
            file[10..14].copy_from_slice(&(bytes[0] as u32 + 14).to_le_bytes());
            file.extend_from_slice(bytes);
            read(BmpDecoder::new(Cursor::new(file))?)
        } else {
            read(BmpDecoder::new_without_file_header(c)?)
        }
    }
}
fn strings(bytes: &[u8]) -> String {
    char::decode_utf16(
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes([p[0], p[1]])),
    )
    .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
    .collect()
}
fn info(kind: i32, bytes: &[u8]) -> Result<Info> {
    let mut preview = String::new();
    let text = match kind {
        0 => strings(bytes).trim_end_matches('\0').replace('\0', "\n"),
        1 | 2 => {
            let img = image_data(kind, bytes)?;
            let label = format!("{} × {} px", img.width(), img.height());
            preview = games::thumbnail(img, 160)?;
            label
        }
        _ => strings(&bytes[..bytes.len().min(8192)]),
    };
    Ok(Info {
        kind,
        text,
        preview,
    })
}
fn store_clip(v: &mut store::Vault, info: Info, data: &[u8]) -> Result<()> {
    let metadata = v.encode(&serde_json::to_vec(&info)?)?;
    let body = v.encode(data)?;
    let tx = v.db.transaction()?;
    tx.execute(
        "INSERT INTO clips(session,created,info,data) VALUES(?,?,?,?)",
        params![v.session, now(), metadata, body],
    )?;
    tx.execute("DELETE FROM clips WHERE id IN (SELECT id FROM clips ORDER BY id DESC LIMIT -1 OFFSET 1000)",[])?;
    tx.execute("DELETE FROM clips WHERE id IN (SELECT id FROM (SELECT id,SUM(length(data)+length(info)) OVER (ORDER BY id DESC) AS bytes FROM clips) WHERE bytes>536870912)",[])?;
    tx.commit()?;
    Ok(())
}
fn save(st: &State) -> Result<bool> {
    let mut buf = Buffer::default();
    let status = unsafe { capture(st.1, receive, (&mut buf as *mut Buffer).cast()) };
    ensure!(status >= 0, "Copy exceeds the history size limit");
    if buf.1.is_empty() {
        return Ok(false);
    }
    let entry = info(buf.0, &buf.1)?;
    let mut v = st.lock()?;
    if !v.library.settings.record {
        return Ok(false);
    }
    store_clip(&mut v, entry, &buf.1)?;
    Ok(true)
}
pub fn listen(app: tauri::AppHandle, h: isize) -> Result<()> {
    let (tx, rx) = sync_channel(1);
    let _ = SIGNAL.set(tx);
    ensure!(
        unsafe { subscribe(h, notify) },
        "Windows clipboard notifications unavailable"
    );
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            if !ENABLED.load(Ordering::Acquire) {
                continue;
            }
            match save(&app.state::<State>()) {
                Ok(true) => {
                    let _ = app.emit("clip-change", ());
                }
                Err(e) => {
                    let _ = app.emit("issue", format!("Clipboard item skipped. {e}"));
                }
                _ => {}
            }
        }
    });
    Ok(())
}
pub fn list(v: &store::Vault, offset: usize) -> Result<Vec<Clip>> {
    let mut q = v
        .db
        .prepare("SELECT id,session,created,info FROM clips ORDER BY id DESC LIMIT 50 OFFSET ?")?;
    let mut rows = q.query([offset])?;
    let mut result = vec![];
    while let Some(row) = rows.next()? {
        result.push(Clip {
            id: row.get(0)?,
            session: row.get(1)?,
            created: row.get(2)?,
            info: v.read(&row.get::<_, Vec<u8>>(3)?)?,
        });
    }
    Ok(result)
}
fn payload(st: &State, id: i64) -> Result<Buffer> {
    let (mut k, mut b) = {
        let v = st.lock()?;
        let (info, data): (Vec<u8>, Vec<u8>) =
            v.db.query_row("SELECT info,data FROM clips WHERE id=?", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
        (v.read::<Info>(&info)?.kind, v.decode(&data)?)
    };
    if k == 0 {
        ensure!(
            strings(&b)
                .split('\0')
                .filter(|s| !s.is_empty())
                .all(|s| Path::new(s).exists()),
            "One or more original files are missing."
        );
    }
    if k == 1 {
        let img = image_data(k, &b)?;
        let mut bmp = Cursor::new(Vec::new());
        img.write_to(&mut bmp, ImageFormat::Bmp)?;
        b = bmp.into_inner().split_off(14);
        k = 2;
    }
    Ok((k, b))
}
pub fn copy(st: &State, id: i64) -> Result<()> {
    let (k, b) = payload(st, id)?;
    ensure!(
        unsafe { restore(st.1, k, b.as_ptr(), b.len()) },
        "Clipboard busy. Try again."
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sessions() -> Result<()> {
        let mut v = store::Vault::open(rusqlite::Connection::open_in_memory()?)?;
        let txt = |s: &str| {
            s.encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>()
        };
        let text = txt("Ä 🦀");
        let paths = txt("C:\\foo\0D:\\bar\0\0");
        store_clip(&mut v, info(3, &text)?, &text)?;
        v.session += 1;
        store_clip(&mut v, info(0, &paths)?, &paths)?;
        let bytes = include_bytes!("../icons/32x32.png");
        store_clip(&mut v, info(1, bytes)?, bytes)?;
        let mut bmp = Cursor::new(Vec::new());
        image_data(1, bytes)?.write_to(&mut bmp, ImageFormat::Bmp)?;
        assert_eq!(info(2, &bmp.get_ref()[14..])?.text, "32 × 32 px");
        let rows = list(&v, 0)?;
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].info.text, "C:\\foo\nD:\\bar");
        assert_eq!(rows[2].info.text, "Ä 🦀");
        assert_ne!(rows[0].session, rows[2].session);
        Ok(())
    }
}

#[cfg(test)]
#[path = "clipboard_test.rs"]
mod isolated;
pub fn search(st: &State, q: &str) -> Result<Vec<Value>> {
    let mut hits = vec![];
    for offset in (0..1000).step_by(50) {
        let items = list(&*st.lock()?, offset)?;
        let last = items.len() < 50;
        for c in items {
            if c.info.text.to_lowercase().contains(q) {
                hits.push(json!({"id":c.id,"name":c.info.text.chars().take(96).collect::<String>(),"created":c.created}));
                if hits.len() >= 6 {
                    return Ok(hits);
                }
            }
        }
        if last {
            break;
        }
    }
    Ok(hits)
}
