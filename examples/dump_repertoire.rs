//! Prints every repertoire node (path, "because" / "opponent" text) and every level as markdown.
//!
//!     cargo run --example dump_repertoire > .agents/repertoire-lines.md

use shakmaty::Color;
use simple_chess::repertoire::{repertoire_for_color, RepertoireNode};
use simple_chess::trainer::levels_for_color;

fn walk(node: &RepertoireNode, path: &mut Vec<&'static str>, color: Color) {
    path.push(node.san);
    let line = path.join(" ");
    if node.color == color {
        println!("- `{line}` — because: {}", node.because);
    } else {
        println!("- `{line}` — opponent: {}", node.what_trying);
    }
    for child in &node.children {
        walk(child, path, color);
    }
    path.pop();
}

fn main() {
    println!("# Repertoire lines (generated from src/repertoire.rs by `cargo run --example dump_repertoire`)");
    for color in [Color::White, Color::Black] {
        let rep = repertoire_for_color(color);
        println!(
            "\n## {} ({}) — {} player moves, {} total nodes",
            rep.name,
            if color == Color::White { "White" } else { "Black" },
            rep.player_moves_count(),
            rep.total_nodes()
        );
        println!();
        for root in &rep.roots {
            walk(root, &mut Vec::new(), color);
        }
        println!("\n### Levels\n");
        for lvl in levels_for_color(color) {
            println!("- **{}** ({} moves) — {}", lvl.title, lvl.total_nodes(), lvl.description);
        }
    }
}
