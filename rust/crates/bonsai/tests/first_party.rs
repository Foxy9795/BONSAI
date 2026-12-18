//! End-to-end coverage for a first-party Trunk's agent write paths:
//! choice/name facts and the bulk helpers (link --under, sync, track).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::Value;

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Rig {
    base: PathBuf,
    cfg: PathBuf,
    vault: PathBuf,
}

fn temp_trunk() -> Rig {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!(
        "bonsai-first-party-test-{}-{}",
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&base);
    let store = base.join("store");
    let cfg = base.join("cfg");
    let vault = base.join("vault");
    fs::create_dir_all(&store).unwrap();
    fs::create_dir_all(cfg.join("bonsai")).unwrap();
    fs::create_dir_all(&vault).unwrap();
    let registry = serde_json::json!({
        "current": "t1",
        "trunks": { "t1": store.display().to_string() },
        "roots": { "t1": { "vault": vault.display().to_string() } },
    });
    fs::write(cfg.join("bonsai").join("trunks.json"), registry.to_string()).unwrap();
    Rig { base, cfg, vault }
}

fn run(cfg: &Path, args: &[&str], stdin: Option<&str>) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_bonsai"));
    cmd.env("XDG_CONFIG_HOME", cfg)
        .env_remove("BONSAI_ROOT")
        .env_remove("BONSAI_TRUNK")
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn bonsai");
    if let Some(input) = stdin {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn json(out: &str) -> Value {
    serde_json::from_str(out.trim()).unwrap_or_else(|e| panic!("bad JSON: {e}\n{out}"))
}

fn set_first_party(cfg: &Path) {
    let (code, out, err) = run(
        cfg,
        &[
            "--trunk",
            "t1",
            "--author",
            "human",
            "policy",
            "--set",
            "first-party",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
}

#[test]
fn agent_choice_and_name_facts_land_in_first_party() {
    let rig = temp_trunk();
    set_first_party(&rig.cfg);

    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk", "t1", "--author", "agent", "topic", "t", "--name", "Old Name",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");

    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk",
            "t1",
            "--author",
            "agent",
            "fact",
            "boot.loader",
            "choice",
            "systemd-boot",
            "--reason",
            "UEFI-only",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");

    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk",
            "t1",
            "view",
            "boot.loader",
            "--fact-kind",
            "choice",
            "--json",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let choice = json(&out);
    assert_eq!(choice["author"].as_str(), Some("agent"));
    assert_eq!(choice["kind"].as_str(), Some("choice"));
    assert_eq!(choice["value"].as_str(), Some("systemd-boot"));

    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk", "t1", "--author", "agent", "fact", "Renamed", "name", "t",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = run(&rig.cfg, &["--trunk", "t1", "fold", "--json"], None);
    assert_eq!(code, 0, "{out}{err}");
    let folded = json(&out);
    assert_eq!(folded["topics"]["t"]["name"].as_str(), Some("Renamed"));
}

#[test]
fn suggestions_still_gates_choice_and_name() {
    let rig = temp_trunk();

    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk",
            "t1",
            "--author",
            "agent",
            "fact",
            "boot.loader",
            "choice",
            "systemd-boot",
            "--reason",
            "UEFI-only",
        ],
        None,
    );
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        format!("{out}{err}").contains("approval-required"),
        "{out}{err}"
    );

    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk", "t1", "--author", "agent", "fact", "Renamed", "name", "t",
        ],
        None,
    );
    assert_eq!(code, 1, "{out}{err}");
    assert!(format!("{out}{err}").contains("forbidden"), "{out}{err}");
}

#[test]
fn agent_bulk_helpers_land_in_first_party() {
    let rig = temp_trunk();
    set_first_party(&rig.cfg);

    let file = rig.vault.join("a.md");
    fs::write(&file, "alpha\n").unwrap();
    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk", "t1", "--author", "agent", "topic", "t", "--name", "T",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let file_s = file.to_string_lossy().to_string();
    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk",
            "t1",
            "--author",
            "agent",
            "arrive",
            &file_s,
            "--uri",
            "vault/a.md",
            "--kind",
            "note",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk",
            "t1",
            "--author",
            "agent",
            "link",
            "t",
            "--under",
            "vault/a.md",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("linked 1"), "link --under: {out}{err}");

    let dir = rig.base.join("sync");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("b.md"), "beta\n").unwrap();
    let dir_s = dir.to_string_lossy().to_string();
    let (code, out, err) = run(
        &rig.cfg,
        &[
            "--trunk",
            "t1",
            "--author",
            "agent",
            "sync",
            &dir_s,
            "--uri-prefix",
            "notes",
            "--kind",
            "note",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = run(
        &rig.cfg,
        &["--trunk", "t1", "view", "notes/b.md", "--json"],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let synced = json(&out);
    assert_eq!(synced["author"].as_str(), Some("agent"));
    assert_eq!(synced["kind"].as_str(), Some("note"));

    let tracked = rig.vault.join("tracked.md");
    fs::write(&tracked, "gamma\n").unwrap();
    let tracked_s = tracked.to_string_lossy().to_string();
    let (code, out, err) = run(
        &rig.cfg,
        &["--trunk", "t1", "--author", "agent", "track", &tracked_s],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = run(
        &rig.cfg,
        &["--trunk", "t1", "view", "vault/tracked.md", "--json"],
        None,
    );
    assert_eq!(code, 0, "{out}{err}");
    let track = json(&out);
    assert_eq!(track["tracked"].as_bool(), Some(true));
    assert_eq!(track["author"].as_str(), Some("agent"));
}
