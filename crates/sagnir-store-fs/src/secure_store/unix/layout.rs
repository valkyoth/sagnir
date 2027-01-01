use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::unix::ffi::OsStrExt;

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, Dir, fstat, statat, unlinkat};
use rustix::process::geteuid;
use sagnir_store::{
    CONFIG_FILE_MAX, CONFIG_TEMP_FILE, FORMAT_FILE, FORMAT_FILE_CONTENT, FORMAT_TEMP_FILE,
    INIT_LOCK_FILE, REALM_FILE_MAX, REALM_TEMP_FILE, REQUIRED_DIRS,
};

use super::{
    SecureStore, file_id, namespace_changed_error, open_directory, store_entry_name,
    unsafe_directory_error, validate_regular_file, verify_owner,
};

impl SecureStore {
    pub(crate) fn remove_stale_files(&self) -> io::Result<()> {
        const STAGING: [(&str, usize); 3] = [
            (FORMAT_TEMP_FILE, FORMAT_FILE_CONTENT.len()),
            (REALM_TEMP_FILE, REALM_FILE_MAX),
            (CONFIG_TEMP_FILE, CONFIG_FILE_MAX),
        ];
        // Inspect every reserved name before deleting even the first file.
        let mut stale = Vec::new();
        for (path, limit) in STAGING {
            if let Some(file) = self.open_existing_file(path, false)? {
                if file.metadata()?.len() > limit as u64 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "refusing to remove an oversized Sagnir staging file",
                    ));
                }
                stale.push((store_entry_name(path)?, file, limit));
            }
        }
        for (name, file, limit) in stale {
            self.unlink_stale(name, &file, limit)?;
        }
        Ok(())
    }

    fn unlink_stale(&self, name: &OsStr, file: &File, limit: usize) -> io::Result<()> {
        self.verify_attached()?;
        let visible = statat(&self.dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
        if validate_regular_file(&visible)? != file_id(file)?
            || !usize::try_from(visible.st_size).is_ok_and(|size| size <= limit)
        {
            return Err(namespace_changed_error());
        }
        unlinkat(&self.dir, name, AtFlags::empty())?;
        self.verify_attached()
    }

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::TempRoot;
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn invalid_last_staging_entry_preserves_all_earlier_files() -> io::Result<()> {
        let fixture = TempRoot::new("staging-entries")?;
        let root = fixture.path();
        let store = SecureStore::open(root)?;
        let first = root.join(FORMAT_TEMP_FILE);
        let last = root.join(CONFIG_TEMP_FILE);
        let original = root.join("original");
        store.create_new_file(FORMAT_TEMP_FILE)?;
        store.create_new_file(REALM_TEMP_FILE)?;
        fs::write(&first, b"stale")?;
        fs::write(&original, b"untouched")?;
        fs::set_permissions(&original, fs::Permissions::from_mode(0o600))?;
        for kind in ["symlink", "hardlink", "writable", "oversized"] {
            match kind {
                "symlink" => symlink(&original, &last)?,
                "hardlink" => fs::hard_link(&original, &last)?,
                "writable" => {
                    store.create_new_file(CONFIG_TEMP_FILE)?;
                    fs::set_permissions(&last, fs::Permissions::from_mode(0o620))?;
                }
                _ => store
                    .create_new_file(CONFIG_TEMP_FILE)?
                    .set_len(CONFIG_FILE_MAX as u64 + 1)?,
            }
            assert!(crate::initialize(root).is_err(), "{kind}");
            assert_eq!(fs::read(&first)?, b"stale");
            assert!(root.join(REALM_TEMP_FILE).is_file());
            assert!(!root.join(FORMAT_FILE).exists());
            assert_eq!(fs::read(&original)?, b"untouched");
            fs::remove_file(&last)?;
        }
        crate::initialize(root)?;
        assert!(!first.exists());
        Ok(())
    }

    #[test]
    fn stale_cleanup_rechecks_identity_and_size_at_unlink() -> io::Result<()> {
        let fixture = TempRoot::new("staging-replacement")?;
        let store = SecureStore::open(fixture.path())?;
        let first = store.create_new_file(FORMAT_TEMP_FILE)?;
        let path = fixture.path().join(FORMAT_TEMP_FILE);
        let name = store_entry_name(FORMAT_TEMP_FILE)?;
        fs::rename(&path, fixture.path().join("saved"))?;
        let second = store.create_new_file(FORMAT_TEMP_FILE)?;
        fs::write(&path, b"new")?;
        assert!(store.unlink_stale(name, &first, 3).is_err());
        assert!(store.unlink_stale(name, &second, 2).is_err());
        assert_eq!(fs::read(&path)?, b"new");
        store.unlink_stale(name, &second, 3)?;
        assert!(!path.exists());
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn existing_store_does_not_unlink_a_staging_fifo() -> io::Result<()> {
        use rustix::fs::{CWD, Mode, mkfifoat};
        use std::os::unix::fs::FileTypeExt;
        let fixture = TempRoot::new("staging-fifo")?;
        let root = fixture.path();
        crate::initialize(root)?;
        let path = root.join(REALM_TEMP_FILE);
        mkfifoat(CWD, &path, Mode::RUSR | Mode::WUSR)?;
        assert!(matches!(crate::initialize(root), Err(e)
            if e.kind() == io::ErrorKind::InvalidData));
        assert!(fs::symlink_metadata(path)?.file_type().is_fifo());
        Ok(())
    }
}
