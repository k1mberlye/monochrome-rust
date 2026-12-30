use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedTrack {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub duration_seconds: u64,
    pub artwork: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct LibraryFile {
    favorites: Vec<SavedTrack>,
    queue: Vec<SavedTrack>,
    history: Vec<SavedTrack>,
}

pub struct Library {
    path: PathBuf,
    data: LibraryFile,
}

impl Library {
    pub fn load() -> Self {
        let root = std::env::var_os("APPDATA").map(PathBuf::from)
            .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(std::env::temp_dir);
        let dir = root.join("Monochrome");
        let path = dir.join("library.json");
        let data = fs::read(&path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        Self { path, data }
    }

    fn persist(&self) -> Result<(), String> {
        let dir = self.path.parent().ok_or("Invalid library path")?;
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec_pretty(&self.data).map_err(|e| e.to_string())?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, bytes).map_err(|e| e.to_string())?;
        fs::rename(temp, &self.path).map_err(|e| e.to_string())
    }

    pub fn favorites(&self) -> &[SavedTrack] { &self.data.favorites }
    pub fn queue(&self) -> &[SavedTrack] { &self.data.queue }

    pub fn toggle_favorite(&mut self, track: SavedTrack) -> Result<bool, String> {
        if let Some(index) = self.data.favorites.iter().position(|item| item.id == track.id) {
            self.data.favorites.remove(index);
            self.persist()?;
            Ok(false)
        } else {
            self.data.favorites.push(track);
            self.persist()?;
            Ok(true)
        }
    }

    pub fn enqueue(&mut self, track: SavedTrack) -> Result<(), String> {
        if !self.data.queue.iter().any(|item| item.id == track.id) { self.data.queue.push(track); }
        self.persist()
    }

    pub fn remove_queue(&mut self, id: &str) -> Result<(), String> {
        self.data.queue.retain(|item| item.id != id);
        self.persist()
    }

    pub fn clear_queue(&mut self) -> Result<(), String> {
        self.data.queue.clear();
        self.persist()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_track_round_trips_json() {
        let track = SavedTrack { id: "t1".into(), title: "Test".into(), artists: "Artist".into(), album: String::new(), duration_seconds: 90, artwork: None };
        let encoded = serde_json::to_string(&track).unwrap();
        let decoded: SavedTrack = serde_json::from_str(&encoded).unwrap();
        assert_eq!(track, decoded);
    }
}
