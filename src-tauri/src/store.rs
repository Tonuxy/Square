use super::*;
use rusqlite::{params, Connection, OptionalExtension};
use serde::de::DeserializeOwned;
use std::sync::Mutex;

extern "C" {
    fn profile_key(key: *mut u8, blob: *mut u8, len: i32) -> i32;
    fn seal(key: *const u8, src: *const u8, len: usize, dest: *mut u8) -> bool;
    fn unseal(key: *const u8, src: *const u8, len: usize, dest: *mut u8) -> bool;
}
pub struct Vault {
    pub db: Connection,
    key: [u8; 32],
    pub library: Library,
    pub session: i64,
}
impl Drop for Vault {
    fn drop(&mut self) {
        for b in &mut self.key {
            unsafe { std::ptr::write_volatile(b, 0) }
        }
    }
}
impl Vault {
    pub fn open(db: Connection) -> Result<Self> {
        db.execute_batch("PRAGMA secure_delete=ON; PRAGMA synchronous=FULL; PRAGMA cache_size=-1500;
 CREATE TABLE IF NOT EXISTS meta(id TEXT PRIMARY KEY,data BLOB NOT NULL);
 CREATE TABLE IF NOT EXISTS art(id TEXT PRIMARY KEY,data BLOB NOT NULL);
 CREATE TABLE IF NOT EXISTS clips(id INTEGER PRIMARY KEY AUTOINCREMENT,session INTEGER NOT NULL,created INTEGER NOT NULL,info BLOB NOT NULL,data BLOB NOT NULL);")?;
        let mut key = [0; 32];
        let blob: Option<Vec<u8>> = db
            .query_row("SELECT data FROM meta WHERE id='key'", [], |r| r.get(0))
            .optional()?;
        if let Some(mut blob) = blob {
            ensure!(
                !blob.is_empty()
                    && blob.len() <= 4096
                    && unsafe {
                        profile_key(key.as_mut_ptr(), blob.as_mut_ptr(), blob.len() as i32)
                    } == 32,
                "Unable to unlock this profile. Use the original Windows account."
            );
        } else {
            ensure!(
                db.query_row(
                    "SELECT (SELECT COUNT(*) FROM meta)+(SELECT COUNT(*) FROM clips)",
                    [],
                    |r| r.get::<_, i64>(0)
                )? == 0,
                "Profile key is missing"
            );
            let mut buf = [0; 4096];
            let len = unsafe { profile_key(key.as_mut_ptr(), buf.as_mut_ptr(), 0) };
            ensure!(len > 0, "Windows could not create the profile key");
            db.execute("INSERT INTO meta VALUES('key',?1)", [&buf[..len as usize]])?;
        }
        let boot_key = r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters";
        let session = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(boot_key)
            .and_then(|k| k.get_value::<u32, _>("BootId"))
            .map(i64::from)
            .unwrap_or_else(|_| {
                #[link(name = "kernel32")]
                extern "system" {
                    fn GetTickCount64() -> u64;
                }
                // An estimated boot minute keeps application restarts together
                // on PCs where the boot counter is unavailable.
                -(now() - unsafe { GetTickCount64() } as i64 + 30000) / 60000
            });
        let mut vault = Self {
            db,
            key,
            session,
            library: Library::default(),
        };
        if let Some(data) = vault
            .db
            .query_row("SELECT data FROM meta WHERE id='library'", [], |r| {
                r.get::<_, Vec<u8>>(0)
            })
            .optional()?
        {
            vault.library = vault.read(&data)?;
            if vault
                .library
                .settings
                .accent
                .eq_ignore_ascii_case("#70e6c1")
            {
                vault.library.settings.accent = "#9bb9a8".into();
            }
            for item in &mut vault.library.items {
                if item.kind == "Game"
                    && item.key.is_empty()
                    && matches!(extension(Path::new(&item.target)).as_str(), "lnk" | "url")
                {
                    item.provider = "Shortcut".into();
                }
            }
        }
        Ok(vault)
    }
    pub fn encode(&self, src: &[u8]) -> Result<Vec<u8>> {
        let mut out = vec![0; src.len() + 93];
        ensure!(
            unsafe { seal(self.key.as_ptr(), src.as_ptr(), src.len(), out.as_mut_ptr()) },
            "Failed to protect data"
        );
        Ok(out)
    }
    pub fn decode(&self, src: &[u8]) -> Result<Vec<u8>> {
        ensure!(src.len() >= 93, "Truncated record");
        let mut out = vec![0; src.len() - 93];
        ensure!(
            unsafe { unseal(self.key.as_ptr(), src.as_ptr(), src.len(), out.as_mut_ptr()) },
            "Record failed authentication"
        );
        Ok(out)
    }
    pub fn read<T: DeserializeOwned>(&self, data: &[u8]) -> Result<T> {
        Ok(serde_json::from_slice(&self.decode(data)?)?)
    }
    pub fn update(&mut self, f: impl FnOnce(&mut Library) -> Result<()>) -> Result<Library> {
        let mut copy = self.library.clone();
        f(&mut copy)?;
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES('library',?1)",
            [self.encode(&serde_json::to_vec(&copy)?)?],
        )?;
        self.library = copy.clone();
        Ok(copy)
    }
    pub fn get_doc(&self, id: &str) -> Result<Value> {
        let data = self
            .db
            .query_row("SELECT data FROM meta WHERE id=?", [id], |r| {
                r.get::<_, Vec<u8>>(0)
            })
            .optional()?;
        match data {
            Some(b) => self.read(&b),
            None => Ok(Value::Null),
        }
    }
    pub fn put_doc(&self, id: &str, value: &Value) -> Result<()> {
        let bytes = serde_json::to_vec(value)?;
        ensure!(bytes.len() <= 12 * 1024 * 1024, "Entry too large");
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES(?,?)",
            params![id, self.encode(&bytes)?],
        )?;
        Ok(())
    }
    pub fn party_session(&self) -> Result<Value> {
        self.get_doc("party.auth")
    }
    pub fn set_party_session(&self, session: &Value) -> Result<()> {
        if session.is_null() {
            self.db
                .execute("DELETE FROM meta WHERE id='party.auth'", [])?;
            return Ok(());
        }
        ensure!(
            session["uid"].is_string()
                && session["stsTokenManager"]["refreshToken"].is_string()
                && session.get("password").is_none()
                && serde_json::to_vec(session)?.len() < 131072,
            "Invalid Party session"
        );
        self.put_doc("party.auth", session)
    }
    pub fn set_art(&self, id: &str, art: &str) -> Result<()> {
        self.db.execute(
            "INSERT OR REPLACE INTO art VALUES(?1,?2)",
            params![id, self.encode(art.as_bytes())?],
        )?;
        Ok(())
    }
    pub fn art(&self, id: &str) -> Result<Option<String>> {
        let v = self
            .db
            .query_row("SELECT data FROM art WHERE id=?1", [id], |r| {
                r.get::<_, Vec<u8>>(0)
            })
            .optional()?;
        v.map(|b| Ok(String::from_utf8(self.decode(&b)?)?))
            .transpose()
    }
}
pub struct State(pub Mutex<Vault>, pub isize);
impl State {
    pub fn lock(&self) -> Result<std::sync::MutexGuard<'_, Vault>> {
        self.0.lock().map_err(|_| anyhow!("Profile is locked"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn party_session_restart_and_logout() -> Result<()> {
        let mut v = Vault::open(Connection::open_in_memory()?)?;
        let session =
            json!({"uid":"sample","stsTokenManager":{"refreshToken":"synthetic-session-only"}});
        v.set_party_session(&session)?;
        let bytes: Vec<u8> =
            v.db.query_row("SELECT data FROM meta WHERE id='party.auth'", [], |r| {
                r.get(0)
            })?;
        assert!(!String::from_utf8_lossy(&bytes).contains("synthetic-session-only"));
        let db = std::mem::replace(&mut v.db, Connection::open_in_memory()?);
        let reopened = Vault::open(db)?;
        assert_eq!(reopened.party_session()?, session);
        reopened.set_party_session(&Value::Null)?;
        assert_eq!(reopened.party_session()?, Value::Null);
        Ok(())
    }
    #[test]
    fn roundtrip() -> Result<()> {
        let mut v = Vault::open(Connection::open_in_memory()?)?;
        let sample = "private Ω 🎮".as_bytes();
        let mut a = v.encode(sample)?;
        assert_ne!(a, v.encode(sample)?);
        assert_eq!(&a[..4], b"FRN1");
        assert!(!a.windows(sample.len()).any(|x| x == sample));
        assert_eq!(v.decode(&a)?, sample);
        for i in [6, 7, 10, 57, 61, 93] {
            a[i] ^= 1;
            assert!(v.decode(&a).is_err());
            a[i] ^= 1;
        }
        v.update(|l| {
            l.settings.record = true;
            Ok(())
        })?;
        let db = std::mem::replace(&mut v.db, Connection::open_in_memory()?);
        let new = Vault::open(db)?;
        assert!(new.library.settings.record);
        assert_eq!(new.decode(&a)?, sample);
        Ok(())
    }
}
