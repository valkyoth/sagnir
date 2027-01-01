use std::{io, process::Command};

#[path = "../../../tests/temp_root.rs"]
mod temp_root;

#[test]
fn live_init_opens_the_working_directory_and_dry_run_only_displays_it() -> io::Result<()> {
    let fixture = temp_root::TempRoot::new("cli-cwd")?;
    let root = fixture.path();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_saga"))
            .current_dir(root)
            .args(args)
            .output()
    };
    let preview = run(&["init", "--dry-run"])?;
    assert!(preview.status.success());
    let text = String::from_utf8_lossy(&preview.stdout);
    assert!(text.contains("cli-cwd"));
    assert!(text.contains("  .saga/init.lock\n"));
    assert!(!root.join(".saga").exists());
    let live = run(&["init"])?;
    assert_eq!(live.status.success(), cfg!(unix));
    assert_eq!(root.join(".saga/realm.toml").is_file(), cfg!(unix));
    assert_eq!(root.join(".saga").exists(), cfg!(unix));
    Ok(())
}
