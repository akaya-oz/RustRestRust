# Low-Latency Programming in Rust

Low latency means reducing the time between receiving an event and responding
to it. In a trading system, that might mean reading a market-data update,
changing an order book, and deciding what to do next.

Rust gives you control over memory layout and avoids a garbage collector, but
Rust code is not automatically fast. The shape of your data, the work done per
event, the compiler, and the hardware all matter. Treat the ideas below as
hypotheses to measure, not rules to apply blindly.

## 1. CPU cache and cache locality

The CPU is much faster at reading data already in its small **cache** than at
fetching data from main memory. When it loads one memory location, it usually
brings nearby bytes too. Code has good **cache locality** when it accesses
nearby data close together in time.

A `Vec<T>` stores its elements contiguously, so walking through it is often
cache-friendly:

```rust
struct Order {
    price_ticks: i64,
    quantity: u32,
}

fn total_quantity(orders: &[Order]) -> u64 {
    let mut total = 0;
    for order in orders {
        total += u64::from(order.quantity);
    }
    total
}
```

By contrast, a collection of separately allocated objects connected by
pointers may require the CPU to jump around memory. Those jumps can cause more
cache misses. Prefer simple, contiguous data when it fits the work you need to
do.

**Mental picture:** scanning rows laid out next to each other is like reading
pages in order; following pointers scattered around memory is like searching
for each page in a different room.

## 2. Memory allocation overhead

An **allocation** asks Rust's allocator for a region of memory, usually on the
heap. The allocator has to find and manage that region; later, the memory must
be released or reused. This work takes time, and repeated allocations can add
variability to a hot path. The memory may also end up less local in the CPU
cache. Allocations are not automatically bad: the cost depends on the allocator,
size, frequency, and the rest of the program.

For example, `Vec::new()` starts with no element buffer. Pushing the first item
requires storage, and pushing past a vector's capacity requires it to grow.
Growth may allocate a larger buffer and move the existing elements. Rust does
not promise a particular growth factor, so code should rely on `capacity`,
not on a guessed number of pushes:

```rust
fn allocate_for_each_event(events: &[u64]) -> u64 {
    let mut total = 0;
    for &event in events {
        let mut changes = Vec::new();
        changes.push(event); // Needs a heap buffer for this event.
        total += changes[0];
    }
    total
}
```

In an event loop, making a fresh vector like this can mean repeated allocation
and release. If the required space is known or has a reasonable upper bound,
reserve it once and reuse the vector:

```rust
fn reuse_buffer(events: &[u64]) -> u64 {
    let mut changes = Vec::with_capacity(1);
    let mut total = 0;

    for &event in events {
        changes.clear(); // Sets length to zero; keeps the vector's buffer.
        changes.push(event); // No buffer growth while capacity is sufficient.
        total += changes[0];
    }
    total
}
```

`Vec::with_capacity(1)` reserves room for at least one element. `clear()` keeps
that outer buffer, and `push()` can reuse it while the length stays within the
capacity. Reserving too little can still cause later growth; reserving far too
much wastes memory. In real code, reuse a scratch buffer only when it fits the
program's ownership and concurrency design.

The same idea can apply to strings and byte buffers: reserve enough space, then
clear and refill them. But clearing a collection drops its elements. If those
elements own heap memory (for example, `String`s), dropping them may release
their separate buffers even though the outer `Vec` keeps its own allocation.

This example shows the basic reuse pattern for a more realistic event loop:

```rust
let mut changed_orders = Vec::with_capacity(128);

for event in events {
    changed_orders.clear();
    apply_event(event, &mut changed_orders);
    process_changes(&changed_orders);
}
```

This can avoid repeatedly growing `changed_orders`, as long as it does not
exceed its capacity. It does not prevent allocations made inside
`apply_event` or by values stored in the vector. Measure allocation frequency
and end-to-end latency before building a custom allocator or complicated
memory pool; simpler reuse is often easier to reason about.

## 3. Stack versus heap

The **stack** is used for function calls and local values with a known size. The
**heap** holds values that need to be allocated dynamically or live beyond a
single local scope. A `Vec<T>` value itself contains a pointer, length, and
capacity; its elements live in a heap buffer.

```rust
let small_array = [0_u32; 8]; // Fixed-size value, usually stored inline.
let dynamic_values = vec![0_u32; 8]; // Vec header is local; elements are on the heap.
let separately_owned = Box::new(42_u32); // The boxed value is on the heap.
```

“Usually stored inline” is intentional: the compiler may keep values in
registers or optimize their storage. The important distinction is that `Vec`
and `Box` use heap allocation, which has a cost. Stack space is limited too,
so very large local arrays can be a problem. Do not move large values to the
heap without measuring; that replaces one possible cost with allocation and
indirection.

For low-latency code, prefer an array when the size is small and known in advance. Use a Vec when the size varies; you can reuse it or reserve capacity to avoid repeated allocations. The actual performance difference depends on how you use the data, so benchmark the hot path.

## 4. Data-oriented design

Data-oriented design starts with the question: **what data does this operation
actually need, and how is that data laid out?** Keep frequently used fields
compact and together; **avoid loading cold, rarely used data in a hot loop.**

If a calculation only needs prices and quantities, an array-of-structs layout
(`Vec<Order>`) is straightforward. If it processes millions of prices without
using the rest of each order, separate arrays (a struct-of-arrays layout) may
avoid loading unused fields:

```rust
struct OrderColumns {
    prices: Vec<i64>,
    quantities: Vec<u32>,
}

fn total_quantity_at_or_above(
    orders: &OrderColumns,
    minimum_price: i64,
) -> u64 {
    let mut total = 0;
    for (&price, &quantity) in orders.prices.iter().zip(&orders.quantities) {
        if price >= minimum_price {
            total += u64::from(quantity);
        }
    }
    total
}
```

This layout can be useful when the hot operation uses only a few columns. It
also means keeping the vectors in sync and can be less convenient when each
operation needs every field. Choose a layout based on the workload, then
benchmark it.

## 5. Avoiding unnecessary copies

Passing a reference lets a function inspect data without taking ownership or
cloning it:

```rust
fn inspect_order(order: &Order) {
    println!("price: {}", order.price_ticks);
}

let orders = vec![
    Order { price_ticks: 10_000, quantity: 5 },
    Order { price_ticks: 10_005, quantity: 2 },
];

for order in &orders {
    inspect_order(order); // Borrows each order; does not clone it.
}
```

In Rust, moving a `Vec` transfers its small pointer/length/capacity handle; it
does not copy every element. Calling `.clone()` on a `Vec<Order>`, however,
clones its elements into another allocation. Avoid cloning large data just to
pass it to a function.

References are not automatically faster in every case: copying a tiny integer
can be cheaper and simpler than managing an indirect access. Use references to
avoid needless ownership and deep copies, not as a performance ritual.

## 6. Branch prediction

An `if` statement can make the CPU choose between paths. Modern CPUs try to
predict which path will run. If a branch is usually taken (or usually not
taken), prediction is often easier than when its outcome is irregular.

```rust
fn sum_large_values(values: &[u32], threshold: u32) -> u64 {
    let mut sum = 0;
    for &value in values {
        if value >= threshold {
            sum += u64::from(value);
        }
    }
    sum
}
```

If most values are on the same side of `threshold`, this branch may be easy to
predict. If values are unpredictably mixed, the CPU may sometimes guess wrong
and need to redo work. The impact depends on the processor and surrounding
code.

Do not rewrite clear code into “branchless” tricks automatically. The compiler
may already optimize it, and a branchless version can be slower or harder to
maintain. If profiling points to branch mispredictions, test alternatives with
representative data.

Real predictors are sophisticated: they use patterns and history, not just the previous result. Also, the Rust compiler may generate instructions without a branch for a particular if.

For low-latency code, keep the readable version first. If profiling shows branch mispredictions matter, benchmark alternatives using realistic order data. Don’t assume removing an if will make the code faster.

## 7. False sharing

When multiple CPU cores update different variables, you might expect them not
to interfere. But if those variables occupy the same cache line, the cores
can repeatedly invalidate each other's cached copies. This is called **false
sharing**: the variables are logically separate but physically close together.

For example, separate counters updated by separate threads could be placed
next to each other. One possible way to separate them is an aligned wrapper:

```rust
use std::sync::atomic::AtomicU64;

#[repr(align(64))]
struct CachePadded<T>(T);

struct Counters {
    buys: CachePadded<AtomicU64>,
    sells: CachePadded<AtomicU64>,
}
```

Here `64` is a commonly used cache-line size, not a universal hardware
guarantee. Padding also consumes memory and can make other access patterns
worse. Consider it only after profiling a multi-threaded workload; per-thread
counters combined later can be another option.

## 8. Memory alignment

A value's **alignment** is the address boundary it must satisfy. For example,
a type with alignment 8 must start at an address divisible by 8. Compilers
insert padding where needed so fields can be accessed correctly and
efficiently.

You can inspect a type's size and alignment:

```rust
use std::mem::{align_of, size_of};

println!("size: {}", size_of::<Order>());
println!("alignment: {}", align_of::<Order>());
```

If a particular type needs stronger alignment, Rust lets you request a
minimum:

```rust
#[repr(align(64))]
struct AlignedBuffer([u8; 64]);
```

Alignment is not the same as “make everything 64 bytes.” Excessive padding
uses memory and can hurt cache use. Also, Rust's default struct field layout
is not a stable promise about field order; use `#[repr(C)]` when a defined
C-compatible layout is specifically required. Avoid `#[repr(packed)]` unless
you understand its constraints, especially around references to unaligned
fields.

## 9. A practical way to apply these ideas

For a low-latency event-processing path:

1. Keep the hot path small: parse the event, update the necessary state, and
   avoid unrelated work there.
2. Prefer contiguous data and reuse buffers when profiling shows allocation
   or cache misses are costly.
3. Borrow data when that avoids an unnecessary deep copy; do not fear cheap
   moves or tiny copies.
4. Consider branch behavior, alignment, and false sharing only when the
   workload and measurements point to them.
5. Benchmark optimized builds using representative inputs. Look at tail
   latency (such as p99), not only average time: a rare slow event may matter.

The goal is not to minimize every instruction or allocation at any cost. It is
to make the work predictable and efficient while keeping the code correct and
understandable.