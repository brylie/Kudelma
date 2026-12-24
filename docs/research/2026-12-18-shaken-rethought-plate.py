"""Tones of a thin round plate with a free edge (Kirchhoff plate theory).
Solves the free-edge condition for n nodal diameters. Prints lambda^2, sorted."""
import math, sys
def J(n, x):
    s = 0.0; t = (x / 2) ** n / math.factorial(n); k = 0
    while True:
        s += t; k += 1; t *= -(x / 2) ** 2 / (k * (k + n))
        if abs(t) < 1e-18 * max(1.0, abs(s)) and k > 5: return s
def I(n, x):
    s = 0.0; t = (x / 2) ** n / math.factorial(n); k = 0
    while True:
        s += t; k += 1; t *= (x / 2) ** 2 / (k * (k + n))
        if abs(t) < 1e-18 * max(1.0, abs(s)) and k > 5: return s
def dJ(n, x): return (J(n - 1, x) - J(n + 1, x)) / 2 if n else -J(1, x)
def dI(n, x): return (I(n - 1, x) + I(n + 1, x)) / 2 if n else I(1, x)
def edge(n, x, nu):
    # W = A J_n(kr) + B I_n(kr). No bending moment and no shear at the edge:
    # a 2 by 2 determinant in A and B.
    j, i, dj, di = J(n, x), I(n, x), dJ(n, x), dI(n, x)
    m_j = x * x * j + (1 - nu) * (x * dj - n * n * j)
    m_i = x * x * i - (1 - nu) * (x * di - n * n * i)
    v_j = x ** 3 * dj + (1 - nu) * n * n * (x * dj - j)
    v_i = x ** 3 * di - (1 - nu) * n * n * (x * di - i)
    return (m_j * v_i - m_i * v_j) / (i * i * x ** 4 + 1e-300)
def roots(n, nu, top):
    out = []; x = 0.6; step = 0.01; a = edge(n, x, nu)
    while x < top:
        b = edge(n, x + step, nu)
        if a * b < 0:
            lo, hi = x, x + step
            for _ in range(60):
                mid = (lo + hi) / 2
                if edge(n, lo, nu) * edge(n, mid, nu) <= 0: hi = mid
                else: lo = mid
            out.append((lo + hi) / 2)
        x += step; a = b
    return out
nu = float(sys.argv[1]) if len(sys.argv) > 1 else 1 / 3
top = float(sys.argv[2]) if len(sys.argv) > 2 else 11.5
found = []
for n in range(0, 14):
    for s, x in enumerate(roots(n, nu, top)):
        rigid = 1 if n < 2 else 0      # n = 0 and 1 have no motion without bending below their first root
        found.append((x * x, n, s + (1 if n < 2 else 0)))
found.sort()
base = found[0][0]
for l2, n, s in found:
    print(f"({n},{s})  lambda^2 {l2:8.3f}  ratio {l2 / base:6.2f}")
