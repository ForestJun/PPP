# Rust High-Performance Optimization Demo

This project demonstrates several advanced Rust features and optimization techniques as requested, focusing on modern hardware support, zero-cost abstractions, and lock-free concurrency.

## 1. Memory Layout Optimization (Cache Friendliness)
**File**: `src/memory_layout.rs`

- **Analysis**: Modern CPUs are significantly faster than memory. Cache misses (fetching data from RAM) are a major bottleneck.
- **Solution**: We compare **Array of Structs (AoS)** vs **Struct of Arrays (SoA)**.
    - *AoS* (`Vec<Particle>`) is standard but can lead to cache pollution if you only iterate over one field (e.g., `active` or `x`), loading unused data (`y`, `z`, padding) into the cache line.
    - *SoA* (`ParticlesSoA`) separates fields into distinct vectors. Iterating over just `active` and `x` packs relevant data densely into cache lines, maximizing throughput and SIMD potential.

## 2. Zero-Cost Abstractions & Modern Features
**File**: `src/zero_cost.rs`

- **Analysis**: High-level code should not come with a runtime penalty.
- **Solution**:
    - **Iterators**: We use Rust's functional iterator chains (`.map().sum()`). The compiler optimizes these into efficient loops, often auto-vectorizing them better than manual C-style loops.
    - **Closures**: Rust closures are unboxed and inlined by default, avoiding the overhead of function pointers or virtual calls found in other languages.
    - **Parallel Iterators (`rayon`)**: Leveraging modern multi-core hardware effortlessly. Swapping `iter()` for `par_iter()` distributes work across cores with work-stealing schedulers.

## 3. Lock-Free Data Architecture
**File**: `src/concurrency.rs`

- **Analysis**: Standard `Mutex` locks can cause thread contention, context switching, and priority inversion, halting progress.
- **Solution**: We use `crossbeam::queue::SegQueue`, a Michael-Scott queue variant.
    - It uses atomic operations (Compare-and-Swap) instead of OS-level locks.
    - This ensures that at least one thread is always making progress (lock-free property), significantly reducing latency in high-contention scenarios.

## 4. Rust 1.90+ and Future Features
While the code runs on stable, it is designed with future-proof practices:
- **GATs (Generic Associated Types)**: (Conceptually relevant) For defining complex iterator traits if we were building a library.
- **Const Generics**: Could be used to parameterize the SoA struct sizes for stack allocation.
- **SIMD (Portable SIMD)**: Future Rust versions will stabilize `std::simd`, which SoA layouts are perfectly primed to exploit.

## Running the Demo

```bash
cargo run --release
```

*Note: Always use `--release` for benchmarking, as debug builds lack the compiler optimizations (inlining, vectorization) that make these zero-cost abstractions effective.*
