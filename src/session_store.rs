use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Tab {
    pub url: String,
    pub title: String,
    pub pinned: bool,
    pub group: Option<u64>,
    pub muted: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Session {
    pub version: u32,
    pub active: usize,
    pub tabs: Vec<Tab>,
}

pub fn load(path: &Path) -> Option<Session> {
    let data = fs::read(path).ok()?;
    let session: Session = serde_json::from_slice(&data).ok()?;
    (session.version == 1 && !session.tabs.is_empty() && session.active < session.tabs.len())
        .then_some(session)
}

// Replace the complete snapshot only after the new file has been written.
pub fn save(path: &Path, session: &Session) -> io::Result<()> {
    let data = serde_json::to_vec(session).map_err(io::Error::other)?;
    let temp = path.with_extension(format!(
        "tmp-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(&data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_invalid_snapshot() {
        let dir =
            std::env::temp_dir().join(format!("navegador-session-test-{}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("session.json");
        let mut session = Session {
            version: 1,
            active: 1,
            tabs: vec![
                Tab {
                    url: "https://example.com/".into(),
                    title: "Uno".into(),
                    pinned: true,
                    group: None,
                    muted: false,
                },
                Tab {
                    url: "https://example.com/".into(),
                    title: "Dos".into(),
                    pinned: false,
                    group: Some(4),
                    muted: true,
                },
            ],
        };
        save(&path, &session).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.active, 1);
        assert_eq!(loaded.tabs[1].title, "Dos");
        assert!(loaded.tabs[1].muted);
        session.active = 0;
        save(&path, &session).unwrap();
        assert_eq!(load(&path).unwrap().active, 0);
        fs::write(&path, b"{").unwrap();
        assert!(load(&path).is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
