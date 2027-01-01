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
    let result = sagnir_store_fs::initialize(root);
    let cli = sagnir_cli::dispatch_at(["init"], root);
    let daemon = daemon_init(root)?;
    let outcomes = [result.is_ok(), cli.code == 0, daemon];
    if outcomes.iter().any(|&value| value != outcomes[0]) {
        eprintln!(
            "library: {:?}, CLI: {}, daemon: {daemon}",
            result.err(),
            cli.stderr
        );
    }
    Ok(outcomes)
}

#[cfg(unix)]
#[test]
fn no_frontend_reidentifies_an_existing_store_on_metadata_loss() -> io::Result<()> {
    use sagnir::store::{CONFIG_FILE, FORMAT_FILE, REALM_FILE};
    let fixture = TempRoot::new("partial")?;
    let root = fixture.path();
    sagnir_store_fs::initialize(root)?;
    let config = fs::read_to_string(root.join(CONFIG_FILE))?.replace("standard", "regulated");
    fs::write(root.join(CONFIG_FILE), &config)?;
    let realm = fs::read(root.join(REALM_FILE))?;
    let files = [FORMAT_FILE, REALM_FILE, CONFIG_FILE];
    for mask in 1..(1 << files.len()) {
        let mut removed = Vec::new();
        for (index, file) in files.iter().enumerate() {
            if mask & (1 << index) != 0 {
                let path = root.join(file);
                let backup = root.join(format!("original-{index}"));
                fs::rename(&path, &backup)?;
                removed.push((path, backup));
            }
        }
        assert_eq!(callers(root)?, [false; 3]);
        // Only a valid FORMAT without either file could be an empty v0.9.
        if mask != 0b110 {
            assert!(sagnir_store_fs::adopt_empty_v0_9(root).is_err());
        }
        for (path, backup) in removed {
            assert!(!path.exists());
            fs::rename(backup, path)?;
        }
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
        use std::io::Write;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        assert!(daemon_init(root)?);
        let realm = fs::read(root.join(REALM_FILE))?;
        let lock = fs::File::open(root.join(INIT_LOCK_FILE))?;
        lock.lock()?;
        assert_eq!(callers(root)?, [false; 3]);
        lock.unlock()?;
        drop(lock);
        let staging = root.join(FORMAT_TEMP_FILE);
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&staging)?
            .write_all(b"incomplete")?;
        fs::set_permissions(&staging, fs::Permissions::from_mode(0o620))?;
        assert_eq!(callers(root)?, [false; 3]);
        assert_eq!(fs::read(&staging)?, b"incomplete");
        fs::set_permissions(&staging, fs::Permissions::from_mode(0o600))?;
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
