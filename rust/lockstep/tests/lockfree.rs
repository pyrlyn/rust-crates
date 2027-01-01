//! The lock-free queue and stack from the outside.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;

use lockstep::lockfree::{Popped, Queue, Stack};
use lockstep::ordered::{OrderedMutex, RootToken};

lockstep::levels!(Config);

const PRODUCERS: usize = 4;
const CONSUMERS: usize = 4;
const VALUES: usize = 2_000;

/// A value that says who pushed it and as which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Item {
    producer: usize,
    number: usize,
}

/// Producers push and consumers pop at once. Returns what each consumer took, in its order.
fn exchange(
    push: impl Fn(Item) + Sync,
    pop: impl Fn() -> Option<Popped<Item>> + Sync,
) -> Vec<Vec<Item>> {
    let start = Barrier::new(PRODUCERS + CONSUMERS);
    let taken = AtomicUsize::new(0);
    thread::scope(|scope| {
        for producer in 0..PRODUCERS {
            let (start, push) = (&start, &push);
            scope.spawn(move || {
                start.wait();
                for number in 0..VALUES {
                    push(Item { producer, number });
                }
            });
        }
        let consume = || {
            start.wait();
            let mut items = Vec::new();
            while taken.load(Ordering::Relaxed) < PRODUCERS * VALUES {
                if let Some(item) = pop() {
                    taken.fetch_add(1, Ordering::Relaxed);
                    items.push(*item);
                } else {
                    thread::yield_now();
                }
            }
            items
        };
        let consumers: Vec<_> = (0..CONSUMERS).map(|_| scope.spawn(consume)).collect();
        consumers
            .into_iter()
            .map(|consumer| consumer.join().unwrap())
            .collect()
    })
}

/// Every item that was pushed came out once.
fn assert_complete(taken: &[Vec<Item>]) {
    let mut all: Vec<Item> = taken.iter().flatten().copied().collect();
    all.sort_unstable();
    let pushed: Vec<Item> = (0..PRODUCERS)
        .flat_map(|producer| (0..VALUES).map(move |number| Item { producer, number }))
        .collect();
    assert!(all == pushed, "{} of {} items", all.len(), pushed.len());
}

#[test]
fn a_queue_gives_each_value_once_and_keeps_the_order_of_a_producer() {
    let queue = Queue::new();
    let taken = exchange(|item| queue.push(item), || queue.pop());
    assert!(queue.is_empty());
    assert_complete(&taken);
    for items in &taken {
        let mut last = BTreeMap::new();
        for item in items {
            let before = last.insert(item.producer, item.number);
            assert!(before < Some(item.number), "{before:?} before {item:?}");
        }
    }
}

#[test]
fn a_stack_gives_each_value_once() {
    let stack = Stack::new();
    let taken = exchange(|item| stack.push(item), || stack.pop());
    assert!(stack.is_empty());
    assert_complete(&taken);
}

#[test]
fn a_queue_is_first_in_first_out_and_a_stack_last_in_first_out() {
    let (queue, stack) = (Queue::new(), Stack::default());
    for value in 1..=3 {
        queue.push(value);
        stack.push(value);
    }
    let queue: Vec<u32> = std::iter::from_fn(|| queue.pop().map(|value| *value)).collect();
    let stack: Vec<u32> = std::iter::from_fn(|| stack.pop().map(|value| *value)).collect();
    assert_eq!(queue, [1, 2, 3]);
    assert_eq!(stack, [3, 2, 1]);
}

#[test]
fn a_popped_value_stays_readable_while_others_go_on() {
    let queue: Queue<String> = ["a", "b"].map(str::to_owned).into_iter().collect();
    let first = queue.pop().unwrap();
    thread::scope(|scope| {
        scope.spawn(|| {
            assert_eq!(*queue.pop().unwrap(), "b");
            queue.push("c".to_owned());
        });
    });
    drop(queue);
    assert_eq!(*first, "a");
    assert_eq!(format!("{first} {first:?}"), r#"a "a""#);
}

#[test]
fn a_thread_that_holds_a_lock_can_use_them() {
    let config = OrderedMutex::<Config, _>::new(7);
    let queue = Queue::new();
    let mut root = RootToken::take().unwrap();
    let (held, _token) = config.lock(&mut root).unwrap();
    thread::scope(|scope| {
        scope.spawn(|| queue.push(1));
    });
    assert_eq!(*held + *queue.pop().unwrap(), 8);
    assert_eq!(format!("{queue:?}"), "Queue { is_empty: true }");
}
