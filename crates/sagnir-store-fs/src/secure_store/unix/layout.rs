use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, Dir, fstat, statat};
use rustix::process::geteuid;
use sagnir_store::{
    CONFIG_TEMP_FILE, FORMAT_FILE, FORMAT_TEMP_FILE, INIT_LOCK_FILE, REALM_TEMP_FILE, REQUIRED_DIRS,
};

use super::{
    SecureStore, namespace_changed_error, open_directory, store_entry_name, unsafe_directory_error,
    verify_owner,
};

impl SecureStore {
    // Keep every original inode live through publication, directory sync and
    // metadata readback, including on an idempotent retry.
    pub(crate) fn with_required_directories(
        &self,
        publish: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        let mut children = Vec::with_capacity(REQUIRED_DIRS.len());
        for path in REQUIRED_DIRS {
            children.push((path, self.ensure_directory(path)?));
        }
        self.verify_layout(&children)?;
        publish()?;
        self.verify_layout(&children)
    }

    fn verify_layout(&self, children: &[(&str, OwnedFd)]) -> io::Result<()> {
        self.verify_attached()?;
        let owner = geteuid().as_raw();
        verify_owner(&self.root, owner, "Sagnir initialization root")?;
        for (path, child) in children {
            let held = fstat(child)?;
            let visible = statat(
                &self.dir,
                store_entry_name(path)?,
                AtFlags::SYMLINK_NOFOLLOW,
            )?;
            if held.st_dev != visible.st_dev
                || held.st_ino != visible.st_ino
                || visible.st_uid != owner
                || visible.st_mode & 0o777 != 0o700
            {
                return Err(namespace_changed_error());
            }
        }
        let store = fstat(&self.dir)?;
        if store.st_uid != owner || store.st_mode & 0o777 != 0o700 {
            return Err(namespace_changed_error());
        }
        self.verify_attached()
    }

    // A v0.9 layout and an interrupted first init have no source-state data.
    // Never mint a fresh identity over an existing payload or unknown format.
    pub(crate) fn require_empty_layout(&self) -> io::Result<()> {
        const MARKERS: [&str; 5] = [
            FORMAT_FILE,
            INIT_LOCK_FILE,
            FORMAT_TEMP_FILE,
            REALM_TEMP_FILE,
            CONFIG_TEMP_FILE,
        ];
        self.verify_attached()?;
        let entries = Dir::read_from(&self.dir)?;
        for (index, entry) in entries.enumerate() {
            if index >= REQUIRED_DIRS.len() + MARKERS.len() + 2 {
                return Err(nonempty());
            }
            let entry = entry?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if matches!(name.as_bytes(), b"." | b"..") || is_entry(name, &MARKERS)? {
                continue;
            }
            if !is_entry(name, &REQUIRED_DIRS)? {
                return Err(nonempty());
            }
            let child = open_directory(&self.dir, name).map_err(|_| unsafe_directory_error())?;
            for (index, item) in Dir::read_from(&child)?.enumerate() {
                if index >= 2 || !matches!(item?.file_name().to_bytes(), b"." | b"..") {
                    return Err(nonempty());
                }
            }
        }
        self.verify_attached()
    }
}

fn is_entry(name: &OsStr, paths: &[&str]) -> io::Result<bool> {
    for path in paths {
        if name == store_entry_name(path)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn nonempty() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "refusing to create realm metadata over existing Sagnir store data",
    )
}
