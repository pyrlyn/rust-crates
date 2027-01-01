//! Locks taken outside lockstep, for `tests/outside_locks.rs`: clippy must reject each of them.

fn main() {
    let _ = std::sync::Mutex::new(());
    let _ = std::sync::RwLock::new(());
    let _ = parking_lot::Mutex::new(());
    let _ = parking_lot::FairMutex::new(());
    let _ = parking_lot::ReentrantMutex::new(());
    let _ = parking_lot::RwLock::new(());
}
