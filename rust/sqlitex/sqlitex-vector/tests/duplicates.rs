//! Equal vectors (repeated texts, re-indexed documents) stay searchable and do not cut
//! the graph apart, however many copies there are.

mod common;

use std::collections::HashSet;

use sqlitex_vector::{Params, Quant};

const DIM: usize = 32;
const MODES: [Quant; 3] = [Quant::F32, Quant::I8, Quant::I8Rerank];

fn params(quant: Quant) -> Params {
    Params {
        quant,
        ..Params::default()
    }
}

#[test]
fn many_copies_are_all_found_and_leave_the_rest_reachable() {
    let data = common::vecs(2500, DIM, 7);
    let repeated = data[5].clone();
    for quant in MODES {
        let dir = tempfile::tempdir().unwrap();
        let db = common::open(&dir, DIM, params(quant));
        for (i, v) in data[..2000].iter().enumerate() {
            db.insert(i as u64, v).unwrap();
        }
        for id in 0..300 {
            db.insert(100_000 + id, &repeated).unwrap();
        }
        // Inserted after the copies, next to them in the arena but not in space.
        for (i, v) in data.iter().enumerate().skip(2000) {
            db.insert(i as u64, v).unwrap();
        }
        let copies = |hits: &[(u64, f32)]| {
            let ids: HashSet<u64> = hits.iter().map(|h| h.0).collect();
            ids.iter().filter(|&&i| i == 5 || i >= 100_000).count()
        };
        assert_eq!(copies(&db.search(&repeated, 10)), 10, "{quant:?}");
        assert_eq!(copies(&db.search(&repeated, 301)), 301, "{quant:?}");
        let found = (0..2500)
            .filter(|&i| i != 5 && db.search(&data[i], 1)[0].0 == i as u64)
            .count();
        assert!(found >= 2450, "{quant:?}: {found}/2499");
    }
}

#[test]
fn repeated_delete_and_insert_of_one_document_keeps_it_searchable() {
    let data = common::vecs(1500, DIM, 7);
    for quant in MODES {
        let dir = tempfile::tempdir().unwrap();
        let mut db = common::open(&dir, DIM, params(quant));
        for (i, v) in data.iter().enumerate() {
            db.insert(i as u64, v).unwrap();
        }
        for round in 0..300 {
            assert_eq!(db.delete(&[5]), 1);
            db.insert(5, &data[5]).unwrap();
            if [40, 299].contains(&round) {
                let hits = db.search(&data[5], 10);
                assert_eq!(hits.len(), 10, "{quant:?}, round {round}");
                assert_eq!(hits[0].0, 5, "{quant:?}, round {round}");
            }
        }
        let before = db.search(&data[5], 10);
        db.save().unwrap();
        drop(db);
        db = common::open(&dir, DIM, params(quant));
        assert_eq!(db.tombstones(), 300);
        assert_eq!(db.search(&data[5], 10), before, "{quant:?}: after a reopen");
        db.compact().unwrap();
        assert_eq!(db.len(), 1500);
        assert_eq!(db.search(&data[5], 10)[0].0, 5, "{quant:?}: compacted");
    }
}

#[test]
fn scaled_copies_count_as_equal() {
    let data = common::vecs(1500, DIM, 21);
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    for (i, v) in data.iter().enumerate() {
        db.insert(i as u64, v).unwrap();
    }
    // Cosine ignores length, so these differ from `data[9]` by rounding only.
    for id in 0..200u32 {
        let k = 0.1 + id as f32 * 0.37;
        let v: Vec<f32> = data[9].iter().map(|x| x * k).collect();
        db.insert(10_000 + u64::from(id), &v).unwrap();
    }
    let hits = db.search(&data[9], 50);
    assert_eq!(hits.len(), 50);
    assert!(
        hits.iter().all(|h| h.0 == 9 || h.0 >= 10_000),
        "another vector ranked above a copy: {hits:?}"
    );
}

#[test]
fn copies_inserted_from_many_threads_are_all_found() {
    let data = common::vecs(1200, DIM, 33);
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    for (i, v) in data[..1100].iter().enumerate() {
        db.insert(i as u64, v).unwrap();
    }
    std::thread::scope(|s| {
        for t in 0..8u64 {
            let (db, v) = (&db, &data[1150]);
            s.spawn(move || {
                for i in 0..100 {
                    db.insert(10_000 + t * 100 + i, v).unwrap();
                }
            });
        }
    });
    let ids: HashSet<u64> = db.search(&data[1150], 800).iter().map(|h| h.0).collect();
    assert_eq!(ids, (10_000..10_800).collect::<HashSet<u64>>());
}
