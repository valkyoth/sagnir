use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;

use rustix::fs::Dir;
use sagnir_store::{
    CONFIG_TEMP_FILE, FORMAT_FILE, FORMAT_TEMP_FILE, INIT_LOCK_FILE, REALM_TEMP_FILE, REQUIRED_DIRS,
};

use super::{SecureStore, open_directory, store_entry_name, unsafe_directory_error};

impl SecureStore {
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
