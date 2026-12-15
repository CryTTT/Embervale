//! A local snapshot contains only grid cells and their materials. Inventory,
//! collision and the return position are reconstructed from validated pieces.
use super::*;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const FORMAT: u8 = 1;
const MAX_FILE: u64 = 4 * 1024 * 1024;
const MAX_BLOCKS: usize = 44 * 44 * 17;
const MAX_EDITS: usize = 64;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    blocks: Vec<Block>,
}

#[derive(Default)]
pub(super) struct History {
    past: VecDeque<Vec<Block>>,
    future: Vec<Vec<Block>>,
}

#[derive(Default)]
pub(super) enum Storage {
    // Package captures and simulation checks must never open the user's file.
    #[default]
    Temporary,
    Local {
        path: PathBuf,
        last: Option<Vec<u8>>,
        failed: bool,
    },
    Protected,
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(Some(bytes))
}

fn put(path: &Path, last: &Option<Vec<u8>>, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    // A second copy of the game may have changed the build since we opened it.
    // Never silently overwrite that copy, or a file we failed to understand.
    if read(path)? != *last {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    // Close the complete snapshot before the same-directory replacement.
    // Let the OS flush its disk cache outside the input/render loop.
    let result = fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

impl Sandbox {
    fn decode(bytes: &[u8]) -> Option<Self> {
        let snapshot: Snapshot = serde_json::from_slice(bytes).ok()?;
        if snapshot.version != FORMAT || snapshot.blocks.len() > MAX_BLOCKS {
            return None;
        }
        let mut scene = Self::default();
        let mut occupied = HashSet::with_capacity(snapshot.blocks.len());
        for block in snapshot.blocks {
            let cell = block.cell;
            if !(-LIMIT..LIMIT).contains(&cell.x)
                || !(-LIMIT..LIMIT).contains(&cell.z)
                || !(MEADOW as i32..HEIGHT).contains(&cell.y)
                || block.kind as usize >= MATERIALS.len()
                || !occupied.insert(cell)
            {
                return None;
            }
            let center = block.deck().center();
            if islands()
                .iter()
                .any(|d| center.cmpge(d.min).all() && center.cmplt(d.max).all())
            {
                return None;
            }
            scene.blocks.push(block);
        }
        Some(scene)
    }
    fn load_file(path: PathBuf) -> Option<Self> {
        let last = read(&path).ok()?;
        let mut scene = match last.as_deref() {
            Some(bytes) => Self::decode(bytes)?,
            None => Self::default(),
        };
        scene.storage = Storage::Local {
            path,
            last,
            failed: false,
        };
        Some(scene)
    }
    pub fn open_local(&mut self) {
        // Returning from the main menu keeps undo and any unsaved edits.
        if !matches!(self.storage, Storage::Temporary) {
            return;
        }
        let path = std::env::var_os("LOCALAPPDATA")
            .map(|root| PathBuf::from(root).join("Embervale").join("creative.json"));
        if let Some(saved) = path.and_then(Self::load_file) {
            *self = saved;
            if !self.blocks.is_empty() {
                self.notice("Restored your local build");
            }
        } else {
            self.storage = Storage::Protected;
            self.notice("Save unavailable. This session stays in memory");
        }
    }
    pub fn save_status(&self) -> &'static str {
        match self.storage {
            Storage::Temporary => "Temporary build",
            Storage::Protected => "Save unavailable. Existing file preserved",
            Storage::Local { failed: true, .. } => "Could not save. Changes are in memory",
            Storage::Local { last: Some(_), .. } => "Saved on this PC",
            Storage::Local { .. } => "Autosave on this PC",
        }
    }
    pub(super) fn save_warning(&self) -> bool {
        matches!(
            self.storage,
            Storage::Protected | Storage::Local { failed: true, .. }
        )
    }
    pub(super) fn remember(&mut self) {
        if self.history.past.len() == MAX_EDITS {
            self.history.past.pop_front();
        }
        self.history.past.push_back(self.blocks.clone());
        self.history.future.clear();
    }
    pub(super) fn sync_build(&mut self, hero: &mut Hero) {
        hero.build_decks = self.decks();
        if let Storage::Local { path, last, failed } = &mut self.storage {
            let data = serde_json::to_vec(&Snapshot {
                version: FORMAT,
                blocks: self.blocks.clone(),
            })
            .expect("integer block coordinates always encode as JSON");
            *failed = put(path, last, &data).is_err();
            if !*failed {
                *last = Some(data);
            }
        }
    }
    pub fn edit_history(&mut self, hero: &mut Hero, redo: bool) {
        self.cancel_action();
        let target = if redo {
            self.history.future.last()
        } else {
            self.history.past.back()
        };
        let Some(target) = target else {
            self.notice(if redo {
                "Nothing to redo"
            } else {
                "Nothing to undo"
            });
            return;
        };
        if target.iter().any(|b| b.deck().intersects_body(hero.pos)) {
            self.notice("Step clear of the block and try again");
            return;
        }
        if redo {
            let next = self.history.future.pop().unwrap();
            self.history
                .past
                .push_back(std::mem::replace(&mut self.blocks, next));
        } else {
            let prev = self.history.past.pop_back().unwrap();
            self.history
                .future
                .push(std::mem::replace(&mut self.blocks, prev));
        }
        self.stock = STOCK;
        self.sync_build(hero);
        self.notice(if redo { "Edit redone" } else { "Edit undone" });
    }
    pub fn clear(&mut self, hero: &mut Hero) {
        self.confirm_clear = false;
        self.cancel_action();
        if self.blocks.is_empty() {
            self.notice("Build already empty");
            return;
        }
        self.remember();
        self.blocks.clear();
        self.stock = STOCK;
        self.sync_build(hero);
        self.notice("Build cleared. Press U to undo");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_build_loads_over_sixty_four_placed_blocks() {
        let blocks=(0..128usize)
            .map(|i|Block{
                cell:ivec3(-21+(i/16) as i32,9,(i%16) as i32-8),
                kind:(i%MATERIALS.len()) as u8,
            })
            .collect();
        let bytes=serde_json::to_vec(&Snapshot{version:FORMAT,blocks}).unwrap();
        let restored=Sandbox::decode(&bytes).expect("valid construction has no stock cap");
        assert_eq!(restored.blocks.len(),128);
        assert_eq!(restored.stock,STOCK);
    }

    #[test]
    fn creative_snapshot_reloads_the_crossing_and_protects_external_edits() {
        let dir = std::env::temp_dir().join(format!(
            "embervale-creative-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("creative.json");
        let mut b = Sandbox::load_file(path.clone()).unwrap();
        let mut h = Hero::new(1, String::new(), 0);
        b.spawn(&mut h);
        b.bridge_preview(&mut h);
        let mut restored = Sandbox::load_file(path.clone()).unwrap();
        assert_eq!(restored.blocks, b.blocks);
        assert_eq!(restored.stock, STOCK);
        restored.spawn(&mut h);
        assert_eq!(h.build_decks.len(), 11);
        b.clear(&mut h);
        assert_eq!(b.stock, STOCK);
        b.edit_history(&mut h, false);
        assert_eq!(b.blocks, restored.blocks);
        b.edit_history(&mut h, true);
        assert_eq!(Sandbox::load_file(path.clone()).unwrap().blocks.len(), 0);
        fs::write(&path, b"newer format").unwrap();
        assert!(Sandbox::load_file(path.clone()).is_none());
        b.edit_history(&mut h, false);
        assert!(b.save_warning());
        assert_eq!(fs::read(&path).unwrap(), b"newer format");
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn invalid_or_overdrawn_builds_do_not_load() {
        let first = Block {
            cell: ivec3(-10, 4, 2),
            kind: 2,
        };
        let cases = [
            vec![first, first],
            vec![Block {
                cell: IVec3::ZERO,
                ..first
            }],
            vec![Block {
                cell: ivec3(0, 2, 2),
                ..first
            }],
            vec![Block { kind: 3, ..first }],
            vec![Block {
                cell: ivec3(i32::MAX, 5, 0),
                ..first
            }],
            vec![first; MAX_BLOCKS + 1],
        ];
        for blocks in cases {
            let data = serde_json::to_vec(&Snapshot {
                version: FORMAT,
                blocks,
            })
            .unwrap();
            assert!(Sandbox::decode(&data).is_none());
        }
        assert!(Sandbox::decode(br#"{"version":99,"blocks":[]}"#).is_none());
    }

    #[test]
    fn undo_cannot_embed_player_and_branching_discards_redo() {
        let mut b = Sandbox::default();
        let mut h = Hero::new(1, String::new(), 0);
        b.spawn(&mut h);
        let hit = b.hit(&h);
        b.apply(&mut h, hit, Action::Place).unwrap();
        let pos = b.blocks[0].deck().top() - Vec3::Y;
        b.clear(&mut h);
        h.pos = pos;
        b.edit_history(&mut h, false);
        assert!(b.blocks.is_empty());
        b.spawn(&mut h);
        b.edit_history(&mut h, false);
        assert_eq!(b.blocks.len(), 1);
        b.edit_history(&mut h, false);
        b.selected = 0;
        b.apply(&mut h, hit, Action::Place).unwrap();
        b.edit_history(&mut h, true);
        assert_eq!(b.stock, STOCK);
        assert_eq!(b.blocks.len(), 1);
    }
}
