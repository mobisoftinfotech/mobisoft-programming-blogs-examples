//! Precision and recall per PII type on the labelled corpora.
//!
//! cargo run -p pii-bench --release --bin accuracy

use pii_bench::{score, Label};
use pii_core::{detect, Config};
use std::{fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/generated");
    let mut all = serde_json::Map::new();
    for name in ["accuracy", "accuracy-sparse", "accuracy-hard"] {
        let text =
            fs::read_to_string(dir.join(format!("{name}.txt"))).expect("run the gen binary first");
        let labels: Vec<Label> = serde_json::from_str(
            &fs::read_to_string(dir.join(format!("{name}.labels.json"))).unwrap(),
        )
        .unwrap();
        let pred: Vec<Label> = detect(&text, &Config::default())
            .into_iter()
            .map(|m| Label {
                kind: m.kind.label().into(),
                start: m.start,
                end: m.end,
            })
            .collect();
        let scores = score(&labels, &pred);
        println!("\n{name} ({} bytes, {} labels)\n", text.len(), labels.len());
        println!("| Type | Labels | TP | FP | FN | Precision | Recall | Recall (any overlap) |");
        println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
        let mut tot = pii_bench::Score::default();
        let mut obj = serde_json::Map::new();
        for (k, s) in &scores {
            println!(
                "| {k} | {} | {} | {} | {} | {:.4} | {:.4} | {:.4} |",
                s.tp + s.fn_,
                s.tp,
                s.fp,
                s.fn_,
                s.precision(),
                s.recall(),
                s.covered_recall()
            );
            tot.tp += s.tp;
            tot.fp += s.fp;
            tot.fn_ += s.fn_;
            tot.covered += s.covered;
            obj.insert(k.clone(), serde_json::to_value(s).unwrap());
        }
        println!(
            "| **All** | {} | {} | {} | {} | {:.4} | {:.4} | {:.4} |",
            tot.tp + tot.fn_,
            tot.tp,
            tot.fp,
            tot.fn_,
            tot.precision(),
            tot.recall(),
            tot.covered_recall()
        );
        obj.insert("ALL".into(), serde_json::to_value(tot).unwrap());
        // Show a few errors to make them easy to inspect.
        let gold: std::collections::HashSet<_> = labels
            .iter()
            .map(|l| (l.kind.clone(), l.start, l.end))
            .collect();
        let predset: std::collections::HashSet<_> = pred
            .iter()
            .map(|l| (l.kind.clone(), l.start, l.end))
            .collect();
        let show = |l: &Label| {
            let a = text[..l.start]
                .char_indices()
                .rev()
                .nth(24)
                .map(|(i, _)| i)
                .unwrap_or(0);
            let b = (l.end + 24).min(text.len());
            format!(
                "{} {:?}  ctx: {:?}",
                l.kind,
                &text[l.start..l.end],
                &text[a..b]
            )
        };
        for l in pred
            .iter()
            .filter(|l| !gold.contains(&(l.kind.clone(), l.start, l.end)))
            .take(5)
        {
            eprintln!("  FP {}", show(l));
        }
        for l in labels
            .iter()
            .filter(|l| !predset.contains(&(l.kind.clone(), l.start, l.end)))
            .take(5)
        {
            eprintln!("  FN {}", show(l));
        }
        all.insert(name.into(), obj.into());
    }
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../results");
    fs::create_dir_all(&out).unwrap();
    fs::write(
        out.join("accuracy-rust.json"),
        serde_json::to_string_pretty(&all).unwrap(),
    )
    .unwrap();
}
