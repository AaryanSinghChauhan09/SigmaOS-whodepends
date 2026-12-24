//! AAA integration tests for whodepends — stub apt-cache on PATH.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "whodep-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&d).unwrap();
    d
}

fn stub_apt_cache(dir: &Path) {
    let p = dir.join("apt-cache");
    fs::write(
        &p,
        "#!/bin/sh\ncmd=\"$1\"; pkg=\"$2\"\ncase \"$cmd\" in\nshowpkg)\n case \"$pkg\" in\n  foo) printf 'Package: foo\\nVersions:\\n Reverse Depends: bar, baz\\n  qux\\n Dependencies:\\n  liba\\n';;\n  bar) printf 'Package: bar\\nReverse Depends:\\n  dep1, dep2\\nDependencies:\\n';;\n  *) echo \"E: No packages found\" >&2; exit 1;;\n esac;;\nshowsrc)\n case \"$pkg\" in\n  dep1) printf 'Package: dep1-src\\nMaintainer: Alice <alice@x>\\nFiles:\\n\\n';;\n  dep2) printf 'Package: dep2-src\\nMaintainer: Bob <bob@x>\\n';;\n  *) echo \"E: cannot find\" >&2; exit 1;;\n esac;;\nshow)\n case \"$pkg\" in\n  dep1) printf 'Package: dep1\\nMaintainer: Alice A <alice@x>\\nVersion: 1\\n';;\n  dep2) printf 'Package: dep2\\nMaintainer: Bob B <bob@x>\\n';;\n  *) echo \"E: no packages\" >&2; exit 1;;\n esac;;\nesac\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn run(bin: &Path, args: &[&str]) -> (String, String, i32) {
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::new(env!("CARGO_BIN_EXE_whodepends"))
        .args(args)
        .env("PATH", path)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn test_no_args_usage_exit_1() {
    // Arrange
    let dir = tmpdir("noargs");
    stub_apt_cache(&dir);

    // Act
    let (out, _, rc) = run(&dir, &[]);

    // Assert
    assert_eq!(rc, 1);
    assert!(out.starts_with("Usage: whodepends [package]"));
}

#[test]
fn test_empty_first_arg_usage() {
    // Arrange
    let dir = tmpdir("emptyarg");
    stub_apt_cache(&dir);

    // Act
    let (_, _, rc) = run(&dir, &[""]);

    // Assert
    assert_eq!(rc, 1);
}

#[test]
fn test_help_exits_0() {
    // Arrange
    let dir = tmpdir("help");
    stub_apt_cache(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["--help"]);

    // Assert
    assert_eq!(rc, 0);
    assert!(out.contains("--source, -s"));
}

#[test]
fn test_binary_dependents_aggregated() {
    // Arrange
    let dir = tmpdir("bin");
    stub_apt_cache(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["bar"]);

    // Assert
    assert_eq!(rc, 0);
    assert!(out.contains("Dependent maintainers for bar:"));
    assert!(out.contains("Alice A <alice@x> (dep1)"));
}

#[test]
fn test_source_mode_uses_showsrc() {
    // Arrange
    let dir = tmpdir("src");
    stub_apt_cache(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["-s", "bar"]);

    // Assert
    assert_eq!(rc, 0);
    assert!(out.contains("Alice <alice@x> (dep1-src)"));
}

#[test]
fn test_flag_only_exits_0_silently() {
    // Arrange
    let dir = tmpdir("flagonly");
    stub_apt_cache(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["-s"]);

    // Assert
    assert_eq!(rc, 0);
    assert!(out.is_empty());
}

#[test]
fn test_missing_package_still_prints_header() {
    // Arrange
    let dir = tmpdir("missing");
    stub_apt_cache(&dir);

    // Act
    let (out, _, rc) = run(&dir, &["zzz"]);

    // Assert
    assert_eq!(rc, 0);
    assert!(out.starts_with("Dependent maintainers for zzz:\n"));
}
