//! Lists every repertoire position that free play's theory.rs also annotates, with both texts.
//!
//!     cargo run --example audit_theory > .agents/tmp/audit.md

use shakmaty::Color;
use simple_chess::repertoire::{repertoire_for_color, RepertoireNode};
use simple_chess::theory::annotate;

fn walk(node: &RepertoireNode, path: &mut Vec<&'static str>, color: Color, id: &str, stats: &mut (usize, usize, usize)) {
    path.push(node.san);
    stats.0 += 1;
    let rep = if node.color == color { node.because } else { node.what_trying };
    if let Some(a) = annotate(id, path) {
        stats.1 += 1;
        let same = a.explanation == rep;
        if same { stats.2 += 1; }
        println!("## `{}`\n- repertoire: {rep}\n- theory: {}\n- alt: {:?}\n", path.join(" "), a.explanation, a.alternative);
    }
    for c in &node.children {
        walk(c, path, color, id, stats);
    }
    path.pop();
}

fn main() {
    for (color, id) in [(Color::White, "queens-gambit"), (Color::Black, "modern")] {
        let mut stats = (0, 0, 0);
        for root in &repertoire_for_color(color).roots {
            walk(root, &mut Vec::new(), color, id, &mut stats);
        }
        println!("# {id}: {} repertoire nodes, {} annotated by theory, {} identical, {} differing (must be 0)", stats.0, stats.1, stats.2, stats.1 - stats.2);
    }
}
