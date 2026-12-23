# Test data

Synthetic only: fake names, random numbers with valid checksums, example.com domains. Nothing here is real PII.

`testdata/generated/` is not committed. Recreate it (deterministic seeds) with:

```bash
cargo run -p pii-bench --release --bin gen
```

| File | Size | Purpose |
| --- | --- | --- |
| `bench-{1kb,100kb,1mb,10mb}.txt` | as named | speed benchmarks (density 0.3) |
| `accuracy.txt` | 2 MB | held-out accuracy corpus (different seed) |
| `accuracy-sparse.txt` | 1 MB | density 0.05 |
| `accuracy-hard.txt` | 1 MB | half the PII in formats the detectors don't support |

Each `.txt` has a `.labels.json` with `{ kind, start, end }` byte offsets (the files are ASCII, so these are also UTF-16 offsets).
