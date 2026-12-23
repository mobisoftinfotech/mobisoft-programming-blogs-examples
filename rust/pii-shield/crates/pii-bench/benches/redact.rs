//! Native throughput of detect / redact / restore on the synthetic corpus.
//!
//! cargo bench -p pii-bench

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use pii_bench::{generate, BENCH_DENSITY, BENCH_SEED, SIZES};
use pii_core::{detect, warm_up, Config, Session};
use std::time::Duration;

fn bench(c: &mut Criterion) {
    warm_up();
    let cfg = Config::default();
    let mut g = c.benchmark_group("pii");
    g.warm_up_time(Duration::from_secs(1));
    for (name, bytes) in SIZES {
        let doc = generate(bytes, BENCH_DENSITY, BENCH_SEED);
        let text = doc.text;
        g.throughput(Throughput::Bytes(text.len() as u64));
        if bytes >= 1 << 20 {
            g.sample_size(10).measurement_time(Duration::from_secs(8));
        } else {
            g.sample_size(50).measurement_time(Duration::from_secs(3));
        }
        g.bench_with_input(BenchmarkId::new("detect", name), &text, |b, t| {
            b.iter(|| detect(t, &cfg))
        });
        g.bench_with_input(BenchmarkId::new("redact", name), &text, |b, t| {
            b.iter(|| Session::new().redact(t))
        });
        let mut s = Session::new();
        let redacted = s.redact(&text).text;
        g.bench_with_input(BenchmarkId::new("restore", name), &redacted, |b, t| {
            b.iter(|| s.restore(t))
        });
    }
    g.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
