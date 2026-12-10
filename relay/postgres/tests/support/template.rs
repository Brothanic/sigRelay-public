//! META-042 C4A-TEST-TIME: the verified bootstrapped-cluster template fails closed on a partial, corrupt or
//! tampered copy and is invalidated on a source-digest mismatch; a clone is an independent, verified cluster.
use super::*;

fn scratch(name: &str) -> std::path::PathBuf {
    support::ensure_template();
    let lock =
        String::from_utf8(support::cluster_py_serial(&["template-lock", support::PROFILE]).stdout)
            .unwrap();
    let dir = std::path::Path::new(lock.trim())
        .parent()
        .unwrap()
        .join(format!("pool-template-neg-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out =
        support::cluster_py_serial(&["template-copy", support::PROFILE, dir.to_str().unwrap()]);
    assert!(out.status.success());
    dir
}

fn refuses_start(dir: &std::path::Path) -> bool {
    let (_guard, address) = support::listener::PortGuard::reserve();
    let port = address.port().to_string();
    !support::cluster_py_serial(&[
        "start-template-lines",
        support::PROFILE,
        &port,
        dir.to_str().unwrap(),
    ])
    .status
    .success()
}

#[test]
fn template_copies_are_independent_verified_clusters() {
    let a = support::Cluster::initialized();
    let b = support::Cluster::initialized();
    assert!(a.folder != b.folder && a.socket != b.socket && a.port != b.port);
    let mut sql = a.sql("postgres");
    sql.batch_execute("INSERT INTO relay.devices VALUES('\\x01','\\x01',1,true,true,decode(repeat('00',16),'hex'))")
        .unwrap();
    let in_b: i64 = b
        .sql("postgres")
        .query_one("SELECT count(*) FROM relay.devices", &[])
        .unwrap()
        .get(0);
    assert_eq!(in_b, 0, "a write to one copy never reaches another");
    let settings: bool = sql
        .query_one("SELECT current_setting('fsync')='on' AND current_setting('synchronous_commit')='on' AND current_setting('full_page_writes')='on' AND current_setting('port')::int=$1", &[&i32::from(a.port)])
        .unwrap()
        .get(0);
    assert!(settings);
    let mut store = a.store("postgres", support::fixed());
    assert_eq!(
        sigrelay_relay_postgres::maintenance::verify_bootstrap(&mut store).unwrap(),
        sigrelay_relay_postgres::pool::Report::default()
    );
}

#[test]
fn template_refuses_partial_corrupt_and_tampered_copies() {
    // Partial: a directory without its manifest is corrupt, never repaired or used.
    let partial = scratch("partial");
    std::fs::remove_file(partial.join("manifest.json")).unwrap();
    assert!(!support::cluster_py_serial(&[
        "template-state",
        support::PROFILE,
        partial.to_str().unwrap()
    ])
    .status
    .success());
    assert!(refuses_start(&partial));
    assert!(
        partial.exists(),
        "a corrupt template is refused, not deleted"
    );
    std::fs::remove_dir_all(&partial).unwrap();
    // Positive control: an unchanged copy of the template starts (then is stopped and removed).
    let control = scratch("control");
    let serial = support::listener::serial();
    let (_guard, address) = support::listener::PortGuard::reserve();
    let port = address.port().to_string();
    let out = support::cluster_py(&[
        "start-template-lines",
        support::PROFILE,
        &port,
        control.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "an unchanged template copy must start"
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(support::cluster_py(&["destroy", lines[0], &port])
        .status
        .success());
    assert!(!std::path::Path::new(lines[0]).exists());
    assert!(!std::path::Path::new(lines[1]).exists());
    std::fs::remove_dir_all(&control).unwrap();
    drop(serial);
    // A same-size byte change keeps names and sizes; the full check (run once per process) refuses it.
    let same = scratch("same-size");
    let path = same.join("data/PG_VERSION");
    let mut v = std::fs::read(&path).unwrap();
    v[0] = if v[0] == b'1' { b'2' } else { b'1' };
    std::fs::write(&path, v).unwrap();
    assert!(!support::cluster_py_serial(&[
        "template-verify",
        support::PROFILE,
        same.to_str().unwrap()
    ])
    .status
    .success());
    assert!(refuses_start(&same), "its timestamp changed too");
    std::fs::remove_dir_all(&same).unwrap();
    // Corrupt bytes, an extra file and a missing file each refuse the copy.
    for (name, change) in [("bytes", 0), ("extra", 1), ("missing", 2)] {
        let dir = scratch(name);
        let data = dir.join("data");
        match change {
            0 => {
                let mut v = std::fs::read(data.join("PG_VERSION")).unwrap();
                v.push(b'\n');
                std::fs::write(data.join("PG_VERSION"), v).unwrap();
            }
            1 => std::fs::write(data.join("unexpected"), b"x").unwrap(),
            _ => std::fs::remove_file(data.join("pg_hba.conf")).unwrap(),
        }
        assert!(support::cluster_py_serial(&[
            "template-state",
            support::PROFILE,
            dir.to_str().unwrap()
        ])
        .status
        .success());
        assert!(refuses_start(&dir), "{name}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn template_from_other_sources_is_invalidated() {
    let dir = scratch("stale");
    let path = dir.join("manifest.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let key_at = text.find("\"key\": \"").unwrap() + 8;
    let mut bytes = text.into_bytes();
    bytes[key_at] = if bytes[key_at] == b'0' { b'1' } else { b'0' };
    std::fs::write(&path, bytes).unwrap();
    let state =
        support::cluster_py_serial(&["template-state", support::PROFILE, dir.to_str().unwrap()]);
    assert!(state.status.success());
    assert_eq!(String::from_utf8(state.stdout).unwrap().trim(), "absent");
    assert!(
        !dir.exists(),
        "a template keyed to other sources is removed"
    );
}
