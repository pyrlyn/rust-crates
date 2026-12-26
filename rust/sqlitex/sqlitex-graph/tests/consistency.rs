//! The graph never loses a committed write: after a reopen, next to another writing
//! process, across `graph_reload()`, while loading during commits, and with a damaged
//! segment.
#![cfg(not(feature = "loadable"))]
mod common;
use sqlitex_graph::store::load_graph;
use sqlitex_graph::{Connection, DefRow, FileSymbols, RefRow, Store, StoreOptions};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const R: &str = "/r";
const MANUAL: StoreOptions = StoreOptions {
    merge_threshold: usize::MAX,
    auto_merge: false,
};

/// `path` in `root`, defining `def`, which calls every name in `calls`.
fn file_in(root: &str, path: &str, def: &str, calls: &[&str]) -> FileSymbols {
    FileSymbols {
        root: root.into(),
        path: path.into(),
        defs: vec![DefRow {
            name: def.into(),
            kind: "function".into(),
            line: 1,
            end_line: 9,
            ..Default::default()
        }],
        refs: calls
            .iter()
            .map(|c| RefRow {
                name: (*c).into(),
                scope: def.into(),
                kind: "call".into(),
                line: 2,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

fn file(path: &str, def: &str, calls: &[&str]) -> FileSymbols {
    file_in(R, path, def, calls)
}

/// `path:scope` of every caller of `name`, as SQL sees it.
fn callers(conn: &Connection, name: &str) -> Vec<String> {
    conn.prepare("SELECT path || ':' || scope FROM graph_callers(?1, ?2)")
        .unwrap()
        .query_map([name, R], |r| r.get(0))
        .unwrap()
        .map(|r| r.unwrap())
        .collect()
}

/// The store's graph equals a rebuild from the tables.
fn assert_matches_tables(s: &Store, path: &Path, root: &str) {
    let id = s.graph.root_id(root).unwrap();
    let conn = Connection::open(path).unwrap();
    assert_eq!(
        common::dump(&s.graph.snapshot(id).unwrap()),
        common::base_edges(&conn, id)
    );
}

#[test]
fn a_write_during_the_first_merge_after_a_reopen_stays() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    {
        let s = Store::open_with(&path, MANUAL).unwrap();
        s.upsert_file(&file("z.rs", "z", &["q"])).unwrap();
        s.merge_now(s.graph.root_id(R).unwrap()).unwrap();
        for i in 0..50 {
            s.upsert_file(&file(&format!("f{i}.rs"), &format!("f{i}"), &["hot"]))
                .unwrap();
        }
    }
    {
        let s = Store::open_with(&path, MANUAL).unwrap();
        let root = s.graph.root_id(R).unwrap();
        // A merge folds this snapshot while the next write arrives.
        let snap = s.graph.snapshot(root).unwrap();
        assert_eq!(snap.delta.ops.len(), 50, "replayed from the tables");
        let base = snap.compact();
        s.upsert_file(&file("late.rs", "late", &["cold"])).unwrap();
        assert!(s.graph.install_merged(root, &snap, base));
        assert_eq!(callers(&s.reader().unwrap(), "cold"), ["late.rs:late"]);
        // The next segment covers the late write's generation, so it must hold the write.
        s.upsert_file(&file("later.rs", "later", &["x"])).unwrap();
        s.merge_now(root).unwrap();
        assert_matches_tables(&s, &path, R);
    }
    let s = Store::open_with(&path, MANUAL).unwrap();
    assert_eq!(callers(&s.reader().unwrap(), "cold"), ["late.rs:late"]);
    assert_matches_tables(&s, &path, R);
}

const CHILD_DB: &str = "SQLITEX_GRAPH_TEST_CHILD_DB";

/// Not a test of its own: `write_from_another_process` runs it in a child process.
#[test]
fn child_writer() {
    let Some(path) = std::env::var_os(CHILD_DB) else {
        return;
    };
    let s = Store::open_with(path.as_ref(), MANUAL).unwrap();
    s.upsert_file(&file("b.rs", "b", &["x", "only_in_child"]))
        .unwrap();
    s.upsert_file(&file("shared.rs", "shared", &["new_target"]))
        .unwrap();
    s.upsert_file(&file_in("/other", "o.rs", "o", &["x"]))
        .unwrap();
}

fn write_from_another_process(path: &Path) {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["child_writer", "--exact"])
        .env(CHILD_DB, path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn files_of_another_process_enter_the_graph_with_the_next_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    let check = |s: &Store| {
        let r = s.reader().unwrap();
        assert_eq!(callers(&r, "x"), ["a.rs:a", "b.rs:b", "c.rs:c"]);
        assert_eq!(callers(&r, "only_in_child"), ["b.rs:b"]);
        assert_eq!(callers(&r, "new_target"), ["shared.rs:shared"]);
        assert!(
            callers(&r, "old_target").is_empty(),
            "replaced by the child"
        );
        assert_matches_tables(s, &path, R);
        assert_matches_tables(s, &path, "/other");
    };
    {
        let s = Store::open_with(&path, MANUAL).unwrap();
        s.upsert_file(&file("a.rs", "a", &["x"])).unwrap();
        s.upsert_file(&file("shared.rs", "shared", &["old_target"]))
            .unwrap();
        write_from_another_process(&path);
        s.upsert_file(&file("c.rs", "c", &["x"])).unwrap();
        check(&s);
        s.merge_now(s.graph.root_id(R).unwrap()).unwrap();
        check(&s);
    }
    check(&Store::open_with(&path, MANUAL).unwrap());
}

#[test]
fn reload_refreshes_every_connection_and_keeps_them_on_one_graph() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    let s = Store::open_with(&path, MANUAL).unwrap();
    s.upsert_file(&file("a.rs", "a", &["x"])).unwrap();
    let reader = s.reader().unwrap();
    let host = Connection::open(&path).unwrap();
    sqlitex_graph::register(&host).unwrap();
    assert_eq!(callers(&host, "x"), ["a.rs:a"]);

    write_from_another_process(&path);
    for (reloading, name) in [(&reader, "reader"), (&host, "registered")] {
        let _: i64 = reloading
            .query_row("SELECT graph_reload()", [], |r| r.get(0))
            .unwrap();
        for conn in [&reader, &host] {
            assert_eq!(callers(conn, "x"), ["a.rs:a", "b.rs:b"], "{name}");
        }
    }
    s.upsert_file(&file("c.rs", "c", &["x"])).unwrap();
    for conn in [&reader, &host] {
        assert_eq!(callers(conn, "x"), ["a.rs:a", "b.rs:b", "c.rs:c"]);
    }
}

#[test]
fn a_merge_overtaken_by_a_reload_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    let s = Store::open_with(&path, MANUAL).unwrap();
    s.upsert_file(&file("a.rs", "a", &["x"])).unwrap();
    let root = s.graph.root_id(R).unwrap();
    let snap = s.graph.snapshot(root).unwrap();
    write_from_another_process(&path);
    let _: i64 = s
        .reader()
        .unwrap()
        .query_row("SELECT graph_reload()", [], |r| r.get(0))
        .unwrap();
    assert!(!s.graph.install_merged(root, &snap, snap.compact()));
    assert_matches_tables(&s, &path, R);
}

#[test]
fn stores_of_one_process_share_the_graph() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    let a = Store::open_with(&path, MANUAL).unwrap();
    a.upsert_file(&file("a.rs", "a", &["x"])).unwrap();
    let b = Store::open_with(&path, MANUAL).unwrap();
    assert!(Arc::ptr_eq(&a.graph, &b.graph));
    std::thread::scope(|sc| {
        for (s, t) in [(&a, "a"), (&b, "b")] {
            sc.spawn(move || {
                for i in 0..40 {
                    s.upsert_file(&file(&format!("{t}{i}.rs"), &format!("{t}{i}"), &["y"]))
                        .unwrap();
                }
            });
        }
    });
    assert_eq!(callers(&a.reader().unwrap(), "y").len(), 80);
    assert_matches_tables(&b, &path, R);
}

#[test]
fn a_graph_loaded_during_commits_is_one_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    let s = Store::open_with(&path, MANUAL).unwrap();
    for i in 0..200 {
        s.upsert_file(&file(&format!("f{i}.rs"), &format!("f{i}"), &["x", "y"]))
            .unwrap();
    }
    let done = AtomicBool::new(false);
    std::thread::scope(|sc| {
        sc.spawn(|| {
            for i in 200..800 {
                s.upsert_file(&file(&format!("f{i}.rs"), &format!("f{i}"), &["x", "y"]))
                    .unwrap();
            }
            done.store(true, Ordering::Relaxed);
        });
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA busy_timeout=10000").unwrap();
        while !done.load(Ordering::Relaxed) {
            let g = load_graph(&conn).unwrap();
            let dict = g.dict.load_full();
            for (f, scope) in g.callers(g.root_id(R).unwrap(), "x") {
                assert!(
                    !dict.path(f).is_empty(),
                    "file {f} is not in the dictionary"
                );
                assert!(!dict.name(scope).is_empty(), "scope {scope} is unknown");
            }
        }
    });
}

#[test]
fn a_damaged_segment_is_rebuilt_from_the_tables() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.db");
    {
        let s = Store::open_with(&path, MANUAL).unwrap();
        for i in 0..5 {
            s.upsert_file(&file(&format!("f{i}.rs"), &format!("f{i}"), &["x"]))
                .unwrap();
        }
        s.merge_now(s.graph.root_id(R).unwrap()).unwrap();
    }
    for damage in [
        "UPDATE graph_segments SET data=substr(data, 1, length(data)-3) WHERE part='users'",
        "UPDATE graph_segments SET data=substr(data, 1, 20) WHERE part='callees'",
        "UPDATE graph_segments SET data=(SELECT data FROM graph_segments WHERE part='filedefs') WHERE part='users'",
        "UPDATE graph_segments SET gen=gen-1 WHERE part='users'",
        "DELETE FROM graph_segments WHERE part='filedefs'",
    ] {
        Connection::open(&path)
            .unwrap()
            .execute_batch(damage)
            .unwrap();
        let s = Store::open_with(&path, MANUAL).unwrap();
        assert_eq!(callers(&s.reader().unwrap(), "x").len(), 5, "{damage}");
        assert_matches_tables(&s, &path, R);
        // The next merge stores good segments again.
        s.upsert_file(&file("f0.rs", "f0", &["x"])).unwrap();
        s.merge_now(s.graph.root_id(R).unwrap()).unwrap();
    }
}

#[test]
fn a_panicking_merge_does_not_stop_later_ones() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open_with(&dir.path().join("a.db"), MANUAL).unwrap();
    s.upsert_file(&file("a.rs", "a", &["x"])).unwrap();
    let graph = s.graph.clone();
    // A poisoned writer lock makes the merge thread panic when it installs its base.
    let poisoned = std::thread::spawn(move || {
        let _held = graph.writer.lock().unwrap();
        panic!("poison the writer lock (expected)");
    });
    assert!(poisoned.join().is_err());
    let root = s.graph.root_id(R).unwrap();
    assert!(s.spawn_merge(root).unwrap().join().is_err());
    assert!(
        s.spawn_merge(root).is_some(),
        "the panicked merge still counts as running"
    );
}
