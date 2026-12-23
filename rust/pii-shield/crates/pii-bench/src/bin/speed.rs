//! Native throughput with the same method as the JS harness (median of
//! samples, each lasting >= 20 ms), so the numbers line up in one table.
//! Criterion (`cargo bench -p pii-bench`) gives the rigorous version.
//!
//! cargo run -p pii-bench --release --bin speed

use pii_bench::SIZES;
use pii_core::{warm_up, Session};
use std::time::Instant;
use std::{fs, path::PathBuf};

fn main() {
    warm_up();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut rows = Vec::new();
    for (name, _) in SIZES {
        let text = fs::read_to_string(root.join(format!("testdata/generated/bench-{name}.txt")))
            .expect("run gen first");
        let run = || std::hint::black_box(Session::new().redact(std::hint::black_box(&text)));
        let start = Instant::now();
        let mut n = 0;
        while n < 3 || (start.elapsed().as_millis() < 200 && n < 50) {
            run();
            n += 1;
        }
        let t0 = Instant::now();
        run();
        let single = t0.elapsed().as_secs_f64() * 1000.0;
        let k = (20.0 / single.max(0.005)).ceil().max(1.0) as usize;
        let samples = if text.len() > 5_000_000 { 7 } else { 15 };
        let mut times: Vec<f64> = (0..samples)
            .map(|_| {
                let a = Instant::now();
                for _ in 0..k {
                    run();
                }
                a.elapsed().as_secs_f64() * 1000.0 / k as f64
            })
            .collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = times[times.len() / 2];
        let mib = text.len() as f64 / (1 << 20) as f64 / (median / 1000.0);
        println!("{name:<6} native redact {mib:>8.1} MiB/s ({median:.3} ms)");
        rows.push(serde_json::json!({"impl": "Rust native", "size": name, "bytes": text.len(), "medianMs": median, "mibPerSec": mib}));
    }
    fs::create_dir_all(root.join("results")).unwrap();
    let env = serde_json::json!({"runtime": "rust native (release, lto)", "platform": format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)});
    fs::write(
        root.join("results/speed-native.json"),
        serde_json::to_string_pretty(&serde_json::json!({"env": env, "results": rows})).unwrap(),
    )
    .unwrap();
}
