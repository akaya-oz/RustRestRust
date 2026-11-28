# Common Rust Types for an Order

An order usually needs an identifier, a market symbol, a side, an order kind,
a quantity, and sometimes a price and timestamp. A simple Rust model could be:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OrderKind {
    Market,
    Limit { price_ticks: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Order {
    id: u64,
    symbol_id: u32,
    side: Side,
    kind: OrderKind,
    quantity: u64,
    timestamp_ns: u64,
}
```

## Why these types?

- **`Side` and `OrderKind` are enums.** They make the available choices clear:
  an order is a buy or sell, and it can be market or limit. A limit order
  carries its price; a market order does not need a limit price.
- **Price is an integer number of ticks.** If the minimum price increment is
  $0.01, then a price of $100.05 is `10_005` ticks. Integer prices avoid the
  rounding surprises that can happen with binary floating-point types such as
  `f64`.
- **Quantity is an integer.** `u64` supports large quantities; `u32` may be
  sufficient when the venue's limits guarantee smaller values. Choose based
  on the units and limits of the instrument and venue.
- **IDs are integers.** A numeric `symbol_id` can be more compact to pass around
  than repeating a symbol string in every order. The program can map IDs to
  names elsewhere.
- **Timestamp units must be explicit.** Here `timestamp_ns` means a timestamp
  represented in nanoseconds, but the epoch or clock source must also be
  defined by the feed or application. For measuring local elapsed time in Rust,
  `std::time::Instant` is usually more appropriate than a wall-clock timestamp.

This is a teaching example, not a universal exchange schema. Real systems need
to match their venue's price increments, quantity limits, identifier rules,
timestamp format, and supported order instructions.

# Branch Prediction

When a CPU encounters a conditional branch, it can predict which path will
run and start executing that path before the condition is known:

```rust
if price >= minimum_price {
    total += quantity;
}
```

If the prediction is correct, the CPU can continue. If it is wrong, the CPU
discards the speculative work and follows the correct path; this delay is
called a **branch misprediction**.

For example, a condition that is almost always true may be easier to predict
than one whose outcomes are irregular. Real processors use sophisticated
history-based predictors, so the exact pattern and processor matter. The
compiler may also generate code without a branch for a particular `if`.

Keep the readable version first. If profiling shows that mispredictions matter,
benchmark alternatives with realistic data rather than assuming that removing
an `if` makes the code faster.

# False Sharing

CPU caches manage memory in blocks called **cache lines**, often 64 bytes.
False sharing occurs when different cores repeatedly update separate variables
that happen to be in the same cache line:

```text
One cache line:
+-----------------------+-----------------------+
| buy counter           | sell counter          |
| updated by core 1     | updated by core 2     |
+-----------------------+-----------------------+
```

Even though the counters are distinct, writing either one can invalidate the
other core's cached copy of the entire line. The cores must repeatedly obtain
ownership of the line, creating overhead. This is a performance problem, not
necessarily a correctness problem.

## Separating shared counters

One possible fix is to align each counter so they occupy separate lines on a
machine with 64-byte cache lines:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

#[repr(align(64))]
struct PaddedCounter(AtomicU64);

struct Counters {
    buys: PaddedCounter,
    sells: PaddedCounter,
}

fn record_buy(counters: &Counters) {
    counters.buys.0.fetch_add(1, Ordering::Relaxed);
}

fn record_sell(counters: &Counters) {
    counters.sells.0.fetch_add(1, Ordering::Relaxed);
}
```

The counters remain shared and atomic, but the padding can prevent their
updates from interfering through the same cache line. `Relaxed` makes each
increment atomic; it does not synchronize other data. Cache-line sizes vary,
and padding consumes memory, so measure before using it.

## Keeping a counter per thread

Another approach is for each worker to count its own events locally, then
return its count to be combined after the workers finish:

```rust
use std::thread;

fn main() {
    let batches = vec![
        vec![true, false, true],
        vec![false, true, true, true],
    ];

    let workers: Vec<_> = batches
        .into_iter()
        .map(|batch| {
            thread::spawn(move || {
                let mut local_count = 0_u64;
                for is_buy in batch {
                    if is_buy {
                        local_count += 1;
                    }
                }
                local_count
            })
        })
        .collect();

    let total_buys: u64 = workers
        .into_iter()
        .map(|worker| worker.join().expect("worker thread panicked"))
        .sum();

    assert_eq!(total_buys, 5);
    println!("Total buys: {total_buys}");
}
```

Each `local_count` belongs to one worker, so the counting loop does not need
a shared atomic counter. `join()` waits for the worker and returns its result;
the main thread combines the results afterward. This is useful for batch
processing, but the example cannot report a live total while workers are
running. A live or long-running system needs a separate way to periodically
publish and combine counts, with appropriate synchronization.


# Performance

https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html

Ideally, you should

- partition reasonable chunks of work ahead of time,
- let individual threads and tasks deal with their slice of work independently,
- sleep or yield when no work is present,
- design your own APIs for batched operations,
- perform work via batched APIs where available, https://rust-lang.github.io/api-guidelines/checklist.html
- yield within long individual items, or between chunks of batches (see M-YIELD-POINTS),
- exploit CPU caches, temporal and spatial locality.

You should not:

- hot spin to receive individual items faster,
- perform work on individual items if batching is possible,
- do work stealing or similar to balance individual items.

Shared state should only be used if the cost of sharing is less than the cost of re-computation.

cargo fmt --all -- --check
cargo test --lib --offline && cargo bench --bench my_benchmark --offline -- --test
https://doc.rust-lang.org/nomicon/atomics.html?utm_source=chatgpt.com
https://www.youtube.com/watch?v=SbcYv5EQGNM Rwlock, mutex, atomic
https://docs.rs/crossbeam/latest/crossbeam/ ->  Multi-Producer, Multi-Consumer (MPMC), not MPSC (Multi-Producer, Single-Consumer)
https://www.youtube.com/watch?v=neVyRQZ1uvg -> async
https://crates.io/crates/orderbook-rs