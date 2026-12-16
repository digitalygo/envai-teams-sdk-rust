use super::manifest::{unique_json, DefinitionPayload};
use super::{failure, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const ZERO_DATE: &str = "0001-01-01T00:00:00Z";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefinitionState {
    #[serde(rename = "type")]
    pub kind: String,
    pub local_key: String,
    pub remote_id: String,
    pub remote_name: String,
    pub desired_hash: String,
    pub last_applied: Option<DefinitionPayload>,
    pub remote_marker: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intended: Option<DefinitionPayload>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pending_action: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefinitionSnapshot {
    pub format_version: String,
    pub resources: BTreeMap<String, DefinitionState>,
    pub ready_hash: String,
    pub ready_at: String,
}

impl Default for DefinitionSnapshot {
    fn default() -> Self {
        Self {
            format_version: "1".into(),
            resources: BTreeMap::new(),
            ready_hash: String::new(),
            ready_at: ZERO_DATE.into(),
        }
    }
}

impl DefinitionSnapshot {
    pub fn invalidate(&mut self) {
        self.ready_hash.clear();
        self.ready_at = ZERO_DATE.into();
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.format_version != "1"
            || self.resources.iter().any(|(id, s)| {
                !matches!(s.kind.as_str(), "tool" | "agent" | "team")
                    || s.local_key.is_empty()
                    || id != &format!("{}:{}", s.kind, s.local_key)
                    || match s.status.as_str() {
                        "applied" | "drifted" | "conflicted" | "missing" => {
                            s.remote_name.is_empty()
                                || (s.kind != "tool" && s.remote_id.is_empty())
                                || s.last_applied.is_none()
                        }
                        "ambiguous" => {
                            !matches!(s.pending_action.as_str(), "create" | "update" | "delete")
                                || s.remote_name.is_empty()
                                || (s.pending_action != "delete" && s.intended.is_none())
                        }
                        _ => true,
                    }
            })
        {
            return Err(failure("invalid definition state"));
        }
        Ok(())
    }
}

pub trait DefinitionSession: Send {
    fn load(&self) -> Result<DefinitionSnapshot>;
    fn save(&mut self, snapshot: &DefinitionSnapshot) -> Result<()>;
}

pub trait DefinitionStore: Send + Sync {
    fn acquire(&self, scope: &str) -> Result<Box<dyn DefinitionSession + '_>>;
}

#[derive(Default)]
pub struct MemoryDefinitionStore {
    inner: Mutex<MemoryState>,
}

#[derive(Default)]
struct MemoryState {
    locked: BTreeSet<String>,
    snapshots: BTreeMap<String, DefinitionSnapshot>,
}

struct MemoryLease<'a> {
    store: &'a MemoryDefinitionStore,
    scope: String,
}

impl DefinitionStore for MemoryDefinitionStore {
    fn acquire(&self, scope: &str) -> Result<Box<dyn DefinitionSession + '_>> {
        if scope.is_empty() {
            return Err(failure("definition scope required"));
        }
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| failure("definition store poisoned"))?;
        if !inner.locked.insert(scope.into()) {
            return Err(failure("definition scope is already locked"));
        }
        Ok(Box::new(MemoryLease {
            store: self,
            scope: scope.into(),
        }))
    }
}

impl DefinitionSession for MemoryLease<'_> {
    fn load(&self) -> Result<DefinitionSnapshot> {
        let inner = self
            .store
            .inner
            .lock()
            .map_err(|_| failure("definition store poisoned"))?;
        Ok(inner
            .snapshots
            .get(&self.scope)
            .cloned()
            .unwrap_or_default())
    }

    fn save(&mut self, snapshot: &DefinitionSnapshot) -> Result<()> {
        snapshot.validate()?;
        let mut inner = self
            .store
            .inner
            .lock()
            .map_err(|_| failure("definition store poisoned"))?;
        inner.snapshots.insert(self.scope.clone(), snapshot.clone());
        Ok(())
    }
}

impl Drop for MemoryLease<'_> {
    fn drop(&mut self) {
        if let Ok(mut inner) = self.store.inner.lock() {
            inner.locked.remove(&self.scope);
        }
    }
}

pub struct FileDefinitionStore {
    pub directory: PathBuf,
}

struct FileLease {
    _lock: File,
    directory: PathBuf,
    path: PathBuf,
}

fn private_directory(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        let metadata = std::fs::symlink_metadata(path)?;
        if !metadata.file_type().is_dir() || metadata.permissions().mode() & 0o077 != 0 {
            return Err(failure("state directory must be private and not a symlink"));
        }
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(path)?;
        if !std::fs::symlink_metadata(path)?.file_type().is_dir() {
            return Err(failure("state directory must not be a symlink"));
        }
    }
    Ok(())
}

fn private_open(path: &Path, write: bool) -> Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    if write {
        options.write(true).create(true).truncate(false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    if std::fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_file()) {
        return Err(failure("state must be a regular file"));
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(failure("state must be a regular file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let metadata = file.metadata()?;
        if metadata.permissions().mode() & 0o077 != 0 || metadata.nlink() != 1 {
            return Err(failure("state file must be private and have one link"));
        }
    }
    Ok(file)
}

impl DefinitionStore for FileDefinitionStore {
    fn acquire(&self, scope: &str) -> Result<Box<dyn DefinitionSession + '_>> {
        if scope.is_empty() {
            return Err(failure("definition scope required"));
        }
        private_directory(&self.directory)?;
        let key = format!("{:x}", Sha256::digest(scope.as_bytes()));
        let path = self.directory.join(format!("{key}.json"));
        let lock = self.directory.join(format!("{key}.lock"));
        let file = private_open(&lock, true)?;
        fs2::FileExt::try_lock_exclusive(&file)?;
        Ok(Box::new(FileLease {
            _lock: file,
            directory: self.directory.clone(),
            path,
        }))
    }
}

impl DefinitionSession for FileLease {
    fn load(&self) -> Result<DefinitionSnapshot> {
        use std::io::Read;
        const MAX: u64 = 32 * 1024 * 1024;
        let file = match private_open(&self.path, false) {
            Ok(f) => f,
            Err(e)
                if e.downcast_ref::<std::io::Error>()
                    .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                return Ok(DefinitionSnapshot::default())
            }
            Err(e) => return Err(e),
        };
        let mut bytes = Vec::new();
        file.take(MAX + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX {
            return Err(failure("definition state exceeds size limit"));
        }
        let snapshot: DefinitionSnapshot = serde_json::from_value(unique_json(&bytes)?)?;
        snapshot.validate()?;
        Ok(snapshot)
    }

    fn save(&mut self, snapshot: &DefinitionSnapshot) -> Result<()> {
        snapshot.validate()?;
        let bytes = serde_json::to_vec(snapshot)?;
        if bytes.len() > 32 * 1024 * 1024 {
            return Err(failure("definition state exceeds size limit"));
        }
        let mut temp = tempfile::NamedTempFile::new_in(&self.directory)?;
        temp.write_all(&bytes)?;
        temp.as_file().sync_all()?;
        temp.persist(&self.path)?;
        #[cfg(unix)]
        File::open(&self.directory)?.sync_all()?;
        Ok(())
    }
}
