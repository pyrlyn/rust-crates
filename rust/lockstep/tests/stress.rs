//! Many threads take many locks at once. A deadlock fails the test instead of hanging it.

use std::sync::{mpsc, Arc, Barrier};
use std::thread;
use std::time::Duration;

use lockstep::ordered::{MutexGroup, OrderedMutex, OrderedRwLock, RankedMutex, RootToken};

const THREADS: usize = 16;
const ROUNDS: usize = 3_000;
const RECORDS: usize = 8;
const START: i64 = 1_000;
/// Far more than the rounds need, also on a busy machine.
const LIMIT: Duration = Duration::from_secs(120);

lockstep::levels!(Fee, Account, Record, Log);

/// Money that moves between accounts and between records, under a lock for each of them.
struct Bank {
    fee: OrderedRwLock<Fee, i64>,
    accounts: Vec<OrderedMutex<Account, i64>>,
    records: Vec<RankedMutex<Record, i64>>,
    log: OrderedMutex<Log, usize>,
}

impl Bank {
    fn new() -> Self {
        let ranks = 0..RECORDS as u64;
        Self {
            fee: OrderedRwLock::new(1),
            accounts: (0..RECORDS).map(|_| OrderedMutex::new(START)).collect(),
            records: ranks.map(|rank| RankedMutex::new(rank, START)).collect(),
            log: OrderedMutex::new(0),
        }
    }

    /// One transfer between two accounts and one between two records, with every lock held.
    fn transfer(&self, root: &mut RootToken, from: usize, to: usize) {
        let (fee, mut token) = self.fee.read(root).unwrap();
        let group = MutexGroup::new([&self.accounts[from], &self.accounts[to]]).unwrap();
        let (mut accounts, mut token) = group.lock(&mut token).unwrap();
        *accounts[0] -= *fee;
        *accounts[1] += *fee;

        let (low, high) = (from.min(to), from.max(to));
        let (mut low, mut token) = self.records[low].lock(&mut token).unwrap();
        let (mut high, mut token) = self.records[high].lock(&mut token).unwrap();
        *low -= *fee;
        *high += *fee;

        let (mut log, _token) = self.log.lock(&mut token).unwrap();
        *log += 1;
    }
}

/// Numbers that look random and are the same in every run (xorshift).
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % end as u64) as usize
    }
}

fn work(bank: &Bank, seed: usize) {
    let mut root = RootToken::take().expect("a new thread holds no root token");
    let mut numbers = Numbers(seed as u64 + 1);
    for round in 0..ROUNDS {
        if round % 100 == 0 {
            let (mut fee, _token) = bank.fee.write(&mut root).unwrap();
            *fee = 1 + *fee % 5;
        }
        let from = numbers.below(RECORDS);
        let to = (from + 1 + numbers.below(RECORDS - 1)) % RECORDS;
        bank.transfer(&mut root, from, to);
    }
}

#[test]
fn many_threads_finish_and_lose_nothing() {
    let bank = Arc::new(Bank::new());
    let start = Arc::new(Barrier::new(THREADS));
    let (done, finished) = mpsc::channel();
    let threads: Vec<_> = (0..THREADS)
        .map(|seed| {
            let (bank, start, done) = (Arc::clone(&bank), Arc::clone(&start), done.clone());
            thread::spawn(move || {
                start.wait();
                work(&bank, seed);
                done.send(()).unwrap();
            })
        })
        .collect();
    drop(done);

    for count in 0..THREADS {
        match finished.recv_timeout(LIMIT) {
            Ok(()) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => {
                panic!("deadlock: only {count} of {THREADS} threads finished in {LIMIT:?}")
            }
            // A thread panicked. Joining it below shows that.
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    for thread in threads {
        thread.join().unwrap();
    }

    let bank = Arc::into_inner(bank).expect("every thread is gone");
    let accounts: i64 = bank
        .accounts
        .into_iter()
        .map(|account| account.into_inner().unwrap())
        .sum();
    let records: i64 = bank
        .records
        .into_iter()
        .map(|record| record.into_inner().unwrap())
        .sum();
    assert_eq!(accounts, START * RECORDS as i64);
    assert_eq!(records, START * RECORDS as i64);
    assert_eq!(bank.log.into_inner().unwrap(), THREADS * ROUNDS);
}
