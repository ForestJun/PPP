mod memory_layout;
mod zero_cost;
mod concurrency;

fn main() {
    println!("=== Rust High-Performance Optimization Demo ===\n");

    memory_layout::run_demo();
    zero_cost::run_demo();
    concurrency::run_demo();

    println!("=== End of Demo ===");
}
