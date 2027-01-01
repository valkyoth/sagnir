use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) struct TempRoot(PathBuf);

impl TempRoot {
    pub(crate) fn new(name: &str) -> io::Result<Self> {
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = fs::DirBuilder::new();
            builder.mode(0o700);
            builder
        };
        #[cfg(not(unix))]
        let builder = fs::DirBuilder::new();
        let parent = std::env::temp_dir();
        for attempt in 0..32 {
            let path = parent.join(format!("sagnir-{}-{name}-{attempt}", std::process::id()));
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn repeated_fixture_names_never_delete_an_existing_directory() -> io::Result<()> {
    let first = TempRoot::new("occupied-fixture")?;
    let file = first.path().join("keep");
    fs::write(&file, b"preserve")?;
    let second = TempRoot::new("occupied-fixture")?;
    assert_ne!(first.path(), second.path());
    assert_eq!(fs::read(file)?, b"preserve");
    Ok(())
}
