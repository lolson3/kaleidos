//! View preferences only. Never open or modify a vault path here.
use crate::spatial::layout::Layout;
use std::{collections::BTreeMap, fs, io, path::PathBuf};

#[derive(Default)]
pub struct Store {
    file: Option<PathBuf>,
    views: BTreeMap<String, Layout>,
}
impl Store {
    pub fn open(dir: Option<PathBuf>, vault: Option<&str>) -> io::Result<Self> {
        let Some(id) = vault
            .filter(|s| s.len() == 36 && s.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-'))
        else {
            return Ok(Self::default());
        };
        let Some(dir) = dir else {
            return Ok(Self::default());
        };
        let file = dir.join(format!("views-v1-{id}.json"));
        let views = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e),
        };
        Ok(Self {
            file: Some(file),
            views,
        })
    }
    pub fn view(&mut self, key: &str) -> &mut Layout {
        self.views.entry(key.to_owned()).or_default()
    }
    pub fn save(&self) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let mut tracked = self.views.clone();
        tracked.retain(|key, _| !key.contains("file:"));
        for placements in tracked.values_mut() {
            placements.retain(|id, _| !id.starts_with("file:"));
        }
        fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec(&tracked)?)?;
        fs::rename(tmp, file)
    }
}

#[test]
fn view_round_trip() {
    use crate::spatial::layout::Placement;
    let dir = std::env::temp_dir().join(format!(
        "kaleidos-views-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let vault = "00000000-0000-0000-0000-000000000001";
    let open = || Store::open(Some(dir.clone()), Some(vault)).unwrap();
    let mut s = open();
    let p = Placement {
        center: [-55., 93.],
        pinned: true,
    };
    for id in ["tracked", "file:note.md"] {
        s.view("top").insert(id.into(), p);
    }
    s.save().unwrap();
    s.save().unwrap();
    let mut restored = open();
    assert_eq!(restored.view("top").len(), 1);
    assert_eq!(restored.view("top")["tracked"], p);
    assert!(restored.view("other").is_empty());
    fs::remove_file(restored.file.unwrap()).unwrap();
    fs::remove_dir(dir).unwrap();
}
