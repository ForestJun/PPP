//! Zero-Cost Abstractions Demo
//!
//! This module showcases Rust's ability to use high-level abstractions like Iterators and Closures
//! that compile down to efficient machine code (often equivalent or better than manual loops).

use rayon::prelude::*;
use std::time::Instant;

pub fn run_demo() {
    println!("--- Zero-Cost Abstractions (Iterators & Rayon) ---");

    let data: Vec<i32> = (0..1_000_000).collect();

    // 1. Standard Iterator (Functional Style)
    // Compiles to efficient loop, often auto-vectorized
    let start = Instant::now();
    let sum_iter: i64 = data.iter().map(|&x| x as i64 * 2).sum();
    let duration_iter = start.elapsed();
    println!("Standard Iterator Sum: {} (Time: {:?})", sum_iter, duration_iter);

    // 2. Parallel Iterator (Rayon)
    // Easily utilizes multi-core processors with minimal code change
    let start = Instant::now();
    let sum_par: i64 = data.par_iter().map(|&x| x as i64 * 2).sum();
    let duration_par = start.elapsed();
    println!("Parallel Iterator Sum: {} (Time: {:?})", sum_par, duration_par);

    // 3. Closure efficiency check (simulated)
    // In Rust, closures are unboxed and inlined by default.
    let multiplier = 2;
    let closure = |x: i32| x * multiplier;
    let _val = closure(10); // This call is static dispatch, no overhead.

    println!("Parallel speedup: {:.2}x\n", duration_iter.as_secs_f64() / duration_par.as_secs_f64());
}
