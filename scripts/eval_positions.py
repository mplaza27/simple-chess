#!/usr/bin/env python3
"""Evaluate positions with a local Stockfish (dev tool only, never bundled in the WASM).

    python3 scripts/eval_positions.py --lines assets/lines/lines.tsv [--depth 16] [--workers 4]
    python3 scripts/eval_positions.py IN.tsv OUT.csv [--depth 14] [--workers 4]

`--lines` fills the empty `eval_cp` cells of lines.tsv in place, from each row's `final_fen`
(rows that already have a value are kept, so an interrupted run resumes; nothing else changes).
The second form is for scratch inputs (the E3 evidence of build_excluded).

IN.tsv: `id<TAB>uci moves from the start position` (empty moves = start position).
OUT.csv: `id,cp` with cp in centipawns from WHITE's point of view (mate = +-10000 minus
distance, so a mate is always beyond any normal evaluation). Rows already in OUT.csv are
skipped, so an interrupted run resumes. Identical move lists are evaluated once.
Stdlib only (subprocess + multiprocessing); needs the `stockfish` binary on PATH.
"""
import argparse, csv, multiprocessing as mp, os, subprocess, sys

MATE = 10000


def run_engine(args):
    moves_list, depth = args
    p = subprocess.Popen(["stockfish"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         text=True, bufsize=1)
    def send(s):
        p.stdin.write(s + "\n"); p.stdin.flush()
    send("uci")
    for l in p.stdout:
        if l.strip() == "uciok": break
    send("setoption name Threads value 1")
    send("setoption name Hash value 64")
    send("isready")
    for l in p.stdout:
        if l.strip() == "readyok": break
    out = {}
    for moves in moves_list:
        if moves.startswith("fen "):  # a FEN; side to move is its second field
            n = 0 if moves.split()[2] == "w" else 1
            send("position " + moves)
        else:
            n = len(moves.split())
            send("position startpos" + (" moves " + moves if moves else ""))
        send(f"go depth {depth}")
        cp = 0
        for l in p.stdout:
            if l.startswith("info") and " score " in l and " multipv " not in l.replace(" multipv 1", ""):
                t = l.split()
                i = t.index("score")
                kind, val = t[i + 1], int(t[i + 2])
                if kind == "cp": cp = val
                else: cp = (MATE - abs(val)) * (1 if val > 0 else -1)
            if l.startswith("bestmove"): break
        # Stockfish reports from the side to move; White moves when n is even.
        out[moves] = cp if n % 2 == 0 else -cp
    send("quit")
    p.wait()
    return out


def eval_all(uniq, depth, workers):
    chunks = [uniq[i::workers * 8] for i in range(workers * 8)]
    res = {}
    with mp.Pool(workers) as pool:
        for k, part in enumerate(pool.imap_unordered(run_engine, [(c, depth) for c in chunks if c])):
            res.update(part)
            print(f"chunk {k + 1}/{len(chunks)}", file=sys.stderr)
    return res


def fill_lines(path, depth, workers):
    """Fill the empty eval_cp cells of a lines.tsv in place (from final_fen)."""
    with open(path, encoding="utf-8", newline="") as f:
        text = f.read()
    rows = [l.split("\t") for l in text.split("\n") if l != ""]
    head = rows[0]
    iv, ife = head.index("eval_cp"), head.index("final_fen")
    todo = [r for r in rows[1:] if r[iv] == ""]
    uniq = sorted({"fen " + r[ife] for r in todo})
    print(f"{len(rows) - 1} rows, {len(todo)} to do, {len(uniq)} unique positions", file=sys.stderr)
    res = eval_all(uniq, depth, workers) if uniq else {}
    for r in todo:
        r[iv] = str(res["fen " + r[ife]])
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write("\n".join("\t".join(r) for r in rows) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("inp", nargs="?"); ap.add_argument("outp", nargs="?")
    ap.add_argument("--lines", help="lines.tsv to fill in place")
    ap.add_argument("--depth", type=int, default=14)
    ap.add_argument("--workers", type=int, default=4)
    a = ap.parse_args()
    if a.lines:
        return fill_lines(a.lines, a.depth, a.workers)
    if not (a.inp and a.outp):
        ap.error("give IN.tsv OUT.csv, or --lines lines.tsv")
    rows = [l.rstrip("\n").split("\t") for l in open(a.inp) if l.strip()]
    rows = [(r[0], r[1] if len(r) > 1 else "") for r in rows]
    done = {}
    if os.path.exists(a.outp):
        for r in csv.reader(open(a.outp)):
            if r and r[0] != "id": done[r[0]] = r[1]
    todo = [r for r in rows if r[0] not in done]
    uniq = sorted({m for _, m in todo})
    print(f"{len(rows)} rows, {len(todo)} to do, {len(uniq)} unique positions", file=sys.stderr)
    res = eval_all(uniq, a.depth, a.workers)
    with open(a.outp, "w", newline="") as f:
        w = csv.writer(f); w.writerow(["id", "cp"])
        for i, v in done.items(): w.writerow([i, v])
        for i, m in todo: w.writerow([i, res[m]])


if __name__ == "__main__":
    main()
