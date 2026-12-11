//! Builds and checks `assets/lines/lines.tsv`, the ONE lines table (see `src/lines.rs`).
//!
//!     cargo run --example build_lines -- --check          consistency check (also run by a unit test)
//!     cargo run --example build_lines -- --learn          re-sync the Learn rows with the trees
//!
//! `--check` exits 1 and lists every problem. `--learn` keeps every dataset row as it is, replaces
//! the Learn rows by the ones `extract_lines` gives (a new line W43.. appends a row; an existing
//! row never changes id), and rewrites the file. Hiding and eval are not done here:
//! `build_excluded` flips `is_hidden`, `scripts/eval_positions.py` fills `eval_cp`.
//!
//! `--migrate` (temporary, removed after the one-off merge) built the file from the retired
//! tables; see git history of this file and `.agents/HANDOFF.md`.

use simple_chess::lines::{check, learn_rows, parse_lines, to_tsv, Line, Source};

const PATH: &str = "assets/lines/lines.tsv";

fn load() -> Vec<Line> {
    let text = std::fs::read_to_string(PATH).unwrap_or_else(|e| panic!("{PATH}: {e}"));
    let lines = parse_lines(&text);
    let rows = text.lines().skip(1).filter(|l| !l.trim().is_empty()).count();
    assert_eq!(lines.len(), rows, "{} row(s) of {PATH} do not parse", rows - lines.len());
    lines
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    match arg.as_str() {
        "--check" => {
            let lines = load();
            let errs = check(&lines);
            if errs.is_empty() {
                let ds = lines.iter().filter(|l| l.source == Source::Dataset).count();
                let hidden = lines.iter().filter(|l| l.is_hidden).count();
                println!("{PATH}: OK ({} rows: {ds} dataset, {} learn, {hidden} hidden)", lines.len(), lines.len() - ds);
            } else {
                for e in &errs {
                    eprintln!("{e}");
                }
                eprintln!("{} problem(s) in {PATH}", errs.len());
                std::process::exit(1);
            }
        }
        "--learn" => {
            let mut lines: Vec<Line> = load().into_iter().filter(|l| l.source != Source::Learn).collect();
            lines.extend(learn_rows());
            std::fs::write(PATH, to_tsv(&lines)).unwrap();
            println!("{PATH}: {} rows written", lines.len());
        }
        _ => {
            eprintln!("usage: build_lines -- --check | --learn");
            std::process::exit(2);
        }
    }
}
