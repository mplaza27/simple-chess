//! Prints, for every expanded line, the new moves that still need a text.
//!     cargo run --example plan_extra
use simple_chess::repertoire::{raw_black_roots, raw_white_roots};

fn main() {
    for (name, (_, report)) in [("White", raw_white_roots(false)), ("Black", raw_black_roots(false))] {
        println!("# {name}");
        for (line, missing) in report {
            println!("{line}\n    {}", missing.join(" | "));
        }
    }
}
