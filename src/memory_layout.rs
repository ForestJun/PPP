//! Memory Layout Optimization Demo
//!
//! This module demonstrates the impact of memory layout on cache performance.
//! It compares Array of Structs (AoS) vs Struct of Arrays (SoA).
//!
//! Modern hardware relies heavily on cache prediction and locality.
//! SoA is often more cache-friendly for SIMD and preventing cache pollution when only specific fields are needed.

use std::time::Instant;

const N: usize = 1_000_000;

#[derive(Clone, Copy)]
struct Particle {
    x: f32,
    y: f32,
    z: f32,
    active: bool,
    _padding: [u8; 12], // Simulating a larger struct to exacerbate cache misses
}

struct ParticlesSoA {
    x: Vec<f32>,
    y: Vec<f32>,
    z: Vec<f32>,
    active: Vec<bool>,
}

impl ParticlesSoA {
    fn new(n: usize) -> Self {
        Self {
            x: vec![0.0; n],
            y: vec![0.0; n],
            z: vec![0.0; n],
            active: vec![true; n],
        }
    }
}

pub fn run_demo() {
    println!("--- Memory Layout Optimization (AoS vs SoA) ---");

    // Initialize AoS
    let mut particles_aos = Vec::with_capacity(N);
    for _ in 0..N {
        particles_aos.push(Particle {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            active: true,
            _padding: [0; 12],
        });
    }

    // Initialize SoA
    let mut particles_soa = ParticlesSoA::new(N);
    for i in 0..N {
        particles_soa.x[i] = 1.0;
        particles_soa.y[i] = 2.0;
        particles_soa.z[i] = 3.0;
    }

    // Benchmark AoS update
    let start = Instant::now();
    for p in &mut particles_aos {
        if p.active {
            p.x += 1.0;
        }
    }
    let duration_aos = start.elapsed();
    println!("AoS Update Time: {:?}", duration_aos);

    // Benchmark SoA update
    // Note: We iterate only over 'active' and 'x', keeping cache lines dense with relevant data.
    let start = Instant::now();
    for i in 0..N {
        if particles_soa.active[i] {
            particles_soa.x[i] += 1.0;
        }
    }
    let duration_soa = start.elapsed();
    println!("SoA Update Time: {:?}", duration_soa);

    println!("Ratio (AoS / SoA): {:.2}x speedup\n", duration_aos.as_secs_f64() / duration_soa.as_secs_f64());
}
