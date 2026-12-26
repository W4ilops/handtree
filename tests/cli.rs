use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_handtree"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("handtree-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn demo_tree_output() {
    let out = bin()
        .arg("demo")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let expected = "demo
├── README.md
├── assets
│   └── banner.txt
└── src
    ├── back-to-demo
    ├── lib.rs
    └── nested
        └── deep.txt
";
    assert_eq!(String::from_utf8(out.stdout).unwrap(), expected);
}

#[cfg(unix)]
#[test]
fn unreadable_subdirectory_does_not_abort_traversal() {
    use std::os::unix::fs::PermissionsExt;

    let root = scratch("unreadable");
    fs::create_dir(root.join("a_locked")).unwrap();
    fs::create_dir(root.join("b_open")).unwrap();
    fs::write(root.join("b_open/file.txt"), "").unwrap();
    fs::set_permissions(root.join("a_locked"), fs::Permissions::from_mode(0o000)).unwrap();
    let readable_anyway = fs::read_dir(root.join("a_locked")).is_ok();

    let out = bin().arg(&root).output().unwrap();
    fs::set_permissions(root.join("a_locked"), fs::Permissions::from_mode(0o755)).unwrap();
    let _ = fs::remove_dir_all(&root);
    if readable_anyway {
        return; // running as root: permissions are not enforced
    }

    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("a_locked  [error opening dir:"), "{stdout}");
    assert!(
        stdout.contains("file.txt"),
        "traversal stopped early:\n{stdout}"
    );
    assert!(!out.status.success());
}

#[test]
fn closed_stdout_is_not_a_panic() {
    let root = scratch("pipe");
    for i in 0..5000 {
        fs::write(root.join(format!("file-{i:05}.txt")), "").unwrap();
    }
    let mut child = bin()
        .arg(&root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    let _ = fs::remove_dir_all(&root);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(
        out.status.success(),
        "status {:?}, stderr {stderr}",
        out.status
    );
}

#[test]
fn root_that_is_not_a_directory_reports_cleanly() {
    let out = bin()
        .arg("Cargo.toml")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.starts_with("handtree: Cargo.toml:"), "{stderr}");
}
