//! whodepends-compatible dependent-maintainer reporter — faithful port
//! of the devscripts bash script: manual option loop, apt-cache
//! showpkg/showsrc/show delegation, sed-range filtering, and the
//! sort -u | awk -F'>' | sed aggregation pipeline run with real tools
//! so gawk hash ordering stays byte-identical.

#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::{Command, Stdio};

fn progname(argv0: &str) -> &str {
    argv0.rsplit('/').next().unwrap_or(argv0)
}

fn usage(prog: &str) -> String {
    format!(
        "Usage: {prog} [package] [package] ... [options]\n  Check which maintainers a particular package depends on.\n  {prog} options:\n    --source, -s      Show source packages instead of binary ones.\n    --help, -h        Show this help screen.\n    --version         Show version and copyright information.\n"
    )
}

fn version(prog: &str) -> String {
    format!(
        "This is {prog}, from the Debian devscripts package, version 2.23.7ubuntu0.2\nThis code is by Moshe Zadka <moshez@debian.org>, and is in the public domain.\n"
    )
}

/// Run a command capturing stdout; stderr is inherited. Spawn failure
/// yields empty output (the reference's pipeline would print a bash
/// diagnostic but still continue — rare path).
fn capture(cmd: &str, args: &[&str]) -> Vec<u8> {
    match Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
    {
        Ok(o) => o.stdout, // pipeline semantics: stdout still consumed
        Err(_) => Vec::new(),
    }
}

/// `apt-cache showpkg PKG | sed -n '/Reverse Depends:/,/Dependencies/p'
///  | grep '^ ' | sed 's/,.*//'` then shell word-splitting.
fn reverse_depends(pkg: &str) -> Vec<String> {
    let out = capture("apt-cache", &["showpkg", pkg]);
    let text = String::from_utf8_lossy(&out);
    let mut range = false;
    let mut kept: Vec<String> = Vec::new();
    for line in text.lines() {
        if !range && line.contains("Reverse Depends:") {
            range = true;
        } else if range && line.contains("Dependencies") {
            // sed range ends on this line (printed, then range closes);
            // GNU sed does not test the end pattern on the start line.
            kept.push(line.to_string());
            range = false;
            continue;
        }
        if range {
            kept.push(line.to_string());
        }
    }
    // grep '^ ' then sed 's/,.*//' then $(...) word splitting.
    let mut names = Vec::new();
    for line in kept {
        if !line.starts_with(' ') {
            continue;
        }
        let cut = line.find(',').map(|i| &line[..i]).unwrap_or(&line);
        for tok in cut.split_whitespace() {
            names.push(tok.to_string());
        }
    }
    names
}

/// sed 's/X//' semantics: remove first occurrence anywhere in line.
fn sed_sub_once(line: &str, pat: &str) -> String {
    match line.find(pat) {
        Some(i) => format!("{}{}", &line[..i], &line[i + pat.len()..]),
        None => line.to_string(),
    }
}

/// Last line matching `^PREFIX` in command output, raw.
fn last_prefixed(output: &[u8], prefix: &str) -> String {
    String::from_utf8_lossy(output)
        .lines()
        .rfind(|l| l.starts_with(prefix))
        .unwrap_or("")
        .to_string()
}

/// Binary path: `apt-cache show PKG | awk '/^Maintainer:/ {maint=$0}
/// END {print maint, "PKG"}' | sed 's/Maintainer: //'`.
fn maintainer_line_binary(pkg: &str) -> String {
    let out = capture("apt-cache", &["show", pkg]);
    let maint = last_prefixed(&out, "Maintainer:");
    // awk: print maint, "pkg" — always exactly one OFS space between.
    let combined = format!("{} {}", maint, pkg);
    sed_sub_once(&combined, "Maintainer: ")
}

/// Source path: `apt-cache showsrc PKG | awk '/^Maintainer:/ {maint=$0}
/// /^Package:/ {pkg=$0} END {print maint, pkg}' |
/// sed 's/Maintainer: //;s/Package: //'`.
fn maintainer_line_source(pkg: &str) -> String {
    let out = capture("apt-cache", &["showsrc", pkg]);
    let text = String::from_utf8_lossy(&out);
    let mut maint = "";
    let mut pkgname = "";
    for line in text.lines() {
        if line.starts_with("Maintainer:") {
            maint = line;
        }
        if line.starts_with("Package:") {
            pkgname = line;
        }
    }
    // awk END print maint, pkg → "<maint> <pkg>" (one space always).
    let combined = format!("{} {}", maint, pkgname);
    let step1 = sed_sub_once(&combined, "Maintainer: ");
    sed_sub_once(&step1, "Package: ")
}

/// `sort -u | awk -F'>' '{ pack[$1]=pack[$1] $2 } END {for (val in pack)
/// print val ">", "(" pack[val] ")"}' | sed 's/( /(/'` — real tools so
/// gawk's hash ordering is preserved byte-for-byte.
fn aggregate(lines: &[String]) -> io::Result<Vec<u8>> {
    let mut sort = Command::new("sort")
        .arg("-u")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    {
        let mut stdin = sort.stdin.take().unwrap();
        for l in lines {
            stdin.write_all(l.as_bytes())?;
            stdin.write_all(b"\n")?;
        }
    }
    let sort_out = sort.stdout.take().unwrap();
    let mut awk = Command::new("awk")
        .args([
            "-F",
            ">",
            "{ pack[$1]=pack[$1] $2 } END {for (val in pack) print val \">\", \"(\" pack[val] \")\"}",
        ])
        .stdin(Stdio::from(sort_out))
        .stdout(Stdio::piped())
        .spawn()?;
    let awk_out = awk.stdout.take().unwrap();
    let out = Command::new("sed")
        .arg("s/( /(/")
        .stdin(Stdio::from(awk_out))
        .output()?;
    let _ = awk.wait();
    let _ = sort.wait();
    Ok(out.stdout)
}

/// Run whodepends; `prog` is argv[0] (basename used in messages).
pub fn run(args: &[String], prog: &str) -> i32 {
    let p = progname(prog).to_string();

    // `[ -z "$1" ]` — true when $1 is unset OR an empty string.
    if args.first().map_or(true, |s| s.is_empty()) {
        print!("{}", usage(&p));
        return 1;
    }

    let mut source = false;
    let mut i = 0;
    while i < args.len() && !args[i].is_empty() {
        match args[i].as_str() {
            "-s" | "--source" => source = true,
            "-h" | "--help" => {
                print!("{}", usage(&p));
                return 0;
            }
            "--version" => {
                print!("{}", version(&p));
                return 0;
            }
            pkg => {
                println!("Dependent maintainers for {}:", pkg);
                let deps = reverse_depends(pkg);
                let mut lines: Vec<String> = Vec::new();
                for dep in deps {
                    if source {
                        lines.push(maintainer_line_source(&dep));
                    } else {
                        lines.push(maintainer_line_binary(&dep));
                    }
                }
                if let Ok(bytes) = aggregate(&lines) {
                    let mut out = io::stdout().lock();
                    let _ = out.write_all(&bytes);
                }
                println!();
            }
        }
        i += 1;
    }
    0
}
