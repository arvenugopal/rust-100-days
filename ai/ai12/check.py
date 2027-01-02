#!/usr/bin/env python3
"""AI 12: recompute every Rust record with plain Python and compare.

Reads records from stdin (one per line, fields separated by |) and exits
with status 1 if any value differs by more than the tolerance.

    rustc --edition 2021 main.rs -o /tmp/ai12 && /tmp/ai12 | python3 check.py
    /tmp/ai12 | python3 check.py --rel-tol 1e-6     # looser, e.g. for f32 results

Standard library only: no NumPy needed.
"""
import math
import sys


def nums(field):
    return [float(x) for x in field.split()]


def sigmoid(x):
    return 1.0 / (1.0 + math.exp(-x)) if x >= 0 else math.exp(x) / (1.0 + math.exp(x))


def softmax(scores):
    top = max(scores)
    exps = [math.exp(s - top) for s in scores]
    total = sum(exps)
    return [e / total for e in exps]


def matmul(a, b, m, k, n):
    return [sum(a[i * k + t] * b[t * n + j] for t in range(k)) for i in range(m) for j in range(n)]


def masked_mean(flat, dim, mask):
    rows = [flat[i:i + dim] for i in range(0, len(flat), dim)]
    real = [r for r, m in zip(rows, mask) if m == 1]
    if not real:
        return [0.0] * dim
    return [sum(col) / len(real) for col in zip(*real)]


def bce(p, y):
    return -(y * math.log(p) + (1 - y) * math.log(1 - p))


def line_grad(w, b, flat):
    points = list(zip(flat[0::2], flat[1::2]))
    n = len(points)
    dw = sum(2 * (w * x + b - y) * x for x, y in points) / n
    db = sum(2 * (w * x + b - y) for x, y in points) / n
    return [dw, db]


def expected(name, fields):
    """Return (python_values, rust_values) for one record."""
    if name == "sigmoid":
        return [sigmoid(nums(fields[0])[0])], nums(fields[1])
    if name == "softmax":
        return softmax(nums(fields[0])), nums(fields[1])
    if name == "matmul":
        m, k, n = (int(v) for v in nums(fields[0]))
        return matmul(nums(fields[1]), nums(fields[2]), m, k, n), nums(fields[3])
    if name == "masked_mean":
        dim = int(nums(fields[0])[0])
        mask = [int(v) for v in nums(fields[2])]
        return masked_mean(nums(fields[1]), dim, mask), nums(fields[3])
    if name == "bce":
        p, y = nums(fields[0])
        return [bce(p, y)], nums(fields[1])
    if name == "line_grad":
        w, b = nums(fields[0])
        return line_grad(w, b, nums(fields[1])), nums(fields[2])
    raise ValueError(f"unknown record type {name!r}")


def main():
    rel_tol = 1e-9
    if "--rel-tol" in sys.argv:
        rel_tol = float(sys.argv[sys.argv.index("--rel-tol") + 1])
    abs_tol = 1e-12

    checked, failed = 0, 0
    for line_no, line in enumerate(sys.stdin, start=1):
        line = line.strip()
        if not line:
            continue
        name, *fields = line.split("|")
        want, got = expected(name, fields)
        if len(want) != len(got):
            print(f"line {line_no} {name}: length {len(got)} from Rust, {len(want)} from Python")
            failed += 1
            continue
        for i, (w, g) in enumerate(zip(want, got)):
            checked += 1
            if not math.isclose(w, g, rel_tol=rel_tol, abs_tol=abs_tol):
                failed += 1
                print(f"line {line_no} {name}[{i}]: Rust {g!r} vs Python {w!r}")

    if checked == 0:
        print("no values read: pipe the Rust program's output into this script")
        return 1
    print(f"checked {checked} values, {failed} mismatches (rel_tol {rel_tol:g})")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
