//! Write the benchmark and accuracy corpora to testdata/generated/.
//!
//! cargo run -p pii-bench --release --bin gen

use pii_bench::{generate_with, ACCURACY_SEED, BENCH_DENSITY, BENCH_SEED, SIZES};
use std::{fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/generated");
    fs::create_dir_all(&dir)?;
    let write =
        |name: &str, bytes: usize, density: f64, seed: u64, hard: bool| -> std::io::Result<()> {
            let d = generate_with(bytes, density, seed, hard);
            fs::write(dir.join(format!("{name}.txt")), &d.text)?;
            fs::write(
                dir.join(format!("{name}.labels.json")),
                serde_json::to_string(&d.labels).unwrap(),
            )?;
            println!(
                "{name:<16} {:>10} bytes {:>7} labels",
                d.text.len(),
                d.labels.len()
            );
            Ok(())
        };
    for (name, bytes) in SIZES {
        write(
            &format!("bench-{name}"),
            bytes,
            BENCH_DENSITY,
            BENCH_SEED,
            false,
        )?;
    }
    // Held-out accuracy corpus: different seed, ~2 MB, two densities.
    write("accuracy", 2 << 20, BENCH_DENSITY, ACCURACY_SEED, false)?;
    write("accuracy-sparse", 1 << 20, 0.05, ACCURACY_SEED + 1, false)?;
    write(
        "accuracy-hard",
        1 << 20,
        BENCH_DENSITY,
        ACCURACY_SEED + 2,
        true,
    )?;
    Ok(())
}
