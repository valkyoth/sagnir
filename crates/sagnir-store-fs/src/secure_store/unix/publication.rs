use std::ffi::OsStr;
use std::io;

use rustix::fd::OwnedFd;

#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
pub(super) fn publish_new(dir: &OwnedFd, from: &OsStr, to: &OsStr) -> io::Result<()> {
    use rustix::fs::{RenameFlags, renameat_with};
    renameat_with(dir, from, dir, to, RenameFlags::NOREPLACE)?;
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple")))]
pub(super) use publish_link as publish_new;

// Other Unix targets may lack a no-replace rename. linkat creates only an
// absent name. A crash before unlink leaves two links and must fail closed.
#[cfg(any(
    test,
    not(any(target_os = "linux", target_os = "android", target_vendor = "apple"))
))]
pub(super) fn publish_link(dir: &OwnedFd, from: &OsStr, to: &OsStr) -> io::Result<()> {
    use rustix::fs::{AtFlags, linkat, unlinkat};
    linkat(dir, from, dir, to, AtFlags::empty())?;
    unlinkat(dir, from, AtFlags::empty())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::MetadataExt;

    #[test]
    fn link_publication_is_exclusive_and_removes_only_the_staging_link() -> io::Result<()> {
        let fixture = crate::tests::TempRoot::new("publish-link")?;
        let dir = fs::File::open(fixture.path())?.into();
        let temp = fixture.path().join("temp");
        let final_path = fixture.path().join("final");
        fs::write(&temp, b"new")?;
        fs::write(&final_path, b"unchanged")?;
        let publish = || publish_link(&dir, OsStr::new("temp"), OsStr::new("final"));
        assert!(matches!(publish(), Err(e) if e.kind() == io::ErrorKind::AlreadyExists));
        assert_eq!(fs::read(&final_path)?, b"unchanged");
        fs::remove_file(&final_path)?;
        publish()?;
        assert!(!temp.exists());
        assert_eq!(fs::metadata(&final_path)?.nlink(), 1);
        assert_eq!(fs::read(&final_path)?, b"new");
        Ok(())
    }
}
