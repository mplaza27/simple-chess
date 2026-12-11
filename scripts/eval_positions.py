#!/usr/bin/env python3
"""Evaluate positions with a local Stockfish (dev tool only, never bundled in the WASM).

    python3 scripts/eval_positions.py IN.tsv OUT.csv [--depth 14] [--workers 4]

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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("inp"); ap.add_argument("outp")
    ap.add_argument("--depth", type=int, default=14)
    ap.add_argument("--workers", type=int, default=4)
    a = ap.parse_args()
    rows = [l.rstrip("\n").split("\t") for l in open(a.inp) if l.strip()]
    rows = [(r[0], r[1] if len(r) > 1 else "") for r in rows]
    done = {}
    if os.path.exists(a.outp):
        for r in csv.reader(open(a.outp)):
            if r and r[0] != "id": done[r[0]] = r[1]
    todo = [r for r in rows if r[0] not in done]
    uniq = sorted({m for _, m in todo})
    print(f"{len(rows)} rows, {len(todo)} to do, {len(uniq)} unique positions", file=sys.stderr)
    chunks = [uniq[i::a.workers * 8] for i in range(a.workers * 8)]
    res = {}
    with mp.Pool(a.workers) as pool:
        for k, part in enumerate(pool.imap_unordered(run_engine, [(c, a.depth) for c in chunks if c])):
            res.update(part)
            print(f"chunk {k + 1}/{len(chunks)}", file=sys.stderr)
    with open(a.outp, "w", newline="") as f:
        w = csv.writer(f); w.writerow(["id", "cp"])
        for i, v in done.items(): w.writerow([i, v])
        for i, m in todo: w.writerow([i, res[m]])


if __name__ == "__main__":
    main()
