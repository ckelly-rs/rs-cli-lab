// src/main.rs (ckelly-rs) - default timeout 3769ms, retries=3
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
