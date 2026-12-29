//! Round-trip Win32 memory handles without opening the real clipboard.
use super::*;
use std::ffi::c_void;
extern "C" {
    fn test_transfer(
        kind: i32,
        src: *const u8,
        n: usize,
        receive: extern "C" fn(i32, *const u8, usize, *mut c_void),
        ctx: *mut c_void,
    ) -> i32;
}
fn transfer(k: i32, bytes: &[u8]) -> Buffer {
    let mut out = Buffer::default();
    let status = unsafe {
        test_transfer(
            k,
            bytes.as_ptr(),
            bytes.len(),
            receive,
            (&mut out as *mut Buffer).cast(),
        )
    };
    assert_eq!(status, 1);
    out
}
#[test]
fn native_formats_and_disk_restart() -> Result<()> {
    let path = std::env::temp_dir().join(format!("square-{}.db", uuid()));
    let text = |s: &str| {
        s.encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>()
    };
    let sample = text("Square test — Ω 🎮");
    let paths = text(&format!(
        "{}\0{}\0\0",
        std::env::current_dir()?.display(),
        std::env::current_exe()?.display()
    ));
    let png = include_bytes!("../icons/32x32.png");
    {
        let mut vault = Vault::open(rusqlite::Connection::open(&path)?)?;
        for (kind, input) in [(3, &sample[..]), (0, &paths[..]), (1, &png[..])] {
            let (k, bytes) = transfer(kind, input);
            assert_eq!(&bytes[..input.len()], input);
            store_clip(&mut vault, info(k, &bytes)?, &bytes)?;
        }
    }
    {
        let st = State(
            Mutex::new(Vault::open(rusqlite::Connection::open(&path)?)?),
            0,
        );
        let entries = list(&*st.lock()?, 0)?;
        assert_eq!(entries.len(), 3);
        for entry in entries {
            let (k, data) = payload(&st, entry.id)?;
            let (kind, bytes) = transfer(k, &data);
            assert_eq!(info(kind, &bytes)?.text, entry.info.text);
        }
    }
    std::fs::remove_file(path)?;
    Ok(())
}
