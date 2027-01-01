#![forbid(unsafe_code)]
use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use sagnir_store::{FORMAT_FILE, FORMAT_FILE_CONTENT, FORMAT_TEMP_FILE, INIT_LOCK_FILE, STORE_DIR};

const FORMAT_FILE_READ_MAX: usize = FORMAT_FILE_CONTENT.len() + 1;
const INIT_LOCK_PREFIX: &str = "sagnir-init-lock-v1\npid=";

mod metadata;
mod secure_store;

use secure_store::SecureStore;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StoreInitStatus {
    Created,
    AlreadyInitialized,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum InitMode {
    Standard,
    AdoptEmptyV09,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum EmptyLayout {
    Fresh,
    Complete,
}

/// Initializes or validates the store. The returned path is for display only.
pub fn initialize(cwd: &Path) -> io::Result<(StoreInitStatus, PathBuf)> {
    initialize_for(cwd, InitMode::Standard)
}

/// Assigns a **new** identity to a confirmed empty v0.9 layout. This cannot
/// recover a lost identity. The returned path is for display only.
pub fn adopt_empty_v0_9(cwd: &Path) -> io::Result<PathBuf> {
    initialize_for(cwd, InitMode::AdoptEmptyV09).map(|(_, root)| root)
}

fn initialize_for(cwd: &Path, mode: InitMode) -> io::Result<(StoreInitStatus, PathBuf)> {
    let mut store = SecureStore::open_for(cwd, mode)?;
    let status = create_store_layout(&mut store, mode, metadata::new_pair)?;
    Ok((status, store.into_root_path()))
}

fn create_store_layout(
    store: &mut SecureStore,
    mode: InitMode,
    new_pair: impl FnOnce() -> io::Result<metadata::Pair>,
) -> io::Result<StoreInitStatus> {
    let mut lock = InitLock::acquire(store)?;

    let has_format = existing_format_is_valid(store)?;
    let existing = metadata::read_pair(store)?;
    match (mode, has_format, existing) {
        (_, false, Some(_)) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing .saga/FORMAT for existing realm; restore it from a trusted backup",
            ));
        }
        (InitMode::AdoptEmptyV09, true, None) => {
            store.check_empty_layout(EmptyLayout::Complete)?;
        }
        (InitMode::AdoptEmptyV09, _, _) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "adoption requires an empty v0.9 store with FORMAT and no realm or config",
            ));
        }
        (InitMode::Standard, true, None) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing realm and config in an existing layout; restore from a trusted backup",
            ));
        }
        (InitMode::Standard, false, None) => store.check_empty_layout(EmptyLayout::Fresh)?,
        (InitMode::Standard, true, Some(_)) => {}
    }

    // Entropy failure must not leave a format-only or partially built layout.
    let expected = match existing {
        Some(pair) => pair,
        None => new_pair()?,
    };
    store.with_prepared_layout(|| {
        if existing.is_none() {
            store.check_empty_layout(EmptyLayout::Complete)?;
            if !has_format {
                write_format_file(store)?;
            } else if !existing_format_is_valid(store)? {
                return unexpected_format();
            }
            metadata::publish_pair(store, expected)?;
        }
        store.finish_initialization()?;
        verify_completed_layout(store, expected)
    })?;
    lock.release()?;
    Ok(if existing.is_some() {
        StoreInitStatus::AlreadyInitialized
    } else {
        StoreInitStatus::Created
    })
}

fn verify_completed_layout(store: &SecureStore, expected: metadata::Pair) -> io::Result<()> {
    if !existing_format_is_valid(store)? || metadata::read_pair(store)? != Some(expected) {
        return Err(io::Error::other(
            "Sagnir metadata changed during initialization",
        ));
    }
    Ok(())
}

fn existing_format_is_valid(store: &SecureStore) -> io::Result<bool> {
    let mut file = match store.open_existing_file(FORMAT_FILE, false)? {
        Some(file) => file,
        None => return Ok(false),
    };

    let mut buffer = [0_u8; FORMAT_FILE_CONTENT.len()];
    if let Err(error) = file.read_exact(&mut buffer) {
        return if error.kind() == io::ErrorKind::UnexpectedEof {
            unexpected_format()
        } else {
            Err(error)
        };
    }
    let mut extra = [0_u8; FORMAT_FILE_READ_MAX - FORMAT_FILE_CONTENT.len()];
    let extra_len = file.read(&mut extra)?;
    if extra_len == 0 && buffer == *FORMAT_FILE_CONTENT.as_bytes() {
        Ok(true)
    } else {
        unexpected_format()
    }
}

fn unexpected_format<T>() -> io::Result<T> {
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "existing .saga/FORMAT has unexpected content",
    ))
}

fn write_format_file(store: &SecureStore) -> io::Result<()> {
    let mut temp = store.create_new_file(FORMAT_TEMP_FILE)?;
    temp.write_all(FORMAT_FILE_CONTENT.as_bytes())?;
    temp.sync_all()?;
    store.commit_file(&temp, FORMAT_TEMP_FILE, FORMAT_FILE)
}

struct InitLock {
    file: fs::File,
    held: bool,
}

impl InitLock {
    fn acquire(store: &mut SecureStore) -> io::Result<Self> {
        let (file, created) = open_init_lock(store)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "another saga init is already running",
                ));
            }
            Err(fs::TryLockError::Error(error)) => return Err(error),
        };
        let mut lock = Self { file, held: true };
        store.bind_lock(&lock.file)?;
        if created {
            write_init_lock_content(&mut lock.file)?;
        }
        Ok(lock)
    }

    fn release(&mut self) -> io::Result<()> {
        // A concurrent process spawn can briefly retain this open file
        // description before exec. Closing only our descriptor is not enough.
        if self.held {
            self.file.unlock()?;
            self.held = false;
        }
        Ok(())
    }
}

impl Drop for InitLock {
    fn drop(&mut self) {
        // Preserve the original initialization error on an early return.
        let _ = self.release();
    }
}

fn check_root_path(cwd: &Path) -> io::Result<()> {
    if cwd
        .components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case(STORE_DIR))
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refusing to initialize inside Sagnir control data",
        ));
    }
    if is_restricted_init_root(cwd) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refusing to initialize a system directory",
        ));
    }
    Ok(())
}

fn is_restricted_init_root(cwd: &Path) -> bool {
    #[cfg(unix)]
    {
        const RESTRICTED: [&str; 23] = [
            "/",
            "/bin",
            "/boot",
            "/dev",
            "/etc",
            "/lib",
            "/lib64",
            "/proc",
            "/root",
            "/run",
            "/sbin",
            "/sys",
            "/tmp",
            "/usr",
            "/var",
            "/Applications",
            "/Library",
            "/System",
            "/private",
            "/private/etc",
            "/private/root",
            "/private/tmp",
            "/private/var",
        ];
        RESTRICTED.iter().any(|path| cwd == Path::new(path))
    }

    #[cfg(not(unix))]
    {
        cwd.parent().is_none()
    }
}

fn open_init_lock(store: &SecureStore) -> io::Result<(fs::File, bool)> {
    match store.create_new_file(INIT_LOCK_FILE) {
        Ok(file) => Ok((file, true)),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => store
            .open_existing_file(INIT_LOCK_FILE, true)?
            .map(|file| (file, false))
            .ok_or_else(|| io::Error::other("init lock disappeared while opening")),
        Err(error) => Err(error),
    }
}

fn write_init_lock_content(file: &mut fs::File) -> io::Result<()> {
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    writeln!(file, "{}{}", INIT_LOCK_PREFIX, std::process::id())?;
    file.sync_all()
}

#[cfg(all(test, unix))]
mod tests;
