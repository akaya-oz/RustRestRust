# Rust Skills: Concurrency and Data Structures

These are starting points for processing market events. Correctness comes
first; measure before assuming any approach is low latency.

## Concurrency

### `std::thread`

A thread runs work concurrently. `join()` waits for it and returns its result
or an error if it panicked.

```rust
use std::thread;

let worker = thread::spawn(|| 2 + 3);
let result = worker.join().expect("worker panicked");
assert_eq!(result, 5);
```

### `std::sync::mpsc`: message passing

An **mpsc** channel has multiple possible producers and one consumer. Senders
move messages to the receiver instead of directly sharing mutable data.

```rust
use std::{sync::mpsc, thread};

let (tx, rx) = mpsc::channel();
let worker = thread::spawn(move || {
    tx.send(100_u64).expect("receiver disconnected");
});

let price = rx.recv().expect("sender disconnected");
worker.join().expect("worker panicked");
assert_eq!(price, 100);
```

`recv()` blocks until a message arrives or all senders disconnect. The default
`channel()` is unbounded; `sync_channel(capacity)` is bounded and sending may
block when full. Neither should be assumed to have a particular latency without
measurement.

### `Arc<T>` and `Mutex<T>`

`Arc<T>` means **atomically reference-counted** ownership. `Arc::clone(&value)`
creates another owner of the same value; it does not clone the value itself.
The value is dropped when its last `Arc` owner is dropped. The atomic reference
count makes sharing ownership thread-safe, but does not by itself make the
contained value safe to modify.

`Mutex<T>` protects mutable state: a thread must acquire the lock before it
accesses the value, and only one thread can hold that lock at a time. Combining
them gives multiple threads ownership of the same protected value:

```rust
use std::{sync::{Arc, Mutex}, thread};

fn main() {
    let prices = Arc::new(Mutex::new(Vec::<i64>::new()));
    let worker_prices = Arc::clone(&prices);

    let worker = thread::spawn(move || {
        let mut locked_prices = worker_prices.lock().expect("mutex poisoned");
        locked_prices.push(10_005);
    }); // The lock is released when locked_prices is dropped.

    worker.join().expect("worker panicked");
    let locked_prices = prices.lock().expect("mutex poisoned");
    assert_eq!(locked_prices.as_slice(), &[10_005]);
}
```

The worker receives an `Arc` clone through `move`; the main thread keeps its
own `Arc`. Both point to the same `Mutex<Vec<i64>>`. `lock()` returns a guard
that grants access to the vector and releases the lock when dropped. `join()`
waits for the worker before the main thread reads the result.

A mutex can become **poisoned** if a thread panics while holding its lock;
the example reports that as an error via `expect`. Keep the guarded section
short to reduce time other threads might spend waiting.

### Atomic variables and `Ordering`

An `AtomicU64` can update a shared integer atomically without a mutex:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

let count = AtomicU64::new(0);
count.fetch_add(1, Ordering::Relaxed);
assert_eq!(count.load(Ordering::Relaxed), 1);
```

For a counter shared between threads, combine the atomic with `Arc`:

```rust
use std::{
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    thread,
};

fn main() {
    let count = Arc::new(AtomicU64::new(0));
    let worker_count = Arc::clone(&count);

    let worker = thread::spawn(move || {
        worker_count.fetch_add(1, Ordering::Relaxed);
    });

    count.fetch_add(1, Ordering::Relaxed);
    worker.join().expect("worker panicked");
    assert_eq!(count.load(Ordering::Relaxed), 2);
}
```

Both threads increment the same counter. `fetch_add` performs each increment
atomically, so an update is not lost; `join()` ensures the worker has finished
before the final read. Unlike `Arc<Mutex<Vec<_>>>`, this protects a single
integer operation rather than a collection of related fields.

`Ordering` controls memory-synchronization guarantees. `Relaxed` makes the
counter operation atomic but does not publish or synchronize other data.
Acquire and Release can coordinate access to other data when used correctly;
`SeqCst` provides stronger ordering guarantees. Choose ordering based on the
whole synchronization protocol, not just speed.

### SPSC queues

**SPSC** means *single producer, single consumer*: one thread sends items and
one receives them, usually in FIFO order. An `mpsc` channel used with one
sender and one receiver has that usage pattern:

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::sync_channel(2);
tx.send(42_u64).expect("receiver disconnected");
assert_eq!(rx.recv().expect("sender disconnected"), 42);
```

This is a channel example, **not** a specialized lock-free SPSC queue.
Purpose-built SPSC queues may use fixed-capacity ring buffers, but their
full-queue behavior and performance depend on the implementation.

### Lock contention

**Lock contention** occurs when threads need the same lock at the same time:
one holds it while others wait. Keep critical sections small, avoid slow work
while holding locks, and consider per-thread state or message passing when
appropriate. More locks or lock-free code are not automatically faster;
measure under realistic load.

## Useful types for market data

- **`VecDeque<T>`:** a FIFO queue. Use `push_back` to add an item and
  `pop_front` to remove the oldest. It can represent orders at one price level.
- **`BTreeMap<K, V>`:** a map sorted by key. Price ticks can be keys and
  `VecDeque`s can hold orders at each level. The highest bid is at the largest
  key; the lowest ask is at the smallest.
- **`Box<T>`:** owns a value allocated on the heap. It can be useful when
  ownership or a fixed-size handle is needed, but allocation and indirection
  have costs.
- **`#[repr(C)]`:** requests C-compatible field layout for interoperability.
  It does not by itself make a type safe to send over a network or guarantee
  identical layout across platforms.
- **`Instant`:** measures elapsed time using a monotonic clock. For example:

  ```rust
  use std::time::Instant;

  let start = Instant::now();
  // Perform the work to measure here.
  let elapsed = start.elapsed();
  println!("Elapsed: {elapsed:?}");
  ```

  A single measurement is not a reliable benchmark: repeat representative work
  in an optimized build and inspect the latency distribution.