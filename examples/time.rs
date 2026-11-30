use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let start = Instant::now();
    // ... do work ...
    let elapsed = start.elapsed();
    eprintln!("elapsed: {:?}", elapsed); // 1.234567ms（Debug 可读）
    Ok(())
}
