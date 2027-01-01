use std::{fs, io, path::Path, process::Command};

#[path = "../../../tests/temp_root.rs"]
mod temp_root;
use temp_root::TempRoot;

fn daemon_init(root: &Path) -> io::Result<bool> {
    Ok(Command::new(env!("CARGO_BIN_EXE_sagad"))
        .current_dir(root)
        .arg("init")
        .output()?
        .status
        .success())
}

fn callers(root: &Path) -> io::Result<[bool; 3]> {
    Ok([
        sagnir_store_fs::initialize(root).is_ok(),
        sagnir_cli::dispatch_at(["init"], root).code == 0,
        daemon_init(root)?,
    ])
}

#[cfg(unix)]
#[test]
fn no_frontend_repairs_or_replaces_one_missing_metadata_file() -> io::Result<()> {
    use sagnir::store::{CONFIG_FILE, FORMAT_FILE, REALM_FILE};
    let fixture = TempRoot::new("partial")?;
    let root = fixture.path();
    sagnir_store_fs::initialize(root)?;
    let config = fs::read_to_string(root.join(CONFIG_FILE))?.replace("standard", "regulated");
    fs::write(root.join(CONFIG_FILE), &config)?;
    let realm = fs::read(root.join(REALM_FILE))?;
    for file in [FORMAT_FILE, REALM_FILE, CONFIG_FILE] {
        let path = root.join(file);
        let backup = root.join("original");
        fs::rename(&path, &backup)?;
        assert_eq!(callers(root)?, [false; 3]);
        assert!(!path.exists());
        fs::rename(backup, path)?;
        assert_eq!(fs::read(root.join(REALM_FILE))?, realm);
        assert_eq!(fs::read_to_string(root.join(CONFIG_FILE))?, config);
        assert_eq!(callers(root)?, [true; 3]);
    }
    Ok(())
}

#[test]
fn shared_initialization_boundary() -> io::Result<()> {
    let fixture = TempRoot::new("parity")?;
    let root = fixture.path();
    #[cfg(unix)]
    {
        use sagnir::store::{CONFIG_FILE, FORMAT_TEMP_FILE, INIT_LOCK_FILE, REALM_FILE};
        assert!(daemon_init(root)?);
        let realm = fs::read(root.join(REALM_FILE))?;
        let lock = fs::File::open(root.join(INIT_LOCK_FILE))?;
        lock.lock()?;
        assert_eq!(callers(root)?, [false; 3]);
        drop(lock);
        fs::write(root.join(FORMAT_TEMP_FILE), b"incomplete")?;
        assert_eq!(callers(root)?, [true; 3]);
        assert!(!root.join(FORMAT_TEMP_FILE).exists());
        assert_eq!(fs::read(root.join(REALM_FILE))?, realm);
        fs::write(root.join(CONFIG_FILE), b"invalid")?;
        assert_eq!(callers(root)?, [false; 3]);
        assert_eq!(fs::read(root.join(CONFIG_FILE))?, b"invalid");
    }
    #[cfg(not(unix))]
    {
        assert_eq!(callers(root)?, [false; 3]);
        assert!(fs::read_dir(root)?.next().is_none());
    }
    Ok(())
}
