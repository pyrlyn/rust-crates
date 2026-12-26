//! Input that would build a broken index is refused: parameters, dimensions, components.

mod common;

use sqlitex_vector::{Params, VecDb};

const DIM: usize = 8;

fn try_open(dir: &tempfile::TempDir, dim: usize, params: Params) -> sqlitex_vector::Result<VecDb> {
    VecDb::open(dir.path().join("v.db").to_str().unwrap(), dim, params)
}

#[test]
fn unusable_params_are_refused_on_open() {
    let dir = tempfile::tempdir().unwrap();
    for m in [0, 1, 32_768, usize::MAX] {
        let p = Params {
            m,
            ..Params::default()
        };
        let err = try_open(&dir, DIM, p).unwrap_err();
        assert!(err.to_string().contains("`m`"), "m = {m}: {err}");
    }
    let p = Params {
        ef_construction: 0,
        ..Params::default()
    };
    let err = try_open(&dir, DIM, p).unwrap_err();
    assert!(err.to_string().contains("`ef_construction`"), "{err}");
    let err = try_open(&dir, 0, Params::default()).unwrap_err();
    assert!(err.to_string().contains("dim"), "{err}");
    assert!(!dir.path().join("v.db").exists(), "nothing was created");
}

#[test]
fn smallest_m_still_finds_vectors() {
    let data = common::vecs(500, DIM, 2);
    let dir = tempfile::tempdir().unwrap();
    let p = Params {
        m: 2,
        ..Params::default()
    };
    let db = try_open(&dir, DIM, p).unwrap();
    for (i, v) in data.iter().enumerate() {
        db.insert(i as u64, v).unwrap();
    }
    let found = (0..500)
        .filter(|&i| db.search(&data[i], 1)[0].0 == i as u64)
        .count();
    assert!(found >= 400, "{found}/500");
}

#[test]
fn non_finite_vectors_are_refused() {
    let data = common::vecs(100, DIM, 1);
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    for (i, v) in data.iter().enumerate() {
        db.insert(i as u64, v).unwrap();
    }
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX] {
        let bad = [x; DIM];
        assert!(db.insert(999, &bad).is_err(), "{x}");
        let batch = [&data[0][..], &bad].concat();
        assert!(db.insert_batch(&[998, 999], &batch).is_err(), "{x}");
        assert!(db.search(&bad, 3).is_empty(), "{x}");
    }
    assert_eq!(db.len(), 100, "nothing of a refused batch is inserted");
    assert!(db.search(&data[0], 100).iter().all(|h| h.1.is_finite()));
}

#[test]
fn query_of_another_dimension_has_no_hits() {
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    db.insert(1, &[1.0; DIM]).unwrap();
    assert!(db.search(&[1.0; DIM - 1], 1).is_empty());
    assert!(db.search(&[1.0; DIM + 1], 1).is_empty());
    assert_eq!(db.search(&[1.0; DIM], 1).len(), 1);
}

#[test]
fn a_filter_may_search_the_index() {
    let data = common::vecs(300, DIM, 4);
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    for (i, v) in data.iter().enumerate() {
        db.insert(i as u64, v).unwrap();
    }
    // Keeps ids whose own vector finds itself first.
    let hits = db.search_filtered(&data[0], 5, |id| {
        db.search(&data[id as usize], 1)[0].0 == id
    });
    assert_eq!(hits.len(), 5);
    assert_eq!(hits[0].0, 0);
}

#[test]
fn new_files_use_16_kib_pages() {
    let dir = tempfile::tempdir().unwrap();
    let db = common::open(&dir, DIM, Params::default());
    db.insert(1, &[1.0; DIM]).unwrap();
    db.save().unwrap();
    drop(db);
    let head = std::fs::read(dir.path().join("v.db")).unwrap();
    assert_eq!(u16::from_be_bytes([head[16], head[17]]), 16_384);
}
