//! A file written by `save` while other threads insert holds a complete graph.

mod common;

use std::sync::atomic::{AtomicBool, Ordering};

use sqlitex_vector::{Params, VecDb};

const DIM: usize = 16;

#[test]
fn file_saved_during_inserts_reopens_and_searches() {
    let data = common::vecs(6000, DIM, 5);
    for round in 0..12 {
        let dir = tempfile::tempdir().unwrap();
        let db = common::open(&dir, DIM, Params::default());
        let copy = dir.path().join("copy.db");
        let stop = AtomicBool::new(false);
        std::thread::scope(|s| {
            for t in 0..3 {
                let (db, data, stop) = (&db, &data, &stop);
                s.spawn(move || {
                    for i in (t..data.len()).step_by(3) {
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        db.insert(i as u64, &data[i]).unwrap();
                    }
                });
            }
            while db.len() < 200 + round * 100 {
                std::thread::yield_now();
            }
            db.save().unwrap();
            // What a crash right after `save` would leave: the checkpointed main file.
            std::fs::copy(dir.path().join("v.db"), &copy).unwrap();
            stop.store(true, Ordering::Relaxed);
        });
        let saved = VecDb::open(copy.to_str().unwrap(), DIM, Params::default()).unwrap();
        assert!(saved.len() >= 200 + round * 100, "{}", saved.len());
        for q in data.iter().take(200) {
            assert_eq!(saved.search(q, 5).len(), 5);
        }
    }
}

#[test]
fn batches_from_two_threads_leave_a_complete_file() {
    let data = common::vecs(4000, DIM, 6);
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    std::thread::scope(|s| {
        for t in 0..2 {
            let (db, data) = (&db, &data);
            s.spawn(move || {
                for (b, rows) in data[t * 2000..(t + 1) * 2000].chunks(250).enumerate() {
                    let first = (t * 2000 + b * 250) as u64;
                    let ids: Vec<u64> = (first..first + rows.len() as u64).collect();
                    db.insert_batch(&ids, &rows.concat()).unwrap();
                }
            });
        }
    });
    drop(db);
    let db = common::open(&dir, DIM, Params::default());
    assert_eq!(db.len(), 4000);
    let found = (0..4000)
        .step_by(20)
        .filter(|&i| db.search(&data[i], 1)[0].0 == i as u64)
        .count();
    assert!(found >= 190, "{found}/200");
}
