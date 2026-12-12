use api_contracts::SignedLease;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::error::SdkError;

pub trait LeaseStore: Send + Sync {
    fn load(&self) -> Result<Option<SignedLease>, SdkError>;
    fn save(&self, lease: &SignedLease) -> Result<(), SdkError>;
    fn clear(&self) -> Result<(), SdkError>;
}

#[derive(Default)]
pub struct MemoryLeaseStore {
    inner: Mutex<Option<SignedLease>>,
}

impl LeaseStore for MemoryLeaseStore {
    fn load(&self) -> Result<Option<SignedLease>, SdkError> {
        Ok(self
            .inner
            .lock()
            .map_err(|e| SdkError::Storage(e.to_string()))?
            .clone())
    }

    fn save(&self, lease: &SignedLease) -> Result<(), SdkError> {
        *self
            .inner
            .lock()
            .map_err(|e| SdkError::Storage(e.to_string()))? = Some(lease.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), SdkError> {
        *self
            .inner
            .lock()
            .map_err(|e| SdkError::Storage(e.to_string()))? = None;
        Ok(())
    }
}

pub struct FileLeaseStore {
    path: PathBuf,
}

impl FileLeaseStore {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }
}

impl LeaseStore for FileLeaseStore {
    fn load(&self) -> Result<Option<SignedLease>, SdkError> {
        if !self.path.exists() {
            return Ok(None);
        }
        let raw =
            std::fs::read_to_string(&self.path).map_err(|e| SdkError::Storage(e.to_string()))?;
        let lease = serde_json::from_str(&raw).map_err(|e| SdkError::Storage(e.to_string()))?;
        Ok(Some(lease))
    }

    fn save(&self, lease: &SignedLease) -> Result<(), SdkError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| SdkError::Storage(e.to_string()))?;
        }
        let raw =
            serde_json::to_string_pretty(lease).map_err(|e| SdkError::Storage(e.to_string()))?;
        std::fs::write(&self.path, raw).map_err(|e| SdkError::Storage(e.to_string()))
    }

    fn clear(&self) -> Result<(), SdkError> {
        if self.path.exists() {
            std::fs::remove_file(&self.path).map_err(|e| SdkError::Storage(e.to_string()))?;
        }
        Ok(())
    }
}
