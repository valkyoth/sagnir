use super::EmptyLayout;
use sagnir_store::{CONFIG_FILE, INIT_LOCK_FILE, REALM_FILE};
use sagnir_store::{FORMAT_FILE, FORMAT_TEMP_FILE};
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

#[path = "../../../tests/temp_root.rs"]
mod temp_root;
pub(crate) use temp_root::TempRoot;

#[test]
fn completed_or_aborted_init_unlocks_even_when_a_duplicate_is_live() -> io::Result<()> {
    for completed in [false, true] {
        let root = TempRoot::new("dup-lock")?;
        let mut first = super::SecureStore::open(root.path())?;
        let mut guard = super::InitLock::acquire(&mut first)?;
        let duplicate = guard.file.try_clone()?;
        let mut next = super::SecureStore::open(root.path())?;
        assert!(matches!(super::InitLock::acquire(&mut next), Err(e)
            if e.kind() == io::ErrorKind::AlreadyExists));
        if completed {
            guard.release()?;
        }
        drop(guard);
        let _next_guard = super::InitLock::acquire(&mut next)?;
        drop(duplicate);
        assert!(super::InitLock::acquire(&mut first).is_err());
    }
    Ok(())
}

#[test]
fn identity_setup_failure_leaves_a_fresh_store_retryable() -> io::Result<()> {
    let fixture = TempRoot::new("entropy-unavailable")?;
    let root = fixture.path();
    let mut store = super::SecureStore::open(root)?;
    let failure = || Err(io::Error::other("entropy unavailable"));
    let mode = super::InitMode::Standard;
    assert!(super::create_store_layout(&mut store, mode, failure).is_err());
    for path in [FORMAT_FILE, REALM_FILE, CONFIG_FILE] {
        assert!(!root.join(path).exists());
    }
    store.check_empty_layout(EmptyLayout::Fresh)?;
    assert_eq!(super::initialize(root)?.0, super::StoreInitStatus::Created);
    let mut existing = super::SecureStore::open(root)?;
    assert_eq!(
        super::create_store_layout(&mut existing, mode, failure)?,
        super::StoreInitStatus::AlreadyInitialized
    );
    Ok(())
}

#[test]
fn adoption_cannot_create_a_store_or_replace_an_existing_identity() -> io::Result<()> {
    let fixture = TempRoot::new("adoption")?;
    let root = fixture.path();
    assert!(super::adopt_empty_v0_9(root).is_err());
    assert!(!root.join(sagnir_store::STORE_DIR).exists());
    super::initialize(root)?;
    let realm = fs::read(root.join(REALM_FILE))?;
    assert!(super::adopt_empty_v0_9(root).is_err());
    assert_eq!(fs::read(root.join(REALM_FILE))?, realm);
    Ok(())
}

#[test]
fn each_directory_must_survive_publication_and_sync() -> io::Result<()> {
    for path in sagnir_store::REQUIRED_DIRS {
        let root = TempRoot::new("held-child")?;
        let store = super::SecureStore::open(root.path())?;
        let child = root.path().join(path);
        let saved = root.path().join("original");
        let result = store.with_prepared_layout(|| {
            store.finish_initialization()?;
            fs::rename(&child, &saved)?;
            fs::create_dir(&child)?;
            fs::set_permissions(&child, fs::Permissions::from_mode(0o700))
        });
        assert!(saved.is_dir());
        assert!(child.is_dir());
        assert!(matches!(result, Err(e) if e.to_string().contains("namespace changed")));
    }
    Ok(())
}

#[test]
fn symlink_back_to_the_original_child_is_not_a_valid_attachment() -> io::Result<()> {
    let root = TempRoot::new("held-child-alias")?;
    let store = super::SecureStore::open(root.path())?;
    let child = root.path().join(".saga/objects");
    let saved = root.path().join("original");
    let result = store.with_prepared_layout(|| {
        fs::rename(&child, &saved)?;
        std::os::unix::fs::symlink(&saved, &child)
    });
    assert!(child.is_symlink());
    assert!(result.is_err());
    Ok(())
}

#[test]
fn permission_changes_during_publication_block_success() -> io::Result<()> {
    for path in [".saga", ".saga/keys", INIT_LOCK_FILE] {
        let root = TempRoot::new("permissions-changed")?;
        let mut store = super::SecureStore::open(root.path())?;
        let _lock = super::InitLock::acquire(&mut store)?;
        let entry = root.path().join(path);
        let mode = if path == INIT_LOCK_FILE { 0o620 } else { 0o750 };
        let result = store
            .with_prepared_layout(|| fs::set_permissions(&entry, fs::Permissions::from_mode(mode)));
        assert_eq!(fs::metadata(entry)?.permissions().mode() & 0o777, mode);
        assert!(result.is_err());
    }
    Ok(())
}

#[test]
fn empty_layout_rescan_observes_new_payload() -> io::Result<()> {
    let root = TempRoot::new("rescan")?;
    let store = super::SecureStore::open(root.path())?;
    store.check_empty_layout(EmptyLayout::Fresh)?;
    store.with_prepared_layout(|| {
        store.check_empty_layout(EmptyLayout::Complete)?;
        fs::write(root.path().join(".saga/objects/data"), b"keep")?;
        assert!(
            matches!(store.check_empty_layout(EmptyLayout::Complete), Err(e)
            if e.kind() == io::ErrorKind::InvalidData)
        );
        Ok(())
    })
}

#[cfg(target_os = "linux")]
#[test]
fn fifo_is_not_a_metadata_file_or_lock() -> io::Result<()> {
    use rustix::fs::{CWD, Mode, mkfifoat};
    use std::os::unix::fs::FileTypeExt;
    for path in [FORMAT_FILE, CONFIG_FILE, REALM_FILE, INIT_LOCK_FILE] {
        let root = TempRoot::new("fifo")?;
        fs::create_dir(root.path().join(".saga"))?;
        let entry = root.path().join(path);
        mkfifoat(CWD, &entry, Mode::RUSR | Mode::WUSR)?;
        let result = super::initialize(root.path());
        assert!(matches!(result, Err(e) if e.kind() == io::ErrorKind::InvalidData));
        assert!(fs::metadata(entry)?.file_type().is_fifo());
        assert!(!root.path().join(".saga/objects").exists());
    }
    Ok(())
}

#[test]
fn publication_does_not_replace_a_competing_entry() -> io::Result<()> {
    let root = TempRoot::new("occupied")?;
    let store = super::SecureStore::open(root.path())?;
    let temp = store.create_new_file(FORMAT_TEMP_FILE)?;
    let destination = root.path().join(FORMAT_FILE);
    fs::write(&destination, b"already here")?;
    assert!(
        matches!(store.commit_file(&temp, FORMAT_TEMP_FILE, FORMAT_FILE),
                     Err(e) if e.kind() == io::ErrorKind::AlreadyExists)
    );
    assert_eq!(fs::read(destination)?, b"already here");
    assert!(root.path().join(FORMAT_TEMP_FILE).is_file());
    Ok(())
}

#[test]
fn replacement_lock_invalidates_the_first_writer() -> io::Result<()> {
    let root = TempRoot::new("lock-replaced")?;
    let mut store = super::SecureStore::open(root.path())?;
    let _guard = super::InitLock::acquire(&mut store)?;
    let path = root.path().join(INIT_LOCK_FILE);
    fs::rename(&path, root.path().join("held"))?;
    fs::write(&path, b"another writer")?;
    assert!(store.ensure_directory(".saga/objects").is_err());
    assert!(store.finish_initialization().is_err());
    assert!(!root.path().join(".saga/objects").exists());
    assert_eq!(fs::read(path)?, b"another writer");
    Ok(())
}

#[test]
fn a_second_link_to_the_held_lock_stops_publication() -> io::Result<()> {
    let root = TempRoot::new("lock-multilink")?;
    let mut store = super::SecureStore::open(root.path())?;
    let _guard = super::InitLock::acquire(&mut store)?;
    fs::hard_link(root.path().join(INIT_LOCK_FILE), root.path().join("link"))?;
    assert!(store.create_new_file(FORMAT_TEMP_FILE).is_err());
    Ok(())
}

#[test]
fn revalidation_detects_valid_but_different_metadata() -> io::Result<()> {
    let root = TempRoot::new("metadata-change")?;
    super::initialize(root.path())?;
    let mut store = super::SecureStore::open(root.path())?;
    let _guard = super::InitLock::acquire(&mut store)?;
    let expected = super::metadata::read_pair(&store)?.ok_or(io::ErrorKind::NotFound)?;
    super::verify_completed_layout(&store, expected)?;
    let path = root.path().join(CONFIG_FILE);
    let config = fs::read_to_string(&path)?;
    fs::write(&path, config.replace("standard", "solo"))?;
    assert!(super::verify_completed_layout(&store, expected).is_err());
    fs::write(&path, config)?;
    fs::remove_file(root.path().join(FORMAT_FILE))?;
    assert!(super::verify_completed_layout(&store, expected).is_err());
    Ok(())
}

#[test]
fn writable_metadata_and_locks_are_refused_without_chmod() -> io::Result<()> {
    let root = TempRoot::new("writable")?;
    super::initialize(root.path())?;
    for file in [FORMAT_FILE, CONFIG_FILE, REALM_FILE, INIT_LOCK_FILE] {
        let path = root.path().join(file);
        for mode in [0o620, 0o602] {
            fs::set_permissions(&path, fs::Permissions::from_mode(mode))?;
            assert!(matches!(super::initialize(root.path()), Err(e)
                if e.kind() == io::ErrorKind::PermissionDenied));
            assert_eq!(fs::metadata(&path)?.permissions().mode() & 0o777, mode);
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    super::initialize(root.path())?;
    Ok(())
}

#[test]
fn missing_pair_does_not_reidentify_a_populated_store() -> io::Result<()> {
    for (name, payload) in [
        ("payload", ".saga/objects/present"),
        ("unknown", ".saga/unknown"),
    ] {
        let root = TempRoot::new(name)?;
        super::initialize(root.path())?;
        fs::remove_file(root.path().join(REALM_FILE))?;
        fs::remove_file(root.path().join(CONFIG_FILE))?;
        fs::write(root.path().join(payload), b"preserve")?;
        assert!(super::initialize(root.path()).is_err());
        assert!(super::adopt_empty_v0_9(root.path()).is_err());
        assert!(!root.path().join(REALM_FILE).exists());
        assert!(!root.path().join(CONFIG_FILE).exists());
        assert_eq!(fs::read(root.path().join(payload))?, b"preserve");
    }
    Ok(())
}

#[test]
fn control_directories_cannot_become_realms_even_through_an_alias() -> io::Result<()> {
    let root = TempRoot::new("nested")?;
    let nested = root.path().join(".SaGa").join("objects");
    fs::create_dir_all(&nested)?;
    let alias = root.path().join("alias");
    std::os::unix::fs::symlink(&nested, &alias)?;
    for path in [&nested, &alias] {
        assert!(
            matches!(super::initialize(path), Err(e) if e.kind() == io::ErrorKind::PermissionDenied)
        );
        assert!(!nested.join(".saga").exists());
    }
    Ok(())
}

#[test]
fn stable_root_alias_reports_the_bound_canonical_directory() -> std::io::Result<()> {
    let fixture = TempRoot::new("stable-alias")?;
    let project = fixture.path().join("project");
    let alias = fixture.path().join("alias");
    fs::create_dir(&project)?;
    std::os::unix::fs::symlink(&project, &alias)?;
    let (status, path) = super::initialize(&alias)?;
    assert_eq!(status, super::StoreInitStatus::Created);
    assert_eq!(path, project.canonicalize()?);
    assert_eq!(
        super::initialize(&project)?.0,
        super::StoreInitStatus::AlreadyInitialized
    );
    Ok(())
}

#[test]
fn open_store_rejects_namespace_replacement() -> std::io::Result<()> {
    let root = TempRoot::new("store-namespace-replacement")?;
    let store = super::SecureStore::open(root.path())?;
    fs::rename(
        root.path().join(".saga"),
        root.path().join("original-store"),
    )?;
    create_dir(root.path().join(".saga"))?;

    let result = store.ensure_directory(".saga/objects");
    assert!(result.is_err());
    let Err(error) = result else { return Ok(()) };

    assert!(error.to_string().contains("namespace changed"));
    assert!(
        fs::read_dir(root.path().join("original-store"))?
            .next()
            .is_none()
    );
    assert!(fs::read_dir(root.path().join(".saga"))?.next().is_none());
    Ok(())
}

#[test]
fn store_rejects_replaced_temporary_file_before_commit() -> std::io::Result<()> {
    let root = TempRoot::new("replaced-temporary-file")?;
    let store = super::SecureStore::open(root.path())?;
    let temp = store.create_new_file(FORMAT_TEMP_FILE)?;
    fs::rename(
        root.path().join(FORMAT_TEMP_FILE),
        root.path().join(".saga/stolen-temp"),
    )?;
    write_file(root.path().join(FORMAT_TEMP_FILE), b"replacement")?;

    let result = store.commit_file(&temp, FORMAT_TEMP_FILE, FORMAT_FILE);
    assert!(result.is_err());
    let Err(error) = result else { return Ok(()) };

    assert!(error.to_string().contains("replaced before commit"));
    assert!(!root.path().join(FORMAT_FILE).exists());
    assert_eq!(
        fs::read(root.path().join(FORMAT_TEMP_FILE))?,
        b"replacement"
    );
    Ok(())
}

fn create_dir<P: AsRef<Path>>(path: P) -> std::io::Result<()> {
    fs::create_dir(path)
}

fn write_file<P: AsRef<Path>>(path: P, content: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?
        .write_all(content)
}
