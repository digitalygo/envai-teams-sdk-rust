use std::{
    fmt::Write as _,
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use fs2::FileExt;
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::client_tools::{CallIdentity, CallState, CallStore, ToolError};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    namespace: String,
    chat_id: String,
    turn_id: String,
    call_id: String,
    task_id: Option<String>,
    state: String,
}

/// Durable tool delivery metadata. No tool arguments or outputs are stored.
/// Use a distinct non-secret namespace for each Teams instance and project.
pub struct FileCallStore {
    root: PathBuf,
    namespace: String,
}

impl FileCallStore {
    pub fn new(
        directory: impl AsRef<Path>,
        namespace: impl Into<String>,
    ) -> Result<Self, ToolError> {
        let namespace = namespace.into();
        if namespace.is_empty() || namespace.len() > 4096 {
            return Err(ToolError::Store);
        }
        let directory = directory.as_ref();
        let mut builder = DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(directory).map_err(|_| ToolError::Store)?;
        let metadata = fs::symlink_metadata(directory).map_err(|_| ToolError::Store)?;
        if !metadata.file_type().is_dir() || metadata.file_type().is_symlink() {
            return Err(ToolError::Store);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o077 != 0 {
                return Err(ToolError::Store);
            }
        }
        Ok(Self {
            root: directory.canonicalize().map_err(|_| ToolError::Store)?,
            namespace,
        })
    }

    fn key(&self, id: &CallIdentity) -> Result<String, ToolError> {
        if id.chat_id.is_empty() || id.call_id.is_empty() || id.turn_id.is_empty() {
            return Err(ToolError::Store);
        }
        let bytes = serde_json::to_vec(&(&self.namespace, &id.chat_id, &id.call_id))
            .map_err(|_| ToolError::Store)?;
        let mut name = String::new();
        for byte in digest(&SHA256, &bytes).as_ref() {
            let _ = write!(name, "{byte:02x}");
        }
        Ok(name)
    }

    fn lock(&self) -> Result<File, ToolError> {
        let path = self.root.join(".state.lock");
        let file = open_file(&path, true).map_err(|_| ToolError::Store)?;
        if !file.metadata().map_err(|_| ToolError::Store)?.is_file() {
            return Err(ToolError::Store);
        }
        FileExt::lock_exclusive(&file).map_err(|_| ToolError::Store)?;
        Ok(file)
    }

    fn read_record(&self, id: &CallIdentity, path: &Path) -> Result<Option<CallState>, ToolError> {
        let file = match open_file(path, false) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(ToolError::Store),
        };
        let metadata = file.metadata().map_err(|_| ToolError::Store)?;
        if !metadata.is_file() || metadata.len() > 32_768 {
            return Err(ToolError::Store);
        }
        let mut bytes = Vec::new();
        file.take(32_769)
            .read_to_end(&mut bytes)
            .map_err(|_| ToolError::Store)?;
        if bytes.len() > 32_768 {
            return Err(ToolError::Store);
        }
        let record: Record = serde_json::from_slice(&bytes).map_err(|_| ToolError::Store)?;
        if record.namespace != self.namespace
            || record.chat_id != id.chat_id
            || record.turn_id != id.turn_id
            || record.call_id != id.call_id
            || record.task_id != id.task_id
        {
            return Err(ToolError::Store);
        }
        match record.state.as_str() {
            "claimed" => Ok(Some(CallState::Claimed)),
            "submitted" => Ok(Some(CallState::Submitted)),
            "resolved" => Ok(Some(CallState::Resolved)),
            "ambiguous" => Ok(Some(CallState::Ambiguous)),
            _ => Err(ToolError::Store),
        }
    }

    fn write(
        &self,
        id: &CallIdentity,
        path: &Path,
        state: CallState,
        create: bool,
    ) -> Result<(), ToolError> {
        let record = Record {
            namespace: self.namespace.clone(),
            chat_id: id.chat_id.clone(),
            turn_id: id.turn_id.clone(),
            call_id: id.call_id.clone(),
            task_id: id.task_id.clone(),
            state: match state {
                CallState::Claimed => "claimed",
                CallState::Submitted => "submitted",
                CallState::Resolved => "resolved",
                CallState::Ambiguous => "ambiguous",
            }
            .into(),
        };
        let bytes = serde_json::to_vec(&record).map_err(|_| ToolError::Store)?;
        if bytes.len() > 32_768 {
            return Err(ToolError::Store);
        }
        let mut temporary = NamedTempFile::new_in(&self.root).map_err(|_| ToolError::Store)?;
        temporary.write_all(&bytes).map_err(|_| ToolError::Store)?;
        temporary
            .as_file()
            .sync_all()
            .map_err(|_| ToolError::Store)?;
        let _persisted = if create {
            temporary
                .persist_noclobber(path)
                .map_err(|_| ToolError::Store)?
        } else {
            temporary.persist(path).map_err(|_| ToolError::Store)?
        };
        #[cfg(unix)]
        File::open(&self.root)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| ToolError::Store)?;
        Ok(())
    }

    pub fn state(&self, id: &CallIdentity) -> Result<Option<CallState>, ToolError> {
        let _lock = self.lock()?;
        self.read_record(id, &self.root.join(self.key(id)?))
    }
}

impl CallStore for FileCallStore {
    fn claim(&self, id: &CallIdentity) -> Result<bool, ToolError> {
        let _lock = self.lock()?;
        let path = self.root.join(self.key(id)?);
        if self.read_record(id, &path)?.is_some() {
            return Ok(false);
        }
        self.write(id, &path, CallState::Claimed, true)?;
        Ok(true)
    }

    fn record(&self, id: &CallIdentity, state: CallState) -> Result<(), ToolError> {
        let _lock = self.lock()?;
        let path = self.root.join(self.key(id)?);
        let old = self.read_record(id, &path)?.ok_or(ToolError::Store)?;
        if matches!(old, CallState::Resolved) {
            return Ok(());
        }
        if matches!(state, CallState::Claimed) {
            return Err(ToolError::Store);
        }
        if matches!(old, CallState::Ambiguous) && !matches!(state, CallState::Resolved) {
            return Ok(());
        }
        self.write(id, &path, state, false)
    }
}

fn open_file(path: &Path, lock: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    if lock {
        options.write(true).create(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(not(unix))]
    if let Ok(metadata) = fs::symlink_metadata(path) {
        if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
            return Err(io::Error::other("invalid call store record"));
        }
    }
    options.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> CallIdentity {
        CallIdentity {
            chat_id: "chat".into(),
            turn_id: "turn".into(),
            call_id: "one".into(),
            task_id: None,
        }
    }

    #[test]
    fn keeps_an_ambiguous_call_claimed_after_restart() {
        let parent = tempfile::tempdir().unwrap();
        let path = parent.path().join("store");
        let id = identity();
        let store = FileCallStore::new(&path, "project").unwrap();
        assert!(store.claim(&id).unwrap());
        store.record(&id, CallState::Ambiguous).unwrap();
        drop(store);
        let reopened = FileCallStore::new(&path, "project").unwrap();
        assert!(!reopened.claim(&id).unwrap());
        assert!(matches!(
            reopened.state(&id),
            Ok(Some(CallState::Ambiguous))
        ));
        assert!(FileCallStore::new(&path, "other-project")
            .unwrap()
            .claim(&id)
            .unwrap());
    }

    #[test]
    fn refuses_corrupt_and_rebound_identities() {
        let parent = tempfile::tempdir().unwrap();
        let path = parent.path().join("store");
        let id = identity();
        let store = FileCallStore::new(&path, "project").unwrap();
        assert!(store.claim(&id).unwrap());
        let mut mismatch = identity();
        mismatch.turn_id = "other".into();
        assert!(store.claim(&mismatch).is_err());
        let record = path.join(store.key(&id).unwrap());
        fs::write(&record, b"{}").unwrap();
        assert!(store.claim(&id).is_err());
        assert!(store.record(&id, CallState::Resolved).is_err());
        assert_eq!(fs::read(record).unwrap(), b"{}");
    }
}
